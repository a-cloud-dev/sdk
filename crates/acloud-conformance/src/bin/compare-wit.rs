//! `cargo run -p acloud-conformance --bin compare-wit -- <platform wit folder>`

use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut arguments = std::env::args_os().skip(1).map(PathBuf::from);
    let Some(platform) = arguments.next() else {
        eprintln!("say where the platform interfaces are: compare-wit <folder> [sdk folder]");
        return ExitCode::from(2);
    };
    let sdk = arguments
        .next()
        .unwrap_or_else(|| PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../wit")));
    match acloud_conformance::wit::differences(&sdk, &platform) {
        Ok(found) if found.is_empty() => {
            println!("the interfaces agree");
            ExitCode::SUCCESS
        }
        Ok(found) => {
            for line in found {
                println!("{line}");
            }
            ExitCode::FAILURE
        }
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::from(2)
        }
    }
}
