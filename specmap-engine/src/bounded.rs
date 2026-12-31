use std::io::Read;
use std::process::{Command, Output, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

const POLL: Duration = Duration::from_millis(10);
const PIPE_GRACE: Duration = Duration::from_secs(1);

#[derive(Debug)]
pub enum BoundedError {
    Spawn(std::io::Error),
    TimedOut(Duration),
}

impl std::fmt::Display for BoundedError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Spawn(error) => write!(formatter, "{error}"),
            Self::TimedOut(limit) => write!(formatter, "no answer within {}s", limit.as_secs()),
        }
    }
}

fn drain<R: Read + Send + 'static>(stream: Option<R>) -> Receiver<Vec<u8>> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut bytes = Vec::new();
        if let Some(mut stream) = stream {
            let _ = stream.read_to_end(&mut bytes);
        }
        let _ = sender.send(bytes);
    });
    receiver
}

fn collect(receiver: &Receiver<Vec<u8>>) -> Vec<u8> {
    receiver.recv_timeout(PIPE_GRACE).unwrap_or_default()
}

pub fn first_line(bytes: &[u8]) -> Option<String> {
    String::from_utf8_lossy(bytes)
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(str::to_string)
}

pub fn output_within(command: &mut Command, limit: Duration) -> Result<Output, BoundedError> {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(BoundedError::Spawn)?;
    let stdout = drain(child.stdout.take());
    let stderr = drain(child.stderr.take());
    let deadline = Instant::now() + limit;
    loop {
        match child.try_wait().map_err(BoundedError::Spawn)? {
            Some(status) => {
                return Ok(Output {
                    status,
                    stdout: collect(&stdout),
                    stderr: collect(&stderr),
                });
            }
            None if Instant::now() >= deadline => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(BoundedError::TimedOut(limit));
            }
            None => thread::sleep(POLL),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shell(script: &str) -> Command {
        let mut command = Command::new("sh");
        command.args(["-c", script]);
        command
    }

    #[test]
    fn returns_the_output_of_a_command_that_finishes() {
        let output = output_within(&mut shell("printf hello"), Duration::from_secs(5)).unwrap();
        assert_eq!(output.stdout, b"hello");
    }

    #[test]
    fn returns_the_exit_status_of_a_failing_command() {
        let output = output_within(&mut shell("exit 3"), Duration::from_secs(5)).unwrap();
        assert_eq!(output.status.code(), Some(3));
    }

    #[test]
    fn returns_what_a_command_wrote_to_stderr() {
        let output = output_within(&mut shell("printf oops >&2"), Duration::from_secs(5)).unwrap();
        assert_eq!(output.stderr, b"oops");
    }

    #[test]
    fn gives_up_on_a_command_that_does_not_finish() {
        let started = Instant::now();
        let result = output_within(&mut shell("sleep 30"), Duration::from_millis(200));
        assert!(matches!(result, Err(BoundedError::TimedOut(_))));
        assert!(started.elapsed() < Duration::from_secs(10));
    }

    #[test]
    fn reports_a_program_that_cannot_start() {
        let result = output_within(
            &mut Command::new("specmap-no-such-program"),
            Duration::from_secs(5),
        );
        assert!(matches!(result, Err(BoundedError::Spawn(_))));
    }

    #[test]
    fn first_line_skips_blank_lines_and_trims() {
        assert_eq!(first_line(b"\n  boom  \nlater"), Some("boom".to_string()));
    }

    #[test]
    fn first_line_of_nothing_is_none() {
        assert_eq!(first_line(b" \n"), None);
    }

    #[test]
    fn names_the_limit_in_the_timeout_message() {
        let error = BoundedError::TimedOut(Duration::from_secs(30));
        assert_eq!(error.to_string(), "no answer within 30s");
    }
}
