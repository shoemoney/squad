use squad_protocol::ErrorCode;

#[derive(Debug)]
pub enum StoreError {
    Sql(rusqlite::Error),
    Json(serde_json::Error),
    DomainOwned(ErrorCode, String),
    Refusal(Box<squad_protocol::ErrorPayload>),
    Domain(ErrorCode, &'static str),
    Unavailable,
    AtPath(std::path::PathBuf, Box<StoreError>),
}
impl std::fmt::Display for StoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Refusal(error) => f.write_str(error.text.as_str()),
            Self::DomainOwned(_, message) => f.write_str(message),
            Self::Domain(_, message) => f.write_str(message),
            Self::Sql(error) => write!(f, "Storage operation failed: {}", sql_remedy(error)),
            Self::AtPath(path, error) => write!(f, "{} [store: {}]", error, path.display()),
            Self::Json(_) => f.write_str("Invalid stored contract"),
            Self::Unavailable => f.write_str("Store unavailable"),
        }
    }
}
impl std::error::Error for StoreError {}
impl From<rusqlite::Error> for StoreError {
    fn from(e: rusqlite::Error) -> Self {
        Self::Sql(e)
    }
}
impl From<serde_json::Error> for StoreError {
    fn from(e: serde_json::Error) -> Self {
        Self::Json(e)
    }
}
pub type Result<T> = std::result::Result<T, StoreError>;
pub(crate) fn invalid(message: &'static str) -> StoreError {
    StoreError::Domain(ErrorCode::INVALID_COMMAND, message)
}
pub(crate) fn encode<T: serde::Serialize>(value: &T) -> Result<String> {
    Ok(serde_json::to_string(value)?)
}
pub(crate) fn decode<T: serde::de::DeserializeOwned>(value: String) -> Result<T> {
    Ok(serde_json::from_str(&value)?)
}

impl StoreError {
    /// Business refusal codes are independent of message ownership.
    pub fn domain_code(&self) -> Option<ErrorCode> {
        match self {
            Self::Domain(code, _) | Self::DomainOwned(code, _) => Some(*code),
            Self::Refusal(error) => Some(error.code),
            Self::AtPath(_, error) => error.domain_code(),
            _ => None,
        }
    }
    pub fn at_path(self, path: &std::path::Path) -> Self {
        match self {
            Self::Sql(_) => Self::AtPath(path.to_owned(), Box::new(self)),
            _ => self,
        }
    }
}
// Never expose SQL, bound values or provider text in a storage diagnostic.
fn sql_remedy(error: &rusqlite::Error) -> &'static str {
    use rusqlite::ErrorCode as E;
    if matches!(error, rusqlite::Error::InvalidParameterName(name) if name == "squad-newer-schema")
    {
        return "this database was created by a newer version of Squad. Upgrade Squad before opening this session. Keep the database; do not delete it or start over.";
    }
    if matches!(error, rusqlite::Error::InvalidParameterName(name) if name == "squad-development-schema")
    {
        return "this database came from a development build with an incompatible schema. Keep this directory as a backup; start fresh with squad --data-dir <new-directory>. Your released data in other session directories is unchanged.";
    }
    if matches!(error, rusqlite::Error::InvalidParameterName(name) if name == "squad-migration-recovery")
    {
        return "the schema upgrade was not started because its recovery copy could not be saved. The original session is unchanged.\nFree space and retry (recommended): free disk space and make the session folder writable, then retry.\nCancel: exit and keep the original store unchanged; a read-only launch is unavailable.";
    }
    match error.sqlite_error_code() {
        Some(E::DiskFull) => {
            "disk is full.\nFree space and retry (recommended): free space on the data drive, then retry.\nCancel: exit and keep the session; a read-only launch is unavailable."
        }
        Some(E::ReadOnly) => {
            "storage is read-only.\nFree space and retry (recommended): check free space and make the data directory writable, then retry.\nCancel: exit and keep the session; a read-only launch is unavailable."
        }
        Some(E::PermissionDenied | E::AuthorizationForStatementDenied) => {
            "permission denied. Restore your write permission on the data directory, then retry."
        }
        Some(E::CannotOpen) => {
            "cannot open the data file. Check that its directory exists and you can write to it, then retry."
        }
        Some(E::SystemIoFailure) => {
            "the data drive could not read or write. Check free space, write permissions and drive availability, then retry."
        }
        Some(E::DatabaseBusy | E::DatabaseLocked) => {
            "the database is busy. Wait for the other storage operation to finish, then retry."
        }
        Some(E::DatabaseCorrupt | E::NotADatabase) => {
            "the database is damaged. Restore this session from backup, or start a new session."
        }
        Some(E::ConstraintViolation) => {
            "the database rejected inconsistent data. Keep your draft, reopen the session and retry; report this error if it repeats."
        }
        _ => {
            "the database could not complete the operation. Keep your draft, check the data directory and reopen the session to retry."
        }
    }
}

/// Replay validates the same invariants as admission before any consumer indexes state.
pub fn decode_state<T: serde::de::DeserializeOwned>(
    raw: &str,
    validate: impl FnOnce(&T) -> squad_protocol::validation::ValidationResult,
) -> Result<T> {
    let state = serde_json::from_str(raw)?;
    validate(&state).map_err(|_| {
        StoreError::Domain(
            ErrorCode::INVALID_REFERENCE,
            "Saved state is inconsistent; keep this session as a backup and start a new run",
        )
    })?;
    Ok(state)
}

/// Preserve unsigned protocol counters when binding SQLite's signed INTEGER.
pub(crate) fn sqlite_integer(value: u64) -> Result<i64> {
    i64::try_from(value).map_err(|_| {
        StoreError::Domain(
            ErrorCode::INVALID_REFERENCE,
            "Counter exceeds the SQLite integer range",
        )
    })
}

#[cfg(test)]
mod integer_tests {
    #[test]
    fn sqlite_counters_preserve_boundaries_without_wrapping() {
        for value in [0, 1, i64::MAX as u64] {
            assert_eq!(super::sqlite_integer(value).unwrap() as u64, value);
        }
        for value in [i64::MAX as u64 + 1, u64::MAX] {
            assert!(
                super::sqlite_integer(value)
                    .unwrap_err()
                    .to_string()
                    .contains("SQLite integer range")
            );
        }
    }
}
