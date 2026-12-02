//! A small private cache shared by session stores. No room schema or writer thread is needed.
use crate::{Result, StoreError};
use rusqlite::{Connection, OptionalExtension, params};
use std::{path::Path, sync::Mutex};

pub struct PingCache(Mutex<Connection>);
impl PingCache {
    pub fn open(path: &Path) -> Result<Self> {
        let db = crate::open(path)?;
        db.execute_batch("CREATE TABLE IF NOT EXISTS model_ping (provider TEXT NOT NULL, model TEXT NOT NULL, checked_at INTEGER NOT NULL, response TEXT NOT NULL, PRIMARY KEY(provider,model)) STRICT")?;
        Ok(Self(Mutex::new(db)))
    }
    pub fn cached(&self, provider: &str, model: &str) -> Result<Option<(i64, String)>> {
        let db = self.0.lock().map_err(|_| StoreError::Unavailable)?;
        Ok(db
            .query_row(
                "SELECT checked_at,response FROM model_ping WHERE provider=? AND model=?",
                params![provider, model],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?)
    }
    pub fn save(&self, provider: &str, model: &str, checked_at: i64, response: &str) -> Result<()> {
        let db = self.0.lock().map_err(|_| StoreError::Unavailable)?;
        db.execute("INSERT INTO model_ping VALUES (?,?,?,?) ON CONFLICT(provider,model) DO UPDATE SET checked_at=excluded.checked_at,response=excluded.response",params![provider,model,checked_at,response])?;
        Ok(())
    }
    pub fn entries(&self, provider: &str) -> Result<Vec<(String, i64, String)>> {
        let db = self.0.lock().map_err(|_| StoreError::Unavailable)?;
        let mut query =
            db.prepare("SELECT model,checked_at,response FROM model_ping WHERE provider=?")?;
        Ok(query
            .query_map([provider], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
            .collect::<std::result::Result<Vec<_>, _>>()?)
    }
    pub fn remove(&self, provider: &str, model: &str) -> Result<()> {
        self.0
            .lock()
            .map_err(|_| StoreError::Unavailable)?
            .execute(
                "DELETE FROM model_ping WHERE provider=? AND model=?",
                params![provider, model],
            )?;
        Ok(())
    }
}
