//! Read-only diagnostic projections; callers run these independently.
use crate::export::open_readonly;
use squad_protocol::human_money::{Rounding, compare_usd, micros, usd};
use std::{fmt::Write, path::Path};

pub fn accounting(data_dir: &Path, day: &str, limit: f64) -> Result<String, String> {
    if !data_dir.join("squad.db").exists() {
        return Ok(format!(
            "Daily accounting: {day}; actual {}; reserved {}; effective max {}; unknown-cost calls: 0 (no ledger yet)\n",
            micros(0_i64, Rounding::Nearest),
            micros(0_i64, Rounding::Up),
            usd(limit, Rounding::Up)
        ));
    }
    let db = open_readonly(data_dir).map_err(|_| "Could not read daily accounting.".to_owned())?;
    let spend = squad_store::accounting::daily(&db, day)
        .map_err(|_| "Could not read daily accounting.".to_owned())?;
    // Keep exact integer-ledger formatting when f64 cannot represent its micros.
    let [actual, maximum] = if spend.spent_micros.unsigned_abs() <= (1_u64 << 53) {
        compare_usd(
            (spend.spent_micros as f64 / 1e6, Rounding::Nearest),
            (limit, Rounding::Up),
        )
    } else {
        [
            micros(spend.spent_micros, Rounding::Nearest),
            usd(limit, Rounding::Up),
        ]
    };
    Ok(format!(
        "Daily accounting: {day}; actual {}; reserved {}; effective max {}; unknown-cost calls: {}{}\n",
        actual,
        micros(spend.reserved_micros, Rounding::Up),
        maximum,
        spend.unknown_calls,
        if spend.unknown_calls > 0 {
            "; unreconciled charges (~)"
        } else {
            ""
        }
    ))
}

pub fn identities(data_dir: &Path) -> Result<String, String> {
    if !data_dir.join("squad.db").exists() {
        return Ok("Model identity: no recorded attempts.\n".into());
    }
    let db = open_readonly(data_dir).map_err(|_| "Could not read model identities.".to_owned())?;
    let mut query = db.prepare("SELECT work_id,attempt,model,response_model FROM attempts WHERE response_model IS NOT NULL AND response_model != model ORDER BY work_id,attempt").map_err(|_| "Could not read model identities.".to_owned())?;
    let rows = query
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, u32>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
            ))
        })
        .map_err(|_| "Could not read model identities.".to_owned())?;
    let mut text = String::new();
    for row in rows {
        let (work, attempt, _requested, _response) =
            row.map_err(|_| "Could not read model identities.".to_owned())?;
        let reference = uuid::Uuid::parse_str(&work)
            .map(|id| id.to_string())
            .unwrap_or_else(|_| "[invalid saved identity]".into());
        let _ = writeln!(
            text,
            "Model identity: WARNING - work {reference}, attempt {attempt}: response differs from selected model; provider identity withheld."
        );
    }
    if text.is_empty() {
        text.push_str("Model identity: no recorded response-model mismatches.\n");
    }
    Ok(text)
}

pub fn census_passes(
    data_dir: &Path,
    seed: Option<u8>,
    seed_source: &str,
) -> Result<String, String> {
    use rusqlite::OptionalExtension;
    let stored = if data_dir.join("squad.db").exists() {
        let db = open_readonly(data_dir).map_err(|_| "Could not read CENSUS_PASSES.".to_owned())?;
        db.query_row(
            "SELECT value FROM vars WHERE name='CENSUS_PASSES'",
            [],
            |r| r.get::<_, u8>(0),
        )
        .optional()
        .map_err(|_| "Could not read CENSUS_PASSES.".to_owned())?
    } else {
        None
    };
    let effective = stored.or(seed).map_or_else(
        || "unavailable (configuration invalid)".into(),
        |v| v.to_string(),
    );
    let source = if stored.is_some() {
        "persisted room value"
    } else {
        seed_source
    };
    Ok(format!(
        "CENSUS_PASSES: effective {effective}; source {source}; SQUAD_CENSUS_PASSES seed {}; default 2; range 1..=5; persisted room value takes precedence.\n",
        seed.map_or_else(|| "unavailable".into(), |v| v.to_string())
    ))
}

/// Storage ceiling report: used and capacity bytes, with a warning near or at the ceiling.
pub fn storage(data_dir: &Path, capacity: u64) -> Result<String, String> {
    let used = if data_dir.join("squad.db").exists() {
        let db = open_readonly(data_dir).map_err(|_| "Could not read storage use.".to_owned())?;
        squad_store::storage::used_bytes(&db)
            .map_err(|_| "Could not read storage use.".to_owned())?
    } else {
        0
    };
    let mib = |bytes: u64| bytes as f64 / (1024.0 * 1024.0);
    let percent = used as f64 * 100.0 / capacity.max(1) as f64;
    let note = if used >= capacity {
        "; WARNING - at the ceiling: new generation is refused (STORAGE_LIMIT); history, export and cleanup stay available"
    } else if percent >= 90.0 {
        "; WARNING - near the ceiling"
    } else {
        ""
    };
    Ok(format!(
        "Storage: {:.1} MiB used of {:.1} MiB ({percent:.1}%){note}\n",
        mib(used),
        mib(capacity)
    ))
}

/// Explicit diagnostics may scan the store; ordinary session selection must not.
pub fn integrity(data_dir: &Path) -> Result<String, String> {
    if !data_dir.join("squad.db").exists() {
        return Ok("Store integrity: no store yet.\n".into());
    }
    let db = open_readonly(data_dir).map_err(|_| {
        "Could not open store for integrity check (check database and WAL sidecar access)."
            .to_owned()
    })?;
    let check: String = db
        .query_row("PRAGMA quick_check", [], |r| r.get(0))
        .map_err(|_| "Store integrity check failed.".to_owned())?;
    if check != "ok" {
        return Err("Store integrity check found damage.".into());
    }
    Ok("Store integrity: ok.\n".into())
}

/// Report the saved schema without opening a writer or applying migrations.
pub fn database_version(data_dir: &Path) -> Result<String, String> {
    if !data_dir.join("squad.db").exists() {
        return Ok("Database version: PASS - no database yet; created on first session.\n".into());
    }
    let db = open_readonly(data_dir).map_err(|_| "Could not read database version.".to_owned())?;
    let version: i64 = db
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .map_err(|_| "Could not read database version.".to_owned())?;
    Ok(format!(
        "Database version: PASS - schema {version}; SQLite {}\n",
        rusqlite::version()
    ))
}

#[cfg(test)]
mod money_group_tests {
    #[test]
    fn accounting_equal_actual_and_maximum_use_the_same_display() {
        let root = tempfile::tempdir().unwrap();
        let store = squad_store::Store::open(root.path().join("squad.db")).unwrap();
        store
            .call(|db| {
                db.execute(
                    "INSERT INTO spend_daily VALUES ('2026-12-04',14999,0,0)",
                    [],
                )?;
                Ok(())
            })
            .unwrap();
        let shown = super::accounting(root.path(), "2026-12-04", 0.014999).unwrap();
        assert!(shown.contains("actual $0.015;"), "{shown}");
        assert!(shown.contains("effective max $0.015;"), "{shown}");
        assert_eq!(
            store
                .call(|db| squad_store::accounting::daily(db, "2026-12-04"))
                .unwrap()
                .spent_micros,
            14999
        );
    }
}
