use std::fmt::Display;

use crate::Failure;

pub fn not_local(address: &str) -> Failure {
    Failure::with_fix(
        format!("`{address}` is not an a.cloud on this computer"),
        "Start one here and use its address, for example http://127.0.0.1:8000",
    )
}

pub fn unreachable(address: &str, problem: impl Display) -> Failure {
    Failure::with_fix(
        format!("{address} does not answer: {problem}"),
        "Start your a.cloud, or name another one with --server.",
    )
}

pub fn no_administrator_yet(address: &str) -> Failure {
    Failure::with_fix(
        "this a.cloud has no administrator yet",
        format!("Open {address} in a browser, create it, then run acloud-plugin dev again."),
    )
}

pub fn sign_in_refused(reason: &str) -> Failure {
    Failure::with_fix(
        format!("signing in did not work{reason}"),
        "Run acloud-plugin dev again with the name and password of an administrator.",
    )
}

pub fn own_sign_in_refused(reason: &str) -> Failure {
    Failure::with_fix(
        format!("signing in to your development a.cloud did not work: {reason}"),
        "If its password was changed, start empty: acloud-plugin dev --fresh",
    )
}

pub fn not_an_administrator() -> Failure {
    Failure::with_fix(
        "this account is not an administrator",
        "Sign in with an administrator account.",
    )
}

pub fn server_refused(step: &str, reason: &str) -> Failure {
    Failure::new(format!("the server did not {step}: {reason}"))
}

pub fn installed_from_elsewhere(plugin: &str) -> Failure {
    Failure::with_fix(
        format!("this a.cloud offers {plugin} from another source"),
        "Remove that one in the administration, or use another a.cloud for development.",
    )
}

pub fn needs_choice(interface: &str) -> Failure {
    Failure::with_fix(
        format!("several installed apps provide {interface}"),
        "Install the plugin once by hand in the administration and choose one.",
    )
}

pub fn cannot_listen(problem: &impl Display) -> Failure {
    Failure::new(format!("cannot listen on this computer: {problem}"))
}

pub fn already_runs(plugin: &str) -> Failure {
    Failure::with_fix(
        format!("acloud-plugin dev already runs for {plugin}"),
        "Go on in that window, or stop it there with Ctrl-C first.",
    )
}

pub fn source_port_taken(port: u16, problem: &impl Display) -> Failure {
    Failure::with_fix(
        format!(
            "port {port}, from which your a.cloud reads this plugin, cannot be opened: {problem}"
        ),
        format!(
            "Stop the program that uses port {port}, most likely another acloud-plugin dev of this plugin."
        ),
    )
}

pub fn source_of_another_key(name: &str) -> Failure {
    Failure::with_fix(
        format!("this a.cloud already has a source `{name}` with another signing key"),
        "Use the key it was added with, or another a.cloud. Your own one starts empty with: acloud-plugin dev --fresh",
    )
}

pub fn source_elsewhere(name: &str, address: &str) -> Failure {
    Failure::with_fix(
        format!("this a.cloud reads the source `{name}` from {address}, not from this command"),
        "Use another a.cloud. Your own one starts empty with: acloud-plugin dev --fresh",
    )
}

pub fn source_not_listed(address: &str) -> Failure {
    Failure::with_fix(
        format!("the development source {address} was added, but the server does not list it"),
        "Sign in with an administrator account and look at the sources in the administration.",
    )
}
