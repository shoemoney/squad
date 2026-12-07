//! Private bearer-token files, shared by the MCP HTTP server and the web front end.
use std::path::Path;
use subtle::ConstantTimeEq;

/// The longest token (and token file) Squad reads.
pub const MAX_TOKEN_BYTES: usize = 16 * 1024;
/// The shortest token Squad accepts.
pub const MIN_TOKEN_BYTES: usize = 32;

/// A token is 32 to 16384 bytes of URL-safe characters (an optional run of `=` may end it).
pub fn valid_token(token: &str) -> bool {
    let value = token.trim_end_matches('=');
    !value.is_empty()
        && (MIN_TOKEN_BYTES..=MAX_TOKEN_BYTES).contains(&token.len())
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-._~+/".contains(&byte))
}

/// Compare two secrets without leaking where they differ.
pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    bool::from(a.ct_eq(b))
}

/// A fresh random token: 32 random bytes as 64 lowercase hex characters.
pub fn generate() -> String {
    use rand::Rng;
    let mut rng = rand::rng();
    (0..32)
        .map(|_| format!("{:02x}", rng.random::<u8>()))
        .collect()
}

/// The token file must be a private (0600) regular file that is not a symbolic link.
/// `what` names the file in error messages, for example `MCP bearer token file`.
#[cfg(unix)]
pub fn read_token_file(path: &Path, what: &str) -> Result<Vec<u8>, String> {
    use std::{io::Read, os::unix::fs::PermissionsExt};
    let link = std::fs::symlink_metadata(path).map_err(|_| format!("could not open {what}"))?;
    if link.file_type().is_symlink() {
        return Err(format!("{what} must not be a symbolic link"));
    }
    let file = std::fs::File::open(path).map_err(|_| format!("could not open {what}"))?;
    let metadata = file
        .metadata()
        .map_err(|_| format!("could not inspect {what}"))?;
    if !metadata.is_file() || metadata.permissions().mode() & 0o077 != 0 {
        return Err(format!("{what} must be a private regular file (chmod 600)"));
    }
    let mut contents = String::new();
    file.take((MAX_TOKEN_BYTES + 3) as u64)
        .read_to_string(&mut contents)
        .map_err(|_| format!("could not read {what}"))?;
    let token = contents
        .strip_suffix("\r\n")
        .or_else(|| contents.strip_suffix('\n'))
        .unwrap_or(&contents);
    if !valid_token(token) {
        return Err(format!(
            "{what} must contain one valid bearer token of at least 32 bytes"
        ));
    }
    Ok(token.as_bytes().to_vec())
}

#[cfg(not(unix))]
pub fn read_token_file(_path: &Path, what: &str) -> Result<Vec<u8>, String> {
    Err(format!("{what}s require Unix file permissions"))
}

/// Create a token file once, with owner-only access. An existing file is left alone and
/// validated when it is read. Returns whether a file was created.
pub fn create_token_file(path: &Path) -> Result<bool, String> {
    use std::io::Write;
    if path.symlink_metadata().is_ok() {
        return Ok(false);
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|_| "Cannot create token directory")?;
    }
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(path)
        .map_err(|_| "Cannot create private HTTP token file")?;
    file.write_all(generate().as_bytes())
        .and_then(|()| file.sync_all())
        .map_err(|_| "Cannot save HTTP token")?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_length_and_alphabet_are_enforced() {
        assert!(!valid_token(&"a".repeat(31)));
        assert!(valid_token(&"a".repeat(32)));
        assert!(!valid_token(&format!("{} ", "a".repeat(40))));
        assert!(!valid_token(&"a".repeat(MAX_TOKEN_BYTES + 1)));
        assert!(valid_token(&generate()));
    }

    #[test]
    fn constant_time_eq_compares_bytes() {
        assert!(constant_time_eq(b"abc", b"abc"));
        assert!(!constant_time_eq(b"abc", b"abd"));
        assert!(!constant_time_eq(b"abc", b"ab"));
    }

    #[cfg(unix)]
    #[test]
    fn created_files_are_private_and_read_back() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("t.token");
        assert!(create_token_file(&path).unwrap());
        assert!(!create_token_file(&path).unwrap());
        assert_eq!(
            std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert_eq!(read_token_file(&path, "token").unwrap().len(), 64);
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert!(
            read_token_file(&path, "token")
                .unwrap_err()
                .contains("chmod 600")
        );
        let link = dir.path().join("link");
        std::os::unix::fs::symlink(&path, &link).unwrap();
        assert!(
            read_token_file(&link, "token")
                .unwrap_err()
                .contains("symbolic")
        );
    }
}
