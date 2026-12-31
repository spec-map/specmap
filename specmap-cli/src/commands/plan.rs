use crate::cli::PlanArgs;
use crate::context::{CommandError, Context, Outcome};
use specmap_core::selection::{run_order, verdict};
use specmap_engine::project::inspect_project;
use specmap_engine::reports::{plan_dry_report, plan_report};
use specmap_engine::server::plan_through_server;

pub fn run(args: &PlanArgs, context: &Context) -> Result<Outcome, CommandError> {
    let (total, selection) = match args.server.settings()? {
        Some(settings) => {
            let plan = plan_through_server(&args.root.root, &settings, context.log.as_ref())?;
            (plan.all_specs.len(), plan.selection)
        }
        None => {
            let state = inspect_project(&args.root.root, context.log.as_ref())?;
            (state.all_specs.len(), state.selection)
        }
    };
    context.note(&verdict(&selection, total));
    let order = run_order(&selection);
    for spec in &order {
        context.say(spec);
    }
    Ok(if context.dry_run {
        Outcome::new(plan_dry_report(total, &selection, &order))
    } else {
        Outcome::new(plan_report(total, &selection, &order))
    })
}
