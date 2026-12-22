//! Which versions of an interface fit each other. `fits` is the rule of the
//! server, `crates/core/src/plugins/components/interface.rs` in a.cloud.

use semver::Version;

/// Whether a plugin built against `wanted` can use `offered`.
pub fn fits(wanted: &Version, offered: &Version) -> bool {
    if wanted.major != offered.major {
        return false;
    }
    if !wanted.pre.is_empty() || !offered.pre.is_empty() {
        return (wanted.minor, wanted.patch, &wanted.pre)
            == (offered.minor, offered.patch, &offered.pre);
    }
    if wanted.major == 0 && wanted.minor != offered.minor {
        return false;
    }
    if wanted.major == 0 && wanted.minor == 0 && wanted.patch != offered.patch {
        return false;
    }
    (offered.minor, offered.patch) >= (wanted.minor, wanted.patch)
}

/// Versions with the same line replace each other.
pub fn line(version: &Version) -> (u64, u64, u64) {
    match (version.major, version.minor) {
        (0, 0) => (0, 0, version.patch),
        (0, minor) => (0, minor, 0),
        (major, _) => (major, 0, 0),
    }
}

/// The next version for a change that breaks users.
pub fn next_breaking(version: &Version) -> Version {
    match line(version) {
        (0, 0, patch) => Version::new(0, 0, patch + 1),
        (0, minor, _) => Version::new(0, minor + 1, 0),
        (major, ..) => Version::new(major + 1, 0, 0),
    }
}

/// The next version for something new.
pub fn next_addition(version: &Version) -> Version {
    if version.major == 0 {
        Version::new(0, version.minor, version.patch + 1)
    } else {
        Version::new(version.major, version.minor + 1, 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pair(wanted: &str, offered: &str) -> Result<bool, semver::Error> {
        Ok(fits(&wanted.parse()?, &offered.parse()?))
    }

    #[test]
    fn follows_the_server() -> Result<(), semver::Error> {
        for (wanted, offered) in [("1.0.0", "1.2.0"), ("0.2.0", "0.2.3"), ("0.0.3", "0.0.3")] {
            assert!(pair(wanted, offered)?, "{wanted} {offered}");
        }
        for (wanted, offered) in [
            ("1.2.0", "1.1.0"),
            ("1.0.0", "2.0.0"),
            ("0.2.0", "0.3.0"),
            ("0.0.3", "0.0.4"),
            ("1.0.0-rc.1", "1.0.0"),
        ] {
            assert!(!pair(wanted, offered)?, "{wanted} {offered}");
        }
        Ok(())
    }
}
