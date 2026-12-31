use crate::context::{CommandError, Context, Outcome};
use specmap_engine::version::{current_runtime, version_line, version_report};

pub fn run(context: &Context) -> Result<Outcome, CommandError> {
    let report = version_report(env!("CARGO_PKG_VERSION"), current_runtime());
    context.say(&version_line("specmap", &report));
    Ok(Outcome::new(report))
}
