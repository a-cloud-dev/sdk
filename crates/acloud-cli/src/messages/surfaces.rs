use crate::Failure;

const MIB: u64 = 1024 * 1024;

pub fn no_page() -> Failure {
    Failure::with_fix(
        "surface/ has a script, but there is no page that shows it",
        "Add page/index.tsx with <Surface name=\"…\" label=\"…\" />, or remove the script.",
    )
}

pub fn same_name(path: &str, one: &str, other: &str) -> Failure {
    Failure::with_fix(
        format!("{one} and {other} would both be {path} in the package"),
        "Rename one of them.",
    )
}

pub fn cannot_be_served(file: &str) -> Failure {
    Failure::with_fix(
        format!("{file} has a name or a type the server does not serve"),
        "Use letters, digits, `.`, `_` and `-`, at most 200 characters, and one of these types: \
         js, mjs, wasm, css, json, txt, woff2, woff, ttf, otf, png, jpg, jpeg, webp, gif, svg, \
         docx, xlsx, pptx, pdf, bin, dat.",
    )
}

pub fn one_too_large(file: &str, bytes: u64, limit: u64) -> Failure {
    Failure::with_fix(
        format!(
            "{file} has {} MiB, the server takes at most {} MiB in one file",
            bytes.div_ceil(MIB),
            limit / MIB
        ),
        "Make it smaller or split it.",
    )
}

pub fn all_too_large(bytes: u64, limit: u64) -> Failure {
    Failure::with_fix(
        format!(
            "the files in assets/ and of package_files have {} MiB together, the server takes at most {} MiB",
            bytes.div_ceil(MIB),
            limit / MIB
        ),
        "Remove what neither the surfaces nor the plugin read.",
    )
}

pub fn too_many(count: usize, limit: usize) -> Failure {
    Failure::with_fix(
        format!("the surfaces bring {count} files, the most is {limit}"),
        "Join small files into one.",
    )
}

pub fn no_type_checker() -> Failure {
    Failure::with_fix(
        "the scripts in surface/ cannot be type-checked, because TypeScript is missing",
        "Run: npm install --save-dev typescript",
    )
}

pub fn keeps_unnamed(place: &str) -> Failure {
    Failure::with_fix(
        format!("{place} uses surface.store, but plugin.toml does not say so"),
        "Add to plugin.toml:\n[device]\nkeeps = true\nAn administrator then reads \"Keep data on the devices of people\". Without it every call answers `unavailable`.",
    )
}

pub fn keeps_unused() -> Failure {
    Failure::with_fix(
        "plugin.toml has keeps = true under [device], but no script in surface/ uses surface.store",
        "Remove it from plugin.toml.",
    )
}

pub fn wrong_types(shown: &str) -> Failure {
    Failure::with_fix(
        format!("the scripts in surface/ have wrong types\n{}", shown.trim()),
        "Fix them and run: acloud-plugin check",
    )
}
