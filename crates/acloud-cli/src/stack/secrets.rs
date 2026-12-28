use std::net::TcpListener;
use std::path::PathBuf;

use crate::messages::finish;
use crate::messages::stack as messages;
use crate::{Result, keys, messages as general, user};

pub struct Secrets {
    pub folder: PathBuf,
    pub admin: String,
    pub database: String,
}

pub fn folder(plugin: &str) -> Result<PathBuf> {
    Ok(user::folder()?.join("dev").join(plugin))
}

fn random() -> Result<String> {
    let mut bytes = [0u8; 18];
    getrandom::fill(&mut bytes).map_err(finish::no_random)?;
    Ok(keys::hex(&bytes))
}

fn kept(path: PathBuf, make: impl FnOnce() -> Result<String>) -> Result<String> {
    if path.exists() {
        let text = std::fs::read_to_string(&path).map_err(|e| general::file(&path, e))?;
        return Ok(text.trim().to_owned());
    }
    let value = make()?;
    user::create_private(&path, value.as_bytes())?;
    Ok(value)
}

pub fn load(plugin: &str) -> Result<Secrets> {
    let folder = folder(plugin)?;
    user::ensure(&user::folder()?)?;
    user::ensure(&folder)?;
    Ok(Secrets {
        admin: kept(folder.join("password"), random)?,
        database: kept(folder.join("database-password"), random)?,
        folder,
    })
}

fn is_free(port: u16) -> bool {
    TcpListener::bind(("127.0.0.1", port)).is_ok()
}

/// The port you chose, else the one of the last run, else a free one: another
/// program may have taken the remembered one in the meantime.
pub fn port(secrets: &Secrets) -> Result<u16> {
    if let Some(chosen) = std::env::var("ACLOUD_DEV_PORT")
        .ok()
        .and_then(|text| text.parse().ok())
    {
        return if is_free(chosen) {
            Ok(chosen)
        } else {
            Err(messages::port_taken(chosen))
        };
    }
    let remembered = remembered_port(secrets)?;
    if is_free(remembered) {
        return Ok(remembered);
    }
    let place = secrets.folder.join("port");
    std::fs::remove_file(&place).map_err(|e| general::file(&place, e))?;
    remembered_port(secrets)
}

fn remembered_port(secrets: &Secrets) -> Result<u16> {
    let text = kept(secrets.folder.join("port"), || {
        let free = TcpListener::bind("127.0.0.1:0").and_then(|found| found.local_addr());
        Ok(free.map_err(messages::no_port)?.port().to_string())
    })?;
    text.parse()
        .map_err(|_| messages::no_port("the remembered one is unreadable"))
}

#[cfg(test)]
mod tests {
    use std::net::TcpListener;

    use super::{Secrets, port};

    #[test]
    fn a_port_another_program_took_meanwhile_is_left_to_it() {
        let folder = std::env::temp_dir().join(format!("acloud-port-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let secrets = Secrets {
            folder: folder.clone(),
            admin: String::new(),
            database: String::new(),
        };
        let first = port(&secrets).unwrap();
        let other = TcpListener::bind(("127.0.0.1", first)).unwrap();
        let second = port(&secrets).unwrap();
        drop(other);
        let third = port(&secrets).unwrap();
        std::fs::remove_dir_all(&folder).unwrap();

        assert_ne!(first, second);
        assert_eq!(second, third);
    }
}
