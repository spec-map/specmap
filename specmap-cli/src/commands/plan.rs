use crate::cli::PlanArgs;
use crate::context::{CommandError, Context, Outcome};
use specmap_core::selection::{run_order, verdict};
use specmap_engine::project::inspect_project;
use specmap_engine::reports::{plan_dry_report, plan_report};

pub fn run(args: &PlanArgs, context: &Context) -> Result<Outcome, CommandError> {
    let state = inspect_project(&args.root.root, context.log.as_ref())?;
    let total = state.all_specs.len();
    context.note(&verdict(&state.selection, total));
    let order = run_order(&state.selection);
    for spec in &order {
        context.say(spec);
    }
    Ok(if context.dry_run {
        Outcome::new(plan_dry_report(total, &state.selection, &order))
    } else {
        Outcome::new(plan_report(total, &state.selection, &order))
    })
}
