use crate::cli::RunArgs;
use crate::commands::map::green;
use crate::context::{CommandError, Context, Outcome};
use specmap_core::selection::{full_run, run_order, verdict};
use specmap_core::types::HistoryCommand;
use specmap_engine::log::{Logger, Topic};
use specmap_engine::project::{ProjectState, inspect_project, plan_traced_run, run_and_save};
use specmap_engine::reports::{
    nothing_to_save, run_dry_report, run_report, shadow_lines, shadow_report,
};
use specmap_engine::rspec::{RspecOutput, RunError, command_line, run_untraced, untraced_command};

pub fn run(args: &RunArgs, context: &Context) -> Result<Outcome, CommandError> {
    let log = context.log.as_ref();
    let state = inspect_project(&args.root().root, log)?;
    let total = state.all_specs.len();
    let mut specs = run_order(&state.selection);
    if args.shadow {
        let skipped: Vec<String> = state
            .all_specs
            .iter()
            .filter(|spec| !specs.contains(spec))
            .cloned()
            .collect();
        specs.extend(skipped);
    }
    if specs.is_empty() {
        context.say(&green(&verdict(&state.selection, total)));
        return Ok(if context.dry_run {
            Outcome::new(run_dry_report(
                total,
                &state.selection,
                None,
                &nothing_to_save(),
            ))
        } else {
            Outcome::new(run_report(total, &state.selection, &[], &[], 0))
        });
    }
    if args.untraced {
        return run_selection_untraced(&state, &specs, total, context);
    }
    let why = if args.shadow {
        " (shadow: every spec runs)".to_string()
    } else {
        state
            .selection
            .full_reason
            .as_ref()
            .filter(|_| state.selection.full)
            .map(|reason| format!(" ({reason})"))
            .unwrap_or_default()
    };
    if context.dry_run {
        let plan = plan_traced_run(&state, &specs, log)?;
        context.say(&format!(
            "would run {} of {total} specs{why}: {}",
            specs.len(),
            command_line(&plan.command)
        ));
        for line in &plan.save_lines {
            context.say(line);
        }
        return Ok(Outcome::new(run_dry_report(
            total,
            &state.selection,
            Some(&plan.command),
            &plan.save,
        )));
    }
    let headline = if args.shadow {
        format!("running {} of {total} specs{why}", specs.len())
    } else {
        verdict(&state.selection, total)
    };
    context.progress(&headline);
    let stdio = if context.json() {
        RspecOutput::Stderr
    } else {
        RspecOutput::Inherit
    };
    let outcome = match run_and_save(
        &state,
        &specs,
        state.selection.full,
        HistoryCommand::Run,
        stdio,
        log,
    ) {
        Ok(outcome) => outcome,
        Err(error) => match error.downcast_ref::<RunError>() {
            Some(RunError::TracerUnavailable(unavailable)) => {
                let message = format!(
                    "Full run: {unavailable} Running every spec untraced, and the map is left unchanged."
                );
                log.warn(Some(Topic::Rspec), &message);
                context.progress(&message);
                let exit_code = run_untraced(&state.root, &state.config, &state.all_specs, stdio)?;
                let selection = full_run(
                    &state.all_specs,
                    &unavailable.to_string(),
                    state.selection.changed_files.clone(),
                );
                return Ok(Outcome::with_exit_code(
                    run_report(total, &selection, &state.all_specs, &[], exit_code),
                    exit_code,
                ));
            }
            _ => return Err(error.into()),
        },
    };
    let exit_code = outcome.result.exit_code;
    let mut report = run_report(
        total,
        &state.selection,
        &specs,
        &outcome.result.failed_specs,
        exit_code,
    );
    if args.shadow {
        let shadow = shadow_report(&state.selection, &outcome.result.failed_specs);
        for line in shadow_lines(&shadow, total) {
            context.say(&line);
        }
        report.shadow = Some(shadow);
        report.verdict = headline;
    }
    Ok(Outcome::with_exit_code(report, exit_code))
}

fn run_selection_untraced(
    state: &ProjectState,
    specs: &[String],
    total: usize,
    context: &Context,
) -> Result<Outcome, CommandError> {
    let headline = verdict(&state.selection, total);
    if context.dry_run {
        let command = untraced_command(&state.config, specs);
        context.say(&format!(
            "would run {} of {total} specs, untraced: {}",
            specs.len(),
            command_line(&command)
        ));
        return Ok(Outcome::new(run_dry_report(
            total,
            &state.selection,
            Some(&command),
            &nothing_to_save(),
        )));
    }
    context.progress(&format!("{headline}, untraced: the map is left unchanged"));
    let stdio = if context.json() {
        RspecOutput::Stderr
    } else {
        RspecOutput::Inherit
    };
    let exit_code = run_untraced(&state.root, &state.config, specs, stdio)?;
    Ok(Outcome::with_exit_code(
        run_report(total, &state.selection, specs, &[], exit_code),
        exit_code,
    ))
}
