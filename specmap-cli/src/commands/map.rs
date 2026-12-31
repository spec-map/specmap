use crate::cli::RecordArgs;
use crate::context::{CommandError, Context, Outcome};
use console::style;
use specmap_core::types::HistoryCommand;
use specmap_engine::project::{inspect_project, plan_traced_run, run_and_save};
use specmap_engine::reports::{record_dry_report, record_report, record_summary};
use specmap_engine::rspec::{RspecOutput, command_line};
use specmap_engine::server::upload_recording;

pub fn run(args: &RecordArgs, context: &Context) -> Result<Outcome, CommandError> {
    let log = context.log.as_ref();
    let server = args.server.settings()?;
    let state = inspect_project(&args.map.root.root, log)?;
    let total = state.all_specs.len();
    if context.dry_run {
        let plan = plan_traced_run(&state, &state.all_specs, log)?;
        context.say(&format!(
            "would run {total} spec files: {}",
            command_line(&plan.command)
        ));
        for line in &plan.save_lines {
            context.say(line);
        }
        return Ok(Outcome::new(record_dry_report(
            total,
            &plan.command,
            &plan.save,
        )));
    }
    context.progress(&format!("mapping {total} spec files..."));
    let stdio = if context.json() {
        RspecOutput::Stderr
    } else {
        RspecOutput::Inherit
    };
    let outcome = run_and_save(
        &state,
        &state.all_specs,
        true,
        HistoryCommand::Record,
        stdio,
        log,
    )?;
    if let Some(settings) = &server {
        let receipt = upload_recording(settings, &state, &outcome, log)?;
        context.progress(&format!(
            "uploaded the recording to {} (map {}, version {})",
            settings.url, receipt.map_id, receipt.version
        ));
    }
    let report = record_report(total, &outcome.next, outcome.result.exit_code);
    context.say(&record_summary(&report));
    Ok(Outcome::with_exit_code(report, outcome.result.exit_code))
}

pub fn green(text: &str) -> String {
    style(text).green().to_string()
}
