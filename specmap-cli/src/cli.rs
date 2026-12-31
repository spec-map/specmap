use crate::commands;
use crate::context::{CommandError, Context, Format, Outcome};
use clap::{Args, Parser, Subcommand, ValueEnum};
use specmap_engine::log::{Log, LogOptions};
use specmap_engine::server::{KEY_VARIABLE, ServerSettings};
use std::ffi::OsString;
use std::process::ExitCode;
use std::sync::Arc;

#[derive(Parser)]
#[command(
    name = "specmap",
    version,
    about = "Run only the RSpec specs a change can affect"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

type Runner = Box<dyn FnOnce(&Context) -> Result<Outcome, CommandError>>;

#[derive(Clone, Copy, ValueEnum)]
pub enum FormatArg {
    Pretty,
    Json,
}

#[derive(Args)]
pub struct OutputArgs {
    #[arg(
        long,
        value_enum,
        conflicts_with = "json",
        help = "output format (--json is short for --format json)"
    )]
    format: Option<FormatArg>,
    #[arg(long, help = "same as --format json")]
    json: bool,
    #[arg(
        long,
        help = "report what the command would write, delete or run, and change nothing"
    )]
    pub dry_run: bool,
}

impl OutputArgs {
    fn format(&self) -> Format {
        if self.json || matches!(self.format, Some(FormatArg::Json)) {
            Format::Json
        } else {
            Format::Pretty
        }
    }
}

#[derive(Args)]
pub struct RootArg {
    #[arg(long, default_value = ".", help = "project root")]
    pub root: String,
}

#[derive(Args)]
pub struct DebugArg {
    #[arg(long, help = "also log to stderr how the command reached its result")]
    pub debug: bool,
}

#[derive(Args)]
pub struct ServerArgs {
    #[arg(
        long,
        env = "SPECMAP_SERVER_URL",
        help = "specmap server to record to or plan with, the API key is read from SPECMAP_API_KEY"
    )]
    pub server: Option<String>,
    #[arg(
        long,
        env = "SPECMAP_SERVER_BRANCH",
        help = "branch whose map the server keeps [default: main]"
    )]
    pub server_branch: Option<String>,
}

impl ServerArgs {
    pub fn settings(&self) -> Result<Option<ServerSettings>, CommandError> {
        ServerSettings::resolve(
            self.server.as_deref(),
            std::env::var(KEY_VARIABLE).ok().as_deref(),
            self.server_branch.as_deref(),
        )
        .map_err(|error| CommandError::usage(error.to_string()))
    }
}

#[derive(Args)]
pub struct InitArgs {
    #[command(flatten)]
    output: OutputArgs,
    #[command(flatten)]
    pub root: RootArg,
    #[command(flatten)]
    pub debug: DebugArg,
    #[arg(long, help = "overwrite an existing config")]
    pub force: bool,
}

#[derive(Args)]
pub struct MapArgs {
    #[command(flatten)]
    output: OutputArgs,
    #[command(flatten)]
    pub root: RootArg,
    #[command(flatten)]
    pub debug: DebugArg,
}

#[derive(Args)]
pub struct RecordArgs {
    #[command(flatten)]
    pub map: MapArgs,
    #[command(flatten)]
    pub server: ServerArgs,
}

#[derive(Args)]
pub struct RunArgs {
    #[command(flatten)]
    map: MapArgs,
    #[arg(
        long,
        help = "Run every spec, and report the specs selection would have skipped and any of them that failed"
    )]
    pub shadow: bool,
    #[arg(
        long,
        conflicts_with = "shadow",
        help = "Run only the affected specs with the plain test command: no tracing, and the map is left unchanged"
    )]
    pub untraced: bool,
}

impl RunArgs {
    pub fn root(&self) -> &RootArg {
        &self.map.root
    }
}

#[derive(Args)]
pub struct PlanArgs {
    #[command(flatten)]
    output: OutputArgs,
    #[command(flatten)]
    pub root: RootArg,
    #[command(flatten)]
    pub server: ServerArgs,
}

#[derive(Args)]
pub struct VersionArgs {
    #[command(flatten)]
    output: OutputArgs,
}

#[derive(Subcommand)]
enum Command {
    #[command(about = "Write a commented .specmap/specmap.yml under the project root")]
    Init(InitArgs),
    #[command(about = "Run every spec with tracing and build a new map")]
    Map(RecordArgs),
    #[command(
        about = "Print the specs affected by the changes since the recorded map (runs nothing)"
    )]
    Plan(PlanArgs),
    #[command(
        about = "Run only the affected specs with tracing, then update the map (full run when there is no map)"
    )]
    Run(RunArgs),
    #[command(
        about = "Print the specmap version, the map format version and the oldest supported Ruby"
    )]
    Version(VersionArgs),
}

fn json_requested(args: &[OsString]) -> bool {
    let mut previous_format = false;
    for arg in args.iter().skip(1) {
        let text = arg.to_string_lossy();
        if text == "--" {
            return false;
        }
        if text == "--json" || text == "--format=json" || (previous_format && text == "json") {
            return true;
        }
        previous_format = text == "--format";
    }
    false
}

fn print_json_error(message: &str) {
    println!("{}", serde_json::json!({ "error": message }));
}

pub fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().collect();
    let cli = match Cli::try_parse_from(&args) {
        Ok(cli) => cli,
        Err(error) if error.use_stderr() && json_requested(&args) => {
            print_json_error(error.render().to_string().trim_end());
            return ExitCode::from(2);
        }
        Err(error) => error.exit(),
    };
    let command_line = args
        .iter()
        .skip(1)
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join(" ");
    let (format, dry_run, debug, run): (Format, bool, bool, Runner) = match cli.command {
        Command::Init(args) => (
            args.output.format(),
            args.output.dry_run,
            args.debug.debug,
            Box::new(move |context| commands::init::run(&args, context)),
        ),
        Command::Map(args) => (
            args.map.output.format(),
            args.map.output.dry_run,
            args.map.debug.debug,
            Box::new(move |context| commands::map::run(&args, context)),
        ),
        Command::Plan(args) => (
            args.output.format(),
            args.output.dry_run,
            false,
            Box::new(move |context| commands::plan::run(&args, context)),
        ),
        Command::Run(args) => (
            args.map.output.format(),
            args.map.output.dry_run,
            args.map.debug.debug,
            Box::new(move |context| commands::run::run(&args, context)),
        ),
        Command::Version(args) => (
            args.output.format(),
            args.output.dry_run,
            false,
            Box::new(commands::version::run),
        ),
    };
    let keeps_log = !dry_run && !command_line.starts_with("version");
    let log = Arc::new(Log::new(LogOptions::new(
        debug,
        keeps_log,
        &format!("specmap {command_line}"),
    )));
    let context = Context {
        format,
        dry_run,
        log,
    };
    context.finish(run(&context))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<OsString> {
        std::iter::once("specmap")
            .chain(values.iter().copied())
            .map(OsString::from)
            .collect()
    }

    #[test]
    fn json_is_not_requested_without_a_format() {
        assert!(!json_requested(&args(&[])));
        assert!(!json_requested(&args(&["--root", "."])));
    }

    #[test]
    fn json_is_requested_by_the_json_flag() {
        assert!(json_requested(&args(&["--json"])));
    }

    #[test]
    fn json_is_requested_by_format_and_a_separate_value() {
        assert!(json_requested(&args(&["--root", ".", "--format", "json"])));
    }

    #[test]
    fn json_is_requested_by_format_with_an_equals_sign() {
        assert!(json_requested(&args(&["--format=json"])));
    }

    #[test]
    fn pretty_is_not_json() {
        assert!(!json_requested(&args(&["--format", "pretty"])));
        assert!(!json_requested(&args(&["--format=pretty"])));
    }

    #[test]
    fn anything_after_the_separator_is_ignored() {
        assert!(!json_requested(&args(&["--", "--json"])));
        assert!(!json_requested(&args(&["--format", "--"])));
    }

    #[test]
    fn a_root_value_is_not_taken_for_a_format() {
        assert!(!json_requested(&args(&["--root", "json"])));
    }
}
