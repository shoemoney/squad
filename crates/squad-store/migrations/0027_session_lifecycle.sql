-- Presentation metadata is separate from immutable conversation events.
CREATE TABLE IF NOT EXISTS session_lifecycle (
    singleton INTEGER PRIMARY KEY CHECK(singleton = 1),
    name TEXT,
    deleted INTEGER NOT NULL DEFAULT 0 CHECK(deleted IN (0,1))
) STRICT;
INSERT OR IGNORE INTO session_lifecycle(singleton) VALUES (1);
