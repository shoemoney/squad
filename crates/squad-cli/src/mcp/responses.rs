//! Bounded wire results with read-only continuation of an immutable scrubbed snapshot.
use rmcp::model::CallToolResult;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::{Read, Seek, SeekFrom, Write},
    sync::Mutex,
    time::{Duration, Instant},
};

pub(super) const MAX_RESPONSE_BYTES: usize = 120 * 1024;
const CHUNK_BYTES: usize = 4096;
// One second of grace keeps the advertised 300-second minimum conservative.
const RETENTION: Duration = Duration::from_secs(301);
const MAX_SNAPSHOTS: usize = 64;
const MAX_SNAPSHOT_BYTES: u64 = 16 * 1024 * 1024;
const MAX_TOTAL_BYTES: u64 = 16 * 1024 * 1024;

struct Snapshot {
    file: File,
    bytes: u64,
    created: Instant,
}
#[derive(Default)]
pub(super) struct Responses {
    entries: Mutex<BTreeMap<String, Snapshot>>,
    expired: Mutex<BTreeSet<String>>,
}
fn error(code: &str, message: &str) -> CallToolResult {
    CallToolResult::structured_error(
        json!({"code":code,"message":message,"fix":"Read a retained result_id and byte offset returned by this server. Save all chunks before expiry or restart; reading never starts generation."}),
    )
}
fn next_call(id: &str, offset: u64) -> Value {
    json!({"name":"squad_result_read","arguments":{"result_id":id,"offset":offset}})
}
struct LimitedWriter<'a> {
    file: &'a mut File,
    bytes: u64,
}
impl Write for LimitedWriter<'_> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if self.bytes.saturating_add(bytes.len() as u64) > MAX_SNAPSHOT_BYTES {
            return Err(std::io::Error::other("snapshot byte budget exceeded"));
        }
        let written = self.file.write(bytes)?;
        self.bytes += written as u64;
        Ok(written)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.file.flush()
    }
}
impl Responses {
    fn sweep(&self, entries: &mut BTreeMap<String, Snapshot>) {
        entries.retain(|id, entry| {
            if entry.created.elapsed() < RETENTION {
                return true;
            }
            self.expired
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .insert(id.clone());
            false
        });
    }
    #[cfg(test)]
    pub fn bound(&self, result: CallToolResult) -> CallToolResult {
        self.bound_owned("", result)
    }
    pub fn bound_owned(&self, owner: &str, result: CallToolResult) -> CallToolResult {
        let mut file = match tempfile::tempfile() {
            Ok(file) => file,
            Err(_) => {
                return error(
                    "UNAVAILABLE",
                    "Cannot retain oversized answer; no oversized payload was sent.",
                );
            }
        };
        // Stream encoding into a bounded file instead of allocating another full
        // JSON mirror. No snapshot can consume more than the global byte budget.
        let mut writer = LimitedWriter {
            file: &mut file,
            bytes: 0,
        };
        if serde_json::to_writer(&mut writer, &result).is_err() {
            return error(
                "UNAVAILABLE",
                "Answer exceeds the 16 MiB retention budget. Use squad_contests_list history_seq=0 and follow next_call for raw durable history, or recover the saved direct report; do not repeat generation.",
            );
        }
        let total = writer.bytes;
        if total <= MAX_RESPONSE_BYTES as u64 {
            return result;
        }
        let id = uuid::Uuid::new_v4().to_string();
        let mut entries = self
            .entries
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        self.sweep(&mut entries);
        if entries.len()
            + self
                .expired
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .len()
            >= 8192
        {
            return error(
                "UNAVAILABLE",
                "Snapshot history capacity reached. Recover the saved server report or durable run; do not repeat generation to retrieve it. Save retained results before asking the operator to restart.",
            );
        }
        if entries.len() >= MAX_SNAPSHOTS
            || entries.values().map(|v| v.bytes).sum::<u64>() + total > MAX_TOTAL_BYTES
        {
            return error(
                "UNAVAILABLE",
                "Snapshot delivery capacity is full. Existing continuations keep their retention period; recover this answer from the saved server report or durable run without repeating generation.",
            );
        }
        entries.insert(
            format!("{owner}:{id}"),
            Snapshot {
                file,
                bytes: total,
                created: Instant::now(),
            },
        );
        let value = json!({"code":"RESPONSE_TRUNCATED","message":"Answer uses chunk delivery to reserve envelope space under the 128 KiB wire limit; fetch the complete original tool result with next_call.",
            "truncated":true,"result_id":id,"total_bytes":total,"expires_in_seconds":300,
            "next_call":next_call(&id, 0),"encoding":"utf-8-json",
            "recovery":"Save every chunk now. Issued snapshots remain available for at least five minutes unless the server restarts. New snapshots are refused when capacity is full. Reading chunks never starts paid work."});
        if result.is_error == Some(true) {
            CallToolResult::structured_error(value)
        } else {
            CallToolResult::structured(value)
        }
    }
    #[cfg(test)]
    pub fn read(&self, id: &str, offset: u64) -> CallToolResult {
        self.read_owned("", id, offset)
    }
    pub fn read_owned(&self, owner: &str, id: &str, offset: u64) -> CallToolResult {
        let mut entries = self
            .entries
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        self.sweep(&mut entries);
        let Some(entry) = entries.get_mut(&format!("{owner}:{id}")) else {
            let known = self
                .expired
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .contains(&format!("{owner}:{id}"));
            return CallToolResult::structured_error(json!({"code":"RESULT_EXPIRED",
                "reason":if known {"RESULT_EXPIRED"} else {"RESULT_NOT_FOUND"},
                "message":if known {"Result snapshot expired."} else {"Unknown result snapshot in this session."},
                "fix":"Use a result_id returned in this session. Recover an expired result from your saved answer, durable run or operator report. Reading never starts generation."}));
        };
        if offset > entry.bytes {
            return error("INVALID_COMMAND", "offset exceeds total_bytes.");
        }
        if entry.file.seek(SeekFrom::Start(offset)).is_err() {
            return error("UNAVAILABLE", "Cannot read retained answer.");
        }
        let mut bytes = vec![0; CHUNK_BYTES.min((entry.bytes - offset) as usize)];
        if entry.file.read_exact(&mut bytes).is_err() {
            return error("UNAVAILABLE", "Cannot read retained answer.");
        }
        let valid = match std::str::from_utf8(&bytes) {
            Ok(_) => bytes.len(),
            Err(e) if e.error_len().is_none() => e.valid_up_to(),
            Err(_) => {
                return error(
                    "INVALID_COMMAND",
                    "offset must be a UTF-8 boundary returned by next_offset.",
                );
            }
        };
        bytes.truncate(valid);
        let data = String::from_utf8(bytes).expect("validated UTF-8");
        let next = offset + valid as u64;
        CallToolResult::structured(
            json!({"result_id":id,"offset":offset,"data":data,"total_bytes":entry.bytes,
            "next_offset":next,"done":next == entry.bytes,"encoding":"utf-8-json",
            "next_call":if next < entry.bytes { next_call(id, next) } else { Value::Null }}),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn oversized_aggregate_answers_have_a_bounded_continuation() {
        let cache = Responses::default();
        let original = CallToolResult::structured(
            json!({"runs": (0..100).map(|i| json!({"runId":i,"replies":["🔑\n\t".repeat(1500)]})).collect::<Vec<_>>()}),
        );
        let expected = serde_json::to_vec(&original).unwrap();
        let bounded = cache.bound(original);
        assert!(serde_json::to_vec(&bounded).unwrap().len() <= MAX_RESPONSE_BYTES);
        let value = bounded.structured_content.unwrap();
        assert_eq!(value["truncated"], true);
        assert_eq!(value["next_call"]["name"], "squad_result_read");
        let id = value["result_id"].as_str().unwrap();
        let mut offset = 0;
        let mut recovered = Vec::new();
        loop {
            let response = cache.read(id, offset);
            assert!(serde_json::to_vec(&response).unwrap().len() <= MAX_RESPONSE_BYTES);
            let chunk = response.structured_content.unwrap();
            recovered.extend_from_slice(chunk["data"].as_str().unwrap().as_bytes());
            offset = chunk["next_offset"].as_u64().unwrap();
            if chunk["done"] == true {
                break;
            }
        }
        assert_eq!(recovered, expected);
        assert_eq!(cache.read(id, offset + 1).is_error, Some(true));
        assert_eq!(
            cache.read("../../private", 0).structured_content.unwrap()["code"],
            "RESULT_EXPIRED"
        );
        assert_eq!(Responses::default().read(id, 0).is_error, Some(true));
    }
    #[test]
    fn snapshot_capacity_preserves_existing_continuations() {
        let cache = Responses::default();
        let first = cache
            .bound(CallToolResult::structured(
                json!({"text":"x".repeat(2*1024*1024)}),
            ))
            .structured_content
            .unwrap();
        for _ in 0..5 {
            cache.bound(CallToolResult::structured(
                json!({"text":"x".repeat(2*1024*1024)}),
            ));
        }
        assert!(
            cache
                .read(first["result_id"].as_str().unwrap(), 0)
                .structured_content
                .unwrap()["data"]
                .is_string()
        );
    }
    #[test]
    fn total_snapshot_storage_is_bounded_by_bytes() {
        let cache = Responses::default();
        for _ in 0..5 {
            cache.bound(CallToolResult::structured(
                json!({"text":"x".repeat(2 * 1024 * 1024)}),
            ));
        }
        let total: u64 = cache
            .entries
            .lock()
            .unwrap()
            .values()
            .map(|v| v.bytes)
            .sum();
        assert!(total <= 16 * 1024 * 1024, "snapshot bytes: {total}");
    }
    #[test]
    fn expired_snapshot_and_unknown_snapshot_have_distinct_reasons() {
        let cache = Responses::default();
        let value = cache
            .bound(CallToolResult::structured(
                json!({"text":"x".repeat(MAX_RESPONSE_BYTES)}),
            ))
            .structured_content
            .unwrap();
        let id = value["result_id"].as_str().unwrap();
        cache
            .entries
            .lock()
            .unwrap()
            .get_mut(&format!(":{id}"))
            .unwrap()
            .created = Instant::now() - RETENTION;
        assert_eq!(
            cache.read(id, 0).structured_content.unwrap()["reason"],
            "RESULT_EXPIRED"
        );
        assert_eq!(
            cache.read("invented", 0).structured_content.unwrap()["reason"],
            "RESULT_NOT_FOUND"
        );
    }
    #[test]
    fn snapshots_expire_without_running_work() {
        let cache = Responses::default();
        let value = cache.bound(CallToolResult::structured(
            json!({"text":"x".repeat(MAX_RESPONSE_BYTES)}),
        ));
        let id = value.structured_content.unwrap()["result_id"]
            .as_str()
            .unwrap()
            .to_owned();
        cache
            .entries
            .lock()
            .unwrap()
            .get_mut(&format!(":{id}"))
            .unwrap()
            .created = Instant::now() - RETENTION;
        assert_eq!(
            cache.read(&id, 0).structured_content.unwrap()["code"],
            "RESULT_EXPIRED"
        );
    }
}
