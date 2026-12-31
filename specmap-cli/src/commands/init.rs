use crate::cli::InitArgs;
use crate::context::{CommandError, Context, Outcome};
use specmap_config::{CONFIG_FILE, DEFAULT_CONFIG_YAML, STATE_GITIGNORE, STATE_GITIGNORE_CONTENT};
use specmap_engine::diagnostics::{init_line, root_line};
use specmap_engine::log::{Logger, Topic};
use specmap_engine::reports::{init_dry_line, init_dry_report, init_report};
use specmap_engine::root::project_folder;
use std::fs;

pub fn run(args: &InitArgs, context: &Context) -> Result<Outcome, CommandError> {
    let log = context.log.as_ref();
    let root = project_folder(&args.root.root)?;
    log.debug(
        Topic::Root,
        &root_line(&args.root.root, &root.to_string_lossy()),
    );
    let path = root.join(CONFIG_FILE);
    let display = path.to_string_lossy().into_owned();
    let existing = path.exists();
    log.debug(Topic::Init, &init_line(&display, existing, args.force));
    log.attach(&root);
    if existing && !args.force {
        return Err(CommandError::usage(format!(
            "{display} exists (use --force)"
        )));
    }
    if context.dry_run {
        let report = init_dry_report(&display, existing);
        context.say(&init_dry_line(&report));
        return Ok(Outcome::new(report));
    }
    let folder = path.parent().expect("the config file is inside a folder");
    fs::create_dir_all(folder).map_err(anyhow::Error::from)?;
    fs::write(&path, DEFAULT_CONFIG_YAML).map_err(anyhow::Error::from)?;
    let gitignore = root.join(STATE_GITIGNORE);
    if !gitignore.exists() {
        fs::write(&gitignore, STATE_GITIGNORE_CONTENT).map_err(anyhow::Error::from)?;
    }
    let replaced = if existing {
        " (replacing the existing file)"
    } else {
        ""
    };
    log.info(Some(Topic::Init), &format!("Wrote {display}{replaced}"));
    context.say(&format!("wrote {display}"));
    Ok(Outcome::new(init_report(&display, existing)))
}
