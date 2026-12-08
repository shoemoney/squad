-- Ordinary MCP questions retain confirmation state without creating a tournament.
CREATE TABLE room_questions (
    run_id TEXT PRIMARY KEY,
    request_json TEXT NOT NULL CHECK(json_valid(request_json)),
    participants_json TEXT NOT NULL CHECK(json_valid(participants_json)),
    estimated_usd REAL NOT NULL CHECK(estimated_usd >= 0),
    worst_case_usd REAL NOT NULL CHECK(worst_case_usd >= 0),
    status TEXT NOT NULL CHECK(status IN ('pending_confirmation','running','cancelled','expired')),
    expires_at TEXT NOT NULL
) STRICT;
PRAGMA user_version=21;
