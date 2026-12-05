-- A settled estimate and an actual receipt are different evidence, but both
-- consume the same integer budget authority. Schema 28 fences older writers.
-- The version-28 runner conditionally adds the column before this SQL.
UPDATE attempts
SET settled_cost_micros = COALESCE(
    reported_cost_micros,
    -- Legacy estimates passed through a REAL USD value, so their original
    -- integer is not recoverable at arbitrary magnitudes. Accept only scaled
    -- values in [0, 2^50-1], where the old integer->USD->micro round trip has
    -- less than half a micro of error. The bound also rejects infinities and
    -- multiplication overflow before CAST can saturate to i64::MAX.
    -- Unsafe estimates stay NULL; preserve their original ledger and REAL.
    -- Real reported integer receipts above this bound remain authoritative.
    CASE WHEN unresolved = 0 AND estimated_cost_usd IS NOT NULL
              AND estimated_cost_usd * 1000000 BETWEEN 0 AND 1125899906842623
         THEN CAST(ROUND(estimated_cost_usd * 1000000) AS INTEGER) END
)
WHERE settled_cost_micros IS NULL
  AND (reported_cost_micros IS NOT NULL
       OR (unresolved = 0 AND estimated_cost_usd IS NOT NULL
           AND estimated_cost_usd * 1000000 BETWEEN 0 AND 1125899906842623));

-- A failed/replaced entrant releases the seat; malformed legacy metadata is live.
DROP INDEX IF EXISTS tournament_work_slot;
CREATE UNIQUE INDEX IF NOT EXISTS tournament_work_slot ON work(contest_id,round,replay,target)
WHERE kind='reply' AND round IS NOT NULL AND debate_id IS NULL
  AND (CASE WHEN json_valid(scheduling_meta)
            THEN json_type(scheduling_meta,'$.replacedBy') ELSE NULL END) IS NULL;

-- Durable admission owns its job hold in spend_daily. Starting a scope transfers
-- part of that hold to an attempt; it does not reserve the same money twice.
CREATE TABLE IF NOT EXISTS admission_runs (
    run_id TEXT PRIMARY KEY,
    ceiling_micros INTEGER CHECK (ceiling_micros >= 0),
    debited_micros INTEGER NOT NULL DEFAULT 0 CHECK (debited_micros >= 0)
) STRICT;

CREATE TABLE IF NOT EXISTS admission_jobs (
    run_id TEXT NOT NULL REFERENCES admission_runs(run_id),
    job_id TEXT NOT NULL,
    fingerprint TEXT NOT NULL,
    contracts_json TEXT NOT NULL CHECK (json_valid(contracts_json)),
    original_fingerprint TEXT NOT NULL DEFAULT '',
    original_amount_micros INTEGER NOT NULL DEFAULT 0 CHECK (original_amount_micros >= 0),
    original_choice TEXT NOT NULL DEFAULT 'unknown',
    amount_micros INTEGER NOT NULL CHECK (amount_micros >= 0),
    remaining_micros INTEGER NOT NULL CHECK (remaining_micros >= 0 AND remaining_micros <= amount_micros),
    held_micros INTEGER NOT NULL CHECK (held_micros >= 0 AND held_micros <= remaining_micros),
    choice TEXT NOT NULL,
    approved INTEGER NOT NULL CHECK (approved IN (0, 1)),
    day TEXT NOT NULL,
    PRIMARY KEY (run_id, job_id)
) STRICT;

CREATE TABLE IF NOT EXISTS admission_approvals (
    approval_id TEXT PRIMARY KEY,
    run_id TEXT NOT NULL,
    job_id TEXT NOT NULL,
    fingerprint TEXT NOT NULL,
    quote_micros INTEGER NOT NULL CHECK (quote_micros >= 0),
    price_class TEXT NOT NULL CHECK (price_class IN ('free','paid')),
    accepted INTEGER NOT NULL DEFAULT 0 CHECK (accepted IN (0, 1)),
    consumed INTEGER NOT NULL DEFAULT 0 CHECK (consumed IN (0, 1))
) STRICT;

CREATE TABLE IF NOT EXISTS admission_starts (
    start_id TEXT PRIMARY KEY,
    run_id TEXT NOT NULL,
    job_id TEXT NOT NULL,
    scope TEXT NOT NULL,
    fingerprint TEXT NOT NULL,
    amount_micros INTEGER NOT NULL CHECK (amount_micros >= 0),
    day TEXT NOT NULL,
    state TEXT NOT NULL DEFAULT 'prepared' CHECK (state IN ('prepared','sending','unknown','settled','abandoned')),
    consumed INTEGER GENERATED ALWAYS AS (state IN ('sending','unknown','settled')) STORED,
    prepared_at TEXT NOT NULL,
    approved INTEGER NOT NULL DEFAULT 0 CHECK (approved IN (0,1)),
    sent_at TEXT,
    provider_request_id TEXT,
    work_id TEXT,
    attempt INTEGER,
    generation_work_id TEXT,
    generation_attempt INTEGER,
    generation_no_charge INTEGER NOT NULL DEFAULT 0 CHECK (generation_no_charge IN (0,1)),
    settled_cost_micros INTEGER CHECK (settled_cost_micros >= 0),
    estimated INTEGER NOT NULL DEFAULT 0 CHECK (estimated IN (0,1)),
    receipt_fingerprint TEXT,
    attempt_no INTEGER NOT NULL DEFAULT 1 CHECK (attempt_no >= 1),
    outcome_status INTEGER CHECK (outcome_status BETWEEN 400 AND 599),
    outcome_reason TEXT,
    outcome_at TEXT,
    CHECK ((work_id IS NULL AND attempt IS NULL) OR (work_id IS NOT NULL AND attempt >= 1)),
    CHECK ((generation_work_id IS NULL AND generation_attempt IS NULL) OR
           (generation_work_id IS NOT NULL AND generation_attempt >= 1 AND work_id IS NULL AND attempt IS NULL))
) STRICT;
CREATE UNIQUE INDEX IF NOT EXISTS admission_live_scope ON admission_starts(run_id,job_id,scope)
WHERE state <> 'abandoned';

CREATE UNIQUE INDEX IF NOT EXISTS admission_work_attempt ON admission_starts(work_id,attempt)
WHERE work_id IS NOT NULL AND state <> 'abandoned';

CREATE UNIQUE INDEX IF NOT EXISTS admission_generation_send ON admission_starts(generation_work_id,generation_attempt,attempt_no)
WHERE generation_work_id IS NOT NULL AND state <> 'abandoned';

-- Upgrade facts only. The migration runner records the verified copy and
-- versions in this same transaction; rendering never acknowledges the notice.
CREATE TABLE IF NOT EXISTS upgrade_notice_pending (
  singleton INTEGER PRIMARY KEY CHECK(singleton=1),
  from_version INTEGER NOT NULL,
  to_version INTEGER NOT NULL,
  recovery_path BLOB,
  copy_error TEXT,
  created_at TEXT NOT NULL,
  CHECK ((recovery_path IS NOT NULL) != (copy_error IS NOT NULL))
) STRICT;

-- Minimal billing facts survive conversation deletion; no runtime schema DDL.
CREATE TABLE IF NOT EXISTS retired_billing_evidence (
    work_id TEXT NOT NULL, attempt INTEGER NOT NULL,
    selected_price_class TEXT, selected_price_model TEXT,
    PRIMARY KEY(work_id,attempt)
) STRICT;
