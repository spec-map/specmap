use specmap_core::requirements::report_lines;
use specmap_engine::requirements_files::check_repository;
use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    match check_repository(&root) {
        Ok(report) => {
            println!("{}", report_lines(&report).join("\n"));
            if report.problems.is_empty() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(error) => {
            eprintln!("Error: {error:#}");
            ExitCode::FAILURE
        }
    }
}
