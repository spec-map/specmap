use console::style;
use serde::Serialize;
use specmap_engine::log::Log;
use std::process::ExitCode;
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Pretty,
    Json,
}

pub struct CommandError {
    pub message: String,
    pub exit_code: u8,
}

impl From<anyhow::Error> for CommandError {
    fn from(error: anyhow::Error) -> Self {
        Self {
            message: format!("{error}"),
            exit_code: 1,
        }
    }
}

impl CommandError {
    pub fn usage(message: String) -> Self {
        Self {
            message,
            exit_code: 2,
        }
    }
}

pub struct Outcome {
    pub report: serde_json::Value,
    pub exit_code: i32,
}

impl Outcome {
    pub fn new(report: impl Serialize) -> Self {
        Self::with_exit_code(report, 0)
    }

    pub fn with_exit_code(report: impl Serialize, exit_code: i32) -> Self {
        Self {
            report: serde_json::to_value(report).unwrap(),
            exit_code,
        }
    }
}

pub struct Context {
    pub format: Format,
    pub dry_run: bool,
    pub log: Arc<Log>,
}

impl Context {
    pub fn json(&self) -> bool {
        self.format == Format::Json
    }

    pub fn say(&self, line: &str) {
        if !self.json() {
            println!("{line}");
        }
    }

    pub fn progress(&self, message: &str) {
        let dimmed = style(message).dim().to_string();
        if self.json() {
            eprintln!("{dimmed}");
        } else {
            println!("{dimmed}");
        }
    }

    pub fn note(&self, message: &str) {
        eprintln!("{}", style(message).dim());
    }

    pub fn finish(&self, result: Result<Outcome, CommandError>) -> ExitCode {
        let log = &self.log;
        match result {
            Ok(outcome) => {
                if self.json() {
                    println!("{}", serde_json::to_string_pretty(&outcome.report).unwrap());
                }
                log.finish(outcome.exit_code, None);
                ExitCode::from(outcome.exit_code.clamp(0, 255) as u8)
            }
            Err(error) => {
                log.finish(i32::from(error.exit_code), Some(&error.message));
                if self.json() {
                    println!("{}", serde_json::json!({ "error": error.message }));
                } else {
                    eprintln!("Error: {}", error.message);
                }
                ExitCode::from(error.exit_code)
            }
        }
    }
}
