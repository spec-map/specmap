use chrono::{DateTime, Utc};
use specmap_config::STATE_DIR;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const LOGS: &str = "logs";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Topic {
    Root,
    Config,
    Map,
    Inventory,
    Ruby,
    Selection,
    Rspec,
    Traces,
    Save,
    Init,
    Server,
}

impl Topic {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Root => "root",
            Self::Config => "config",
            Self::Map => "map",
            Self::Inventory => "inventory",
            Self::Ruby => "ruby",
            Self::Selection => "selection",
            Self::Rspec => "rspec",
            Self::Traces => "traces",
            Self::Save => "save",
            Self::Init => "init",
            Self::Server => "server",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Error,
    Warn,
    Info,
    Debug,
}

impl Level {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Error => "ERROR",
            Self::Warn => "WARN",
            Self::Info => "INFO",
            Self::Debug => "DEBUG",
        }
    }
}

pub trait Logger: Send + Sync {
    fn debug(&self, topic: Topic, message: &str);
    fn info(&self, topic: Option<Topic>, message: &str);
    fn warn(&self, topic: Option<Topic>, message: &str);
    fn error(&self, topic: Option<Topic>, message: &str);
    fn attach(&self, root: &Path);
}

pub struct Silent;

impl Logger for Silent {
    fn debug(&self, _topic: Topic, _message: &str) {}
    fn info(&self, _topic: Option<Topic>, _message: &str) {}
    fn warn(&self, _topic: Option<Topic>, _message: &str) {}
    fn error(&self, _topic: Option<Topic>, _message: &str) {}
    fn attach(&self, _root: &Path) {}
}

static SILENT: Silent = Silent;

pub fn silent() -> &'static dyn Logger {
    &SILENT
}

pub fn debug_line(elapsed_ms: f64, topic: Topic, message: &str) -> String {
    format!(
        "debug +{}ms {}: {}",
        elapsed_ms.round() as i64,
        topic.as_str(),
        message
    )
}

pub fn seconds_ms(ms: f64) -> String {
    format!("{:.2}s", ms / 1000.0)
}

pub fn seconds(duration: Duration) -> String {
    seconds_ms(duration.as_secs_f64() * 1000.0)
}

pub fn log_file_name(at: DateTime<Utc>) -> String {
    format!("specmap-{}.log", at.format("%Y-%m-%d"))
}

#[derive(Debug, Clone)]
pub struct Entry {
    pub at: DateTime<Utc>,
    pub level: Level,
    pub topic: Option<Topic>,
    pub message: String,
    pub rss: f64,
}

pub fn log_line(entry: &Entry, pid: u32) -> String {
    let module = match entry.topic {
        None => "specmap".to_string(),
        Some(topic) => format!("specmap::{}", topic.as_str()),
    };
    format!(
        "{}Z {} [P{}] {} ({:.1} MB): {}",
        entry.at.format("%Y-%m-%dT%H:%M:%S"),
        entry.level.as_str(),
        pid,
        module,
        entry.rss / 1_048_576.0,
        entry.message
    )
}

pub fn current_rss(pid: u32) -> f64 {
    Command::new("ps")
        .args(["-o", "rss=", "-p", &pid.to_string()])
        .output()
        .ok()
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .and_then(|text| text.trim().parse::<f64>().ok())
        .map_or(0.0, |kilobytes| kilobytes * 1024.0)
}

pub struct LogOptions {
    pub debug: bool,
    pub files: bool,
    pub command: String,
    pub started_at_date: DateTime<Utc>,
    pub started_at_ms: f64,
    pub stderr: Box<dyn Fn(&str) + Send + Sync>,
    pub now: Box<dyn Fn() -> f64 + Send + Sync>,
    pub clock: Box<dyn Fn() -> DateTime<Utc> + Send + Sync>,
    pub rss: Box<dyn Fn() -> f64 + Send + Sync>,
    pub pid: u32,
}

impl LogOptions {
    pub fn new(debug: bool, files: bool, command: &str) -> Self {
        let started = Instant::now();
        let pid = std::process::id();
        Self {
            debug,
            files,
            command: command.to_string(),
            started_at_date: Utc::now(),
            started_at_ms: 0.0,
            stderr: Box::new(|line| eprintln!("{line}")),
            now: Box::new(move || started.elapsed().as_secs_f64() * 1000.0),
            clock: Box::new(Utc::now),
            rss: Box::new(move || current_rss(pid)),
            pid,
        }
    }
}

#[derive(Default)]
struct State {
    dir: Option<PathBuf>,
    pending: Vec<Entry>,
    broken: bool,
}

pub struct Log {
    options: LogOptions,
    state: Mutex<State>,
}

impl Log {
    pub fn new(options: LogOptions) -> Self {
        Self {
            options,
            state: Mutex::new(State::default()),
        }
    }

    pub fn finish(&self, exit_code: i32, error: Option<&str>) {
        let took = seconds_ms((self.options.now)() - self.options.started_at_ms);
        let command = &self.options.command;
        match error {
            Some(message) => {
                self.record(
                    Level::Error,
                    None,
                    &format!("Command failed in {took} with exit code {exit_code}: {command}"),
                );
                self.record(Level::Error, None, message);
            }
            None if exit_code != 0 => self.record(
                Level::Warn,
                None,
                &format!("Command finished with exit code {exit_code} in {took}: {command}"),
            ),
            None => self.record(
                Level::Info,
                None,
                &format!("Command executed successfully in {took}: {command}"),
            ),
        }
    }

    fn record(&self, level: Level, topic: Option<Topic>, message: &str) {
        let mut state = self.state.lock().unwrap();
        if !self.options.files || state.broken {
            return;
        }
        let entry = Entry {
            at: (self.options.clock)(),
            level,
            topic,
            message: message.to_string(),
            rss: (self.options.rss)(),
        };
        if state.dir.is_none() {
            state.pending.push(entry);
        } else {
            self.write(&mut state, &entry);
        }
    }

    fn write(&self, state: &mut State, entry: &Entry) {
        let Some(dir) = state.dir.clone() else {
            return;
        };
        if state.broken {
            return;
        }
        let path = dir.join(log_file_name(entry.at));
        let line = format!("{}\n", log_line(entry, self.options.pid));
        let result = fs::create_dir_all(&dir).and_then(|_| {
            OpenOptions::new()
                .create(true)
                .append(true)
                .open(&path)
                .and_then(|mut file| file.write_all(line.as_bytes()))
        });
        if let Err(error) = result {
            state.broken = true;
            (self.options.stderr)(&format!(
                "specmap: could not write to {}: {}",
                path.display(),
                error
            ));
        }
    }
}

impl Logger for Log {
    fn debug(&self, topic: Topic, message: &str) {
        if !self.options.debug {
            return;
        }
        let elapsed = (self.options.now)() - self.options.started_at_ms;
        (self.options.stderr)(&debug_line(elapsed, topic, message));
        self.record(Level::Debug, Some(topic), message);
    }

    fn info(&self, topic: Option<Topic>, message: &str) {
        self.record(Level::Info, topic, message);
    }

    fn warn(&self, topic: Option<Topic>, message: &str) {
        self.record(Level::Warn, topic, message);
    }

    fn error(&self, topic: Option<Topic>, message: &str) {
        self.record(Level::Error, topic, message);
    }

    fn attach(&self, root: &Path) {
        let mut state = self.state.lock().unwrap();
        if !self.options.files || state.dir.is_some() {
            return;
        }
        state.dir = Some(root.join(STATE_DIR).join(LOGS));
        let held = std::mem::take(&mut state.pending);
        let first = Entry {
            at: self.options.started_at_date,
            level: Level::Info,
            topic: None,
            message: format!("Executing command: {}", self.options.command),
            rss: (self.options.rss)(),
        };
        self.write(&mut state, &first);
        for entry in &held {
            self.write(&mut state, entry);
        }
    }
}

pub fn stderr_debug_logger(
    started_at_ms: f64,
    write: Box<dyn Fn(&str) + Send + Sync>,
    now: Box<dyn Fn() -> f64 + Send + Sync>,
) -> Log {
    let mut options = LogOptions::new(true, false, "");
    options.started_at_ms = started_at_ms;
    options.stderr = write;
    options.now = now;
    Log::new(options)
}

pub type SharedLogger = Arc<dyn Logger>;

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    use std::sync::atomic::{AtomicU64, Ordering};

    fn date(text: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(text)
            .unwrap()
            .with_timezone(&Utc)
    }

    struct Harness {
        root: tempfile::TempDir,
        log: Log,
        stderr: Arc<Mutex<Vec<String>>>,
        now: Arc<AtomicU64>,
        at: Arc<Mutex<DateTime<Utc>>>,
    }

    impl Harness {
        fn new(debug: bool, files: bool) -> Self {
            let stderr = Arc::new(Mutex::new(Vec::new()));
            let now = Arc::new(AtomicU64::new(0));
            let at = Arc::new(Mutex::new(date("2026-11-30T01:56:43.250Z")));
            let mut options = LogOptions::new(debug, files, "specmap record --json");
            options.started_at_date = date("2026-11-30T01:56:42.900Z");
            options.started_at_ms = 0.0;
            options.pid = 4821;
            let sink = stderr.clone();
            options.stderr = Box::new(move |line| sink.lock().unwrap().push(line.to_string()));
            let clock_now = now.clone();
            options.now = Box::new(move || clock_now.load(Ordering::SeqCst) as f64);
            let clock_at = at.clone();
            options.clock = Box::new(move || *clock_at.lock().unwrap());
            options.rss = Box::new(|| 52.3 * 1_048_576.0);
            Self {
                root: tempfile::tempdir().unwrap(),
                log: Log::new(options),
                stderr,
                now,
                at,
            }
        }

        fn file(&self, day: &str) -> PathBuf {
            self.root
                .path()
                .join(".specmap/logs")
                .join(format!("specmap-{day}.log"))
        }

        fn lines(&self, day: &str) -> Vec<String> {
            fs::read_to_string(self.file(day))
                .map(|text| text.trim().lines().map(str::to_string).collect())
                .unwrap_or_default()
        }

        fn tick(&self, ms: u64) {
            self.now.fetch_add(ms, Ordering::SeqCst);
        }

        fn set_at(&self, text: &str) {
            *self.at.lock().unwrap() = date(text);
        }

        fn attach(&self) {
            self.log.attach(self.root.path());
        }
    }

    #[test]
    fn debug_line_follows_the_format() {
        assert_eq!(
            debug_line(412.4, Topic::Map, "no map"),
            "debug +412ms map: no map"
        );
    }

    #[test]
    fn debug_lines_count_milliseconds_from_the_command_start() {
        let lines = Arc::new(Mutex::new(Vec::new()));
        let sink = lines.clone();
        let now = Arc::new(AtomicU64::new(100));
        let clock = now.clone();
        let log = stderr_debug_logger(
            100.0,
            Box::new(move |line| sink.lock().unwrap().push(line.to_string())),
            Box::new(move || clock.load(Ordering::SeqCst) as f64),
        );

        log.debug(Topic::Root, "a");
        now.store(1350, Ordering::SeqCst);
        log.debug(Topic::Save, "b");

        assert_eq!(
            *lines.lock().unwrap(),
            vec!["debug +0ms root: a", "debug +1250ms save: b"]
        );
    }

    #[test]
    fn seconds_formats_durations() {
        assert_eq!(seconds(Duration::from_millis(27940)), "27.94s");
    }

    #[test]
    fn log_line_has_time_level_process_module_memory_and_message() {
        let entry = Entry {
            at: date("2026-11-30T01:56:43.999Z"),
            level: Level::Warn,
            topic: Some(Topic::Map),
            message: "No map".to_string(),
            rss: 4.1 * 1_048_576.0,
        };

        assert_eq!(
            log_line(&entry, 7),
            "2026-11-30T01:56:43Z WARN [P7] specmap::map (4.1 MB): No map"
        );
    }

    #[test]
    fn log_file_is_named_after_the_utc_day() {
        let at = Utc.with_ymd_and_hms(2026, 11, 30, 23, 59, 59).unwrap();

        assert_eq!(log_file_name(at), "specmap-2026-11-30.log");
    }

    #[test]
    fn lines_are_held_until_the_project_is_known() {
        let harness = Harness::new(false, true);

        harness.log.info(Some(Topic::Config), "Loaded specmap.yml");

        assert_eq!(harness.lines("2026-11-30"), Vec::<String>::new());
    }

    #[test]
    fn attach_writes_executing_command_first_then_the_held_lines() {
        let harness = Harness::new(false, true);
        harness.log.info(Some(Topic::Config), "Loaded specmap.yml");

        harness.attach();
        harness
            .log
            .warn(Some(Topic::Selection), "Full run: no map recorded");

        assert_eq!(
            harness.lines("2026-11-30"),
            vec![
                "2026-11-30T01:56:42Z INFO [P4821] specmap (52.3 MB): Executing command: specmap record --json",
                "2026-11-30T01:56:43Z INFO [P4821] specmap::config (52.3 MB): Loaded specmap.yml",
                "2026-11-30T01:56:43Z WARN [P4821] specmap::selection (52.3 MB): Full run: no map recorded",
            ]
        );
    }

    #[test]
    fn debug_lines_without_the_debug_flag_go_nowhere() {
        let harness = Harness::new(false, true);
        harness.attach();

        harness.log.debug(Topic::Map, "details");

        assert!(
            !harness
                .lines("2026-11-30")
                .iter()
                .any(|line| line.contains("DEBUG"))
        );
        assert!(harness.stderr.lock().unwrap().is_empty());
    }

    #[test]
    fn debug_lines_with_the_debug_flag_are_written_to_the_file() {
        let harness = Harness::new(true, true);
        harness.attach();
        harness.tick(12);

        harness.log.debug(Topic::Map, "details");

        assert_eq!(
            harness.lines("2026-11-30").last().unwrap(),
            "2026-11-30T01:56:43Z DEBUG [P4821] specmap::map (52.3 MB): details"
        );
    }

    #[test]
    fn debug_lines_with_the_debug_flag_are_printed_on_stderr() {
        let harness = Harness::new(true, true);
        harness.attach();
        harness.tick(12);

        harness.log.debug(Topic::Map, "details");

        assert_eq!(
            *harness.stderr.lock().unwrap(),
            vec!["debug +12ms map: details"]
        );
    }

    #[test]
    fn no_file_is_written_when_files_are_off() {
        let harness = Harness::new(true, false);

        harness.attach();
        harness.log.info(None, "x");
        harness.log.finish(0, None);

        assert_eq!(harness.lines("2026-11-30"), Vec::<String>::new());
        assert!(!harness.root.path().join(".specmap").exists());
    }

    #[test]
    fn finish_with_success_logs_the_duration() {
        let harness = Harness::new(false, true);
        harness.attach();
        harness.tick(850);

        harness.log.finish(0, None);

        assert_eq!(
            harness.lines("2026-11-30").last().unwrap(),
            "2026-11-30T01:56:43Z INFO [P4821] specmap (52.3 MB): Command executed successfully in 0.85s: specmap record --json"
        );
    }

    #[test]
    fn finish_with_a_non_zero_exit_warns() {
        let harness = Harness::new(false, true);
        harness.attach();

        harness.log.finish(1, None);

        assert_eq!(
            harness.lines("2026-11-30").last().unwrap(),
            "2026-11-30T01:56:43Z WARN [P4821] specmap (52.3 MB): Command finished with exit code 1 in 0.00s: specmap record --json"
        );
    }

    #[test]
    fn finish_with_an_error_logs_the_failure_and_its_message() {
        let harness = Harness::new(false, true);
        harness.attach();

        harness
            .log
            .finish(2, Some("specmap.yml exists (use --force)"));

        let lines = harness.lines("2026-11-30");
        assert_eq!(
            lines[lines.len() - 2..],
            vec![
                "2026-11-30T01:56:43Z ERROR [P4821] specmap (52.3 MB): Command failed in 0.00s with exit code 2: specmap record --json",
                "2026-11-30T01:56:43Z ERROR [P4821] specmap (52.3 MB): specmap.yml exists (use --force)",
            ]
        );
    }

    #[test]
    fn a_command_running_past_midnight_moves_to_the_next_day_file() {
        let harness = Harness::new(false, true);
        harness.attach();

        harness.set_at("2026-12-01T00:00:01Z");
        harness.log.info(None, "after midnight");

        assert_eq!(
            harness.lines("2026-12-01"),
            vec!["2026-12-01T00:00:01Z INFO [P4821] specmap (52.3 MB): after midnight"]
        );
    }

    #[test]
    fn an_unwritable_log_warns_once_on_stderr_and_goes_on() {
        let harness = Harness::new(false, true);
        fs::create_dir_all(harness.root.path().join(".specmap")).unwrap();
        fs::write(harness.root.path().join(".specmap/logs"), "not a folder").unwrap();

        harness.attach();
        harness.log.info(None, "one");
        harness.log.info(None, "two");

        assert_eq!(harness.stderr.lock().unwrap().len(), 1);
    }

    #[test]
    fn the_unwritable_log_warning_names_the_file() {
        let harness = Harness::new(false, true);
        fs::create_dir_all(harness.root.path().join(".specmap")).unwrap();
        fs::write(harness.root.path().join(".specmap/logs"), "not a folder").unwrap();

        harness.attach();

        let warning = harness.stderr.lock().unwrap()[0].clone();
        assert!(warning.starts_with("specmap: could not write to "));
        assert!(warning.contains("specmap-2026-11-30.log: "));
    }

    #[test]
    fn silent_logger_accepts_every_call() {
        let logger = silent();

        logger.debug(Topic::Root, "a");
        logger.info(None, "b");
        logger.warn(None, "c");
        logger.error(None, "d");
        logger.attach(Path::new("/nowhere"));
    }
}
