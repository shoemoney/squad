//! Shared CLI/plain/tool-server disclosure contract. No production store adapter
//! is assumed by the trait. Printing is not evidence of a user action.
use std::{
    io::{self, Write},
    path::PathBuf,
};

#[derive(Clone, Debug)]
pub enum Recovery {
    /// An upgrade completed with this store-provided recovery image.
    Created(PathBuf),
    /// Recovery creation failed; the record supplies no usable copy.
    Failed(String),
    /// Upgrade completed, but the recorded image is no longer usable.
    Unavailable(String),
}
#[derive(Clone, Debug)]
pub struct Pending<Id> {
    pub id: Id,
    pub from_version: i64,
    pub to_version: i64,
    pub recovery: Recovery,
    /// Canonical documentation location supplied by the host, never guessed.
    pub rollback_steps_at: String,
}
/// The store adapter must return pending records without consuming them.
/// Acknowledge rechecks the displayed ID and is idempotent. The store
/// currently offers no atomic conditional acknowledgment: hosts must hold their
/// room lease and report that limitation. Errors preserve pending.
pub trait NoticeSource {
    type Id: Clone + Eq;
    fn pending(&self) -> io::Result<Option<Pending<Self::Id>>>;
    fn acknowledge(&self, id: &Self::Id) -> io::Result<()>;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExplicitAction {
    Continue,
    Copy,
}
/// Receipt for a successfully written AND flushed disclosure. Dropping it does
/// not acknowledge. CLI invocation, store reads, and output alone are not actions.
pub struct Printed<Id> {
    id: Id,
}
impl<Id: Clone + Eq> Printed<Id> {
    pub fn id(&self) -> &Id {
        &self.id
    }
    /// Call only for the person's actual notice-control activation. Clipboard
    /// eligibility/delivery and its failure feedback remain the host's concern.
    pub fn acknowledge<S: NoticeSource<Id = Id>>(
        &self,
        source: &S,
        _action: ExplicitAction,
    ) -> io::Result<()> {
        if source
            .pending()?
            .is_some_and(|pending| pending.id != self.id)
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "A newer upgrade notice is pending; the old receipt cannot acknowledge it.",
            ));
        }
        source.acknowledge(&self.id)
    }
}
/// One instance per entry. Repeated calls suppress duplicate successful output
/// for the same ID. A new entry replays an unread record until explicit ack.
pub struct Entry<Id> {
    emitted: Vec<Id>,
}
impl<Id> Default for Entry<Id> {
    fn default() -> Self {
        Self {
            emitted: Vec::new(),
        }
    }
}
impl<Id: Clone + Eq> Entry<Id> {
    pub fn emit<S: NoticeSource<Id = Id>, W: Write>(
        &mut self,
        source: &S,
        writer: &mut W,
    ) -> io::Result<Option<Printed<Id>>> {
        let Some(pending) = source.pending()? else {
            return Ok(None);
        };
        if self.emitted.contains(&pending.id) {
            return Ok(None);
        }
        let line = line(&pending)?;
        writer.write_all(line.as_bytes())?;
        writer.flush()?;
        self.emitted.push(pending.id.clone());
        Ok(Some(Printed { id: pending.id }))
    }
}
fn escaped(text: &str) -> String {
    text.chars().flat_map(char::escape_debug).collect()
}
fn line<Id>(pending: &Pending<Id>) -> io::Result<String> {
    if pending.from_version < 0
        || pending.to_version <= pending.from_version
        || pending.rollback_steps_at.trim().is_empty()
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Upgrade versions and rollback-instruction location must be supplied by the store/host.",
        ));
    }
    let facts = match &pending.recovery {
        Recovery::Created(path) => {
            let copy = match std::fs::symlink_metadata(path) {
                Ok(meta) if meta.is_file() => format!("Recovery copy: {:?}.", path.as_os_str()),
                Ok(_) => {
                    "Recovery copy is unavailable: the recorded location is not a regular file."
                        .into()
                }
                Err(error) if error.kind() == io::ErrorKind::NotFound => {
                    "Recovery copy no longer exists.".into()
                }
                Err(error) => format!(
                    "Recovery copy cannot be checked: {}.",
                    escaped(&error.to_string())
                ),
            };
            format!(
                "Session upgraded from saved-data version {} to {}. {copy}",
                pending.from_version, pending.to_version
            )
        }
        Recovery::Unavailable(reason) => format!(
            "Session upgraded from saved-data version {} to {}. {}",
            pending.from_version,
            pending.to_version,
            escaped(reason)
        ),
        Recovery::Failed(reason) => format!(
            "Saved-data upgrade from version {} to {}. Recovery copy failed: {}.",
            pending.from_version,
            pending.to_version,
            escaped(reason)
        ),
    };
    Ok(format!(
        "{facts} Rollback steps: {}\n",
        escaped(&pending.rollback_steps_at)
    ))
}

/// Production adapter using only the store owner's published calls. The host
/// supplies the canonical rollback location used by its release documentation.
pub struct StoreSource<'a> {
    pub store: &'a squad_store::Store,
    pub rollback_steps_at: &'a str,
}
impl NoticeSource for StoreSource<'_> {
    type Id = (i64, i64, String);
    fn pending(&self) -> io::Result<Option<Pending<Self::Id>>> {
        self.store
            .pending_upgrade_notice()
            .map_err(io::Error::other)
            .map(|notice| {
                notice.map(|n| Pending {
                    id: (n.from_version, n.to_version, n.created_at),
                    from_version: n.from_version,
                    to_version: n.to_version,
                    recovery: n.recovery_copy.map(Recovery::Created).unwrap_or_else(|| {
                        Recovery::Unavailable(
                            n.recovery_problem
                                .unwrap_or_else(|| "Recovery copy is unavailable.".into()),
                        )
                    }),
                    rollback_steps_at: self.rollback_steps_at.into(),
                })
            })
    }
    fn acknowledge(&self, id: &Self::Id) -> io::Result<()> {
        if self.pending()?.is_some_and(|n| &n.id != id) {
            return Err(io::Error::other(
                "Notice changed; display it again before acknowledgment.",
            ));
        }
        self.store
            .acknowledge_upgrade_notice()
            .map_err(io::Error::other)
    }
}
