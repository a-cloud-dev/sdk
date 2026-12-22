use crate::Failure;

pub fn unreadable(plugin: &str) -> Failure {
    Failure::with_fix(
        format!("the events of {plugin} cannot be read"),
        format!("Build {plugin} again, then run: acloud add {plugin}"),
    )
}

pub fn not_published(source: &str, name: &str) -> Failure {
    Failure::with_fix(
        format!(
            "the plugin listens to the event {name} of {source}, which {source} does not publish"
        ),
        format!("Run: acloud add {source}, then name one of its events in #[on(..)]"),
    )
}

pub fn no_longer_heard(changes: &[String], major: u64) -> Failure {
    Failure::with_fix(
        format!(
            "other plugins that listen to this one would hear less:\n  {}",
            changes.join("\n  ")
        ),
        format!(
            "Keep the event, or raise the version in Cargo.toml to {}.0.0",
            major + 1
        ),
    )
}
