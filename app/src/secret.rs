//! The 256-bit secret that pairs two Macs. It is a key and not a password, so it is always random.

use crate::error::Result;
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use zeroize::Zeroizing;

pub const SECRET_LENGTH: usize = 32;
pub type Secret = Zeroizing<[u8; SECRET_LENGTH]>;

pub fn default_path() -> Result<PathBuf> {
    let home = std::env::var_os("HOME").ok_or("HOME is not set")?;
    Ok(PathBuf::from(home).join(".config/sidehop/secret"))
}

pub fn generate() -> Result<Secret> {
    let mut secret = Zeroizing::new([0; SECRET_LENGTH]);
    getrandom::fill(secret.as_mut()).map_err(|error| format!("no randomness: {error}"))?;
    Ok(secret)
}

pub fn to_hex(secret: &Secret) -> Zeroizing<String> {
    Zeroizing::new(secret.iter().map(|byte| format!("{byte:02x}")).collect())
}

pub fn parse(text: &str) -> Result<Secret> {
    let text = text.trim().as_bytes();
    if text.len() != 2 * SECRET_LENGTH {
        return Err(format!("the secret must have {} hexadecimal digits", 2 * SECRET_LENGTH).into());
    }
    let mut secret = Zeroizing::new([0; SECRET_LENGTH]);
    for (byte, pair) in secret.iter_mut().zip(text.as_chunks::<2>().0) {
        *byte = (digit(pair[0])? << 4) | digit(pair[1])?;
    }
    Ok(secret)
}

fn digit(character: u8) -> Result<u8> {
    let value = char::from(character).to_digit(16).ok_or("the secret has a character that isn't hexadecimal")?;
    Ok(value as u8)
}

/// Never overwrites a secret, since that would silently unpair the other Mac.
pub fn save(path: &Path, secret: &Secret) -> Result<()> {
    if let Some(folder) = path.parent() {
        fs::DirBuilder::new().recursive(true).mode(0o700).create(folder)?;
    }
    let mut file = match OpenOptions::new().write(true).create_new(true).mode(0o600).open(path) {
        Err(error) if error.kind() == ErrorKind::AlreadyExists => {
            return Err(format!("{} already exists; delete it first to pair again", path.display()).into());
        }
        other => other?,
    };
    file.write_all(to_hex(secret).as_bytes())?;
    Ok(())
}

/// Forgets the secret, if there is one.
pub fn delete(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != ErrorKind::NotFound => Err(error.into()),
        _ => Ok(()),
    }
}

/// Returns the secret of this Mac, and creates it if there is none.
pub fn load_or_create(path: &Path) -> Result<Secret> {
    if !path.exists() {
        save(path, &generate()?)?;
    }
    load(path)
}

pub fn load(path: &Path) -> Result<Secret> {
    let metadata = fs::metadata(path)
        .map_err(|error| format!("can't read {} ({error}); run `sidehop init` or `sidehop pair`", path.display()))?;
    if metadata.permissions().mode() & 0o077 != 0 {
        return Err(format!("others can read {0}; run `chmod 600 {0}`", path.display()).into());
    }
    parse(&Zeroizing::new(fs::read_to_string(path)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temporary(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("sidehop-{}-{name}", std::process::id())).join("secret")
    }

    #[test]
    fn a_saved_secret_loads_back_and_is_private() {
        let path = temporary("save");
        let secret = generate().unwrap();
        save(&path, &secret).unwrap();
        assert_eq!(*load(&path).unwrap(), *secret);
        assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
        assert!(save(&path, &secret).is_err(), "it must not overwrite");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
        assert!(load(&path).is_err(), "it must refuse a file that others can read");
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn malformed_secrets_are_refused() {
        assert!(parse("").is_err());
        assert!(parse(&"a".repeat(63)).is_err());
        assert!(parse(&"g".repeat(64)).is_err());
        assert!(parse(&"é".repeat(32)).is_err());
        assert_eq!(*parse(&format!(" {}\n", "0F".repeat(32))).unwrap(), [15; 32]);
    }

    #[test]
    fn generated_secrets_differ() {
        assert_ne!(*generate().unwrap(), *generate().unwrap());
    }

    #[test]
    fn the_secret_is_created_once_and_can_be_forgotten() {
        let path = temporary("create");
        let first = load_or_create(&path).unwrap();
        assert_eq!(*load_or_create(&path).unwrap(), *first);
        delete(&path).unwrap();
        delete(&path).unwrap();
        assert_ne!(*load_or_create(&path).unwrap(), *first);
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }
}
