use crate::Failure;

pub fn unreadable(plugin: &str) -> Failure {
    Failure::with_fix(
        format!("the events of {plugin} cannot be read"),
        format!("Build {plugin} again, then run: acloud-plugin add {plugin}"),
    )
}

pub fn not_published(source: &str, name: &str) -> Failure {
    Failure::with_fix(
        format!(
            "the plugin listens to the event {name} of {source}, which {source} does not publish"
        ),
        format!("Run: acloud-plugin add {source}, then name one of its events in #[on(..)]"),
    )
}
