PRAGMA legacy_alter_table=ON;
CREATE TABLE contests_nancy (
    contest_id TEXT PRIMARY KEY,
    kind TEXT NOT NULL CHECK (kind IN (
        'debate', 'tournament', 'grill',
        'census', 'crosscheck', 'survey', 'probe', 'tune', 'bass_ackwards_prd', 'forge', 'forecast', 'decide', 'negotiate', 'blow_it_up', 'negative_nancy', 'readback', 'debug', 'trace', 'rank'
    )),
    epoch INTEGER NOT NULL CHECK (epoch >= 1),
    state_version INTEGER NOT NULL CHECK (state_version >= 0),
    state_json TEXT NOT NULL CHECK (
        json_valid(state_json) AND json_type(state_json) = 'object'
    ),
    active INTEGER NOT NULL CHECK (active IN (0, 1)),
    plan_id TEXT UNIQUE,
    plan_json TEXT CHECK (
        plan_json IS NULL OR json_valid(plan_json)
    ),
    pending_request_json TEXT CHECK (
        pending_request_json IS NULL OR json_valid(pending_request_json)
    ),
    expires_at TEXT,
    updated_seq INTEGER REFERENCES events(seq)
) STRICT;
INSERT INTO contests_nancy SELECT * FROM contests;
DROP TABLE contests;
ALTER TABLE contests_nancy RENAME TO contests;
CREATE UNIQUE INDEX contests_one_active_idx
    ON contests(active) WHERE active = 1;
CREATE TABLE events_nancy (
    seq INTEGER PRIMARY KEY CHECK (seq >= 1),
    id TEXT NOT NULL UNIQUE,
    room_id TEXT NOT NULL CHECK (room_id = 'main'),
    epoch INTEGER NOT NULL CHECK (epoch >= 1),
    version INTEGER NOT NULL CHECK (version = 1),
    kind TEXT NOT NULL CHECK (kind IN ('user.message', 'message.final', 'system.notice', 'error', 'var.change', 'work.state', 'usage.record', 'budget.state', 'debate.preflight', 'debate.preflight.result', 'debate.opening', 'debate.setup', 'debate.state', 'debate.turn', 'verdict', 'case.opened', 'case.followup', 'case.ruling', 'message.superseded', 'scores.changed', 'room.cleared', 'debate.round_score', 'contest.setup', 'contest.state', 'contest.preflight', 'contest.preflight.result', 'contest.step', 'contest.artifact', 'bass_ackwards_prd.setup', 'bass_ackwards_prd.state', 'bass_ackwards_prd.preflight', 'tune.setup', 'tune.state', 'tune.preflight', 'contest.human_requested', 'contest.human_answered','forge.setup', 'forge.state', 'forge.preflight', 'forecast.setup', 'forecast.state', 'forecast.preflight', 'decide.setup', 'decide.state', 'decide.preflight', 'negotiate.setup', 'negotiate.state', 'negotiate.preflight', 'blow_it_up.setup', 'negative_nancy.setup', 'blow_it_up.state', 'negative_nancy.state', 'blow_it_up.preflight', 'negative_nancy.preflight', 'readback.setup', 'readback.state', 'readback.preflight', 'debug.setup', 'debug.state', 'debug.preflight', 'trace.setup', 'trace.state', 'trace.preflight', 'rank.setup', 'rank.state', 'rank.preflight', 'contest.report', 'contest.collecting', 'contest.pick_requested', 'contest.picked', 'probe.setup', 'probe.state', 'probe.preflight', 'probe.explanation', 'probe.check', 'probe.prediction', 'probe.report', 'grill.setup', 'grill.state', 'grill.question', 'grill.answer', 'grill.pass', 'grill.plan', 'grill.complete', 'survey.setup', 'survey.state', 'survey.claims', 'survey.vote', 'survey.selection', 'survey.revote', 'survey.report', 'crosscheck.setup', 'crosscheck.state', 'crosscheck.preflight', 'crosscheck.goal', 'crosscheck.inventory', 'crosscheck.grid', 'crosscheck.review', 'crosscheck.audit', 'crosscheck.acceptance', 'crosscheck.report', 'crosscheck.ruling', 'tournament.setup', 'tournament.state', 'tournament.preflight', 'tournament.entry', 'tournament.ranking', 'tournament.result', 'tournament.champion', 'census.setup', 'census.state', 'census.plan', 'census.hunt', 'census.ledger', 'census.rating', 'census.report', 'census.case_material')),
    correlation_id TEXT NOT NULL,
    causation_id TEXT,
    sender TEXT NOT NULL,
    recipients TEXT NOT NULL CHECK (
        json_valid(recipients)
        AND json_type(recipients) = 'array'
        AND json_array_length(recipients) >= 1
    ),
    payload TEXT NOT NULL CHECK (
        json_valid(payload) AND json_type(payload) = 'object'
    ),
    created_at TEXT NOT NULL,
    accepted_at TEXT NOT NULL,
    commit_start_seq INTEGER NOT NULL CHECK (commit_start_seq >= 1),
    commit_index INTEGER NOT NULL CHECK (commit_index >= 0),
    commit_size INTEGER NOT NULL CHECK (commit_size >= 1),
    CHECK (commit_index < commit_size),
    CHECK (seq = commit_start_seq + commit_index),
    UNIQUE (commit_start_seq, commit_index)
) STRICT;
INSERT INTO events_nancy SELECT * FROM events;
DROP TABLE events;
ALTER TABLE events_nancy RENAME TO events;
CREATE INDEX events_kind_seq_idx
    ON events(kind, seq);
CREATE INDEX events_correlation_seq_idx
    ON events(correlation_id, seq);
CREATE UNIQUE INDEX tournament_entry_slot
    ON events(json_extract(payload,'$.contestId'),json_extract(payload,'$.round'),json_extract(payload,'$.replay'),json_extract(payload,'$.entrant')) WHERE kind='tournament.entry';
CREATE INDEX question_reply_trigger ON events(json_extract(payload,'$.triggerEventId'),seq) WHERE kind='message.final';
CREATE TABLE work_nancy (
    work_id TEXT PRIMARY KEY,
    kind TEXT NOT NULL CHECK (kind IN ('reply', 'debate.turn', 'judge', 'judge.round', 'probe.explain', 'bass_ackwards_prd.done', 'bass_ackwards_prd.tree', 'bass_ackwards_prd.review', 'bass_ackwards_prd.must_have', 'tune.cases', 'tune.execute', 'tune.mutate', 'forge.draft', 'forge.rank', 'forge.fuse', 'forecast.estimate', 'forecast.revise', 'decide.options', 'decide.criteria', 'decide.score', 'negotiate.map', 'negotiate.package', 'negotiate.move', 'negotiate.counter', 'blow_it_up.attack', 'negative_nancy.attack', 'blow_it_up.challenge', 'negative_nancy.revision', 'readback.interpret', 'debug.hypothesize', 'debug.test', 'trace.extract', 'trace.verify', 'rank.compare', 'probe.check', 'probe.predict', 'probe.report', 'bass_ackwards_prd.freeze', 'bass_ackwards_prd.merge', 'bass_ackwards_prd.revise', 'bass_ackwards_prd.finalize', 'bass_ackwards_prd.apply', 'tune.freeze', 'tune.execute', 'tune.score', 'forge.judge', 'forecast.frame', 'forecast.cruxes', 'decide.shortlist', 'decide.freeze', 'decide.explain', 'negotiate.brief', 'negotiate.playbook', 'blow_it_up.rule', 'readback.diff', 'readback.rewrite', 'debug.merge', 'debug.select', 'debug.report', 'trace.merge', 'trace.assemble', 'rank.explain', 'grill.question', 'grill.answer', 'grill.rebuild', 'survey.extract', 'survey.vote', 'survey.revote', 'survey.report', 'crosscheck.inventory', 'crosscheck.cell', 'crosscheck.audit', 'crosscheck.goal', 'crosscheck.normalize', 'crosscheck.rule', 'judge.tournament', 'census.hunt', 'census.rate', 'census.merge', 'census.final')),
    target TEXT NOT NULL,
    context_id TEXT NOT NULL,
    trigger_event_seq INTEGER NOT NULL REFERENCES events(seq),
    trigger_event_id TEXT NOT NULL REFERENCES events(id),
    message_id TEXT NOT NULL UNIQUE,
    in_reply_to_message_id TEXT,
    history_through INTEGER CHECK (history_through >= 1),
    attempt INTEGER NOT NULL DEFAULT 0 CHECK (attempt >= 0),
    status TEXT NOT NULL CHECK (status IN (
        'queued', 'running', 'completed', 'failed', 'cancelled'
    )),
    epoch INTEGER NOT NULL CHECK (epoch >= 1),
    lease_owner TEXT,
    lease_fence INTEGER NOT NULL DEFAULT 0 CHECK (lease_fence >= 0),
    lease_until TEXT,
    execution_deadline TEXT,
    provider_may_have_started INTEGER NOT NULL DEFAULT 0
        CHECK (provider_may_have_started IN (0, 1)),
    runnable INTEGER NOT NULL DEFAULT 0 CHECK (runnable IN (0, 1)),
    held_by_contest_id TEXT REFERENCES contests(contest_id),
    scheduling_meta TEXT NOT NULL DEFAULT '{}'
        CHECK (json_valid(scheduling_meta)),
    contest_id TEXT REFERENCES contests(contest_id),
    debate_id TEXT REFERENCES contests(contest_id),
    round INTEGER CHECK (round >= 0),
    replay INTEGER CHECK (replay IN (0,1)),
    case_id TEXT REFERENCES cases(case_id),
    prompt_ref TEXT CHECK (
        prompt_ref IS NULL OR json_valid(prompt_ref)
    ),
    max_output_tokens INTEGER CHECK (max_output_tokens >= 1),
    error_json TEXT CHECK (
        error_json IS NULL OR json_valid(error_json)
    ),
    completed_event_seq INTEGER REFERENCES events(seq),
    step_id TEXT REFERENCES contest_steps(step_id),
    CHECK (kind NOT IN ('forge.draft', 'forge.rank', 'forge.fuse', 'forge.judge', 'forecast.frame', 'forecast.estimate', 'forecast.revise', 'forecast.cruxes', 'decide.options', 'decide.shortlist', 'decide.criteria', 'decide.freeze', 'decide.score', 'decide.explain', 'negotiate.map', 'negotiate.brief', 'negotiate.package', 'negotiate.move', 'negotiate.counter', 'negotiate.playbook', 'blow_it_up.attack', 'negative_nancy.attack', 'blow_it_up.challenge', 'negative_nancy.revision', 'blow_it_up.rule', 'readback.interpret', 'readback.diff', 'readback.rewrite', 'debug.hypothesize', 'debug.merge', 'debug.test', 'debug.select', 'debug.report', 'trace.extract', 'trace.merge', 'trace.verify', 'trace.assemble', 'rank.compare', 'rank.explain') OR (contest_id IS NOT NULL AND step_id IS NOT NULL AND debate_id IS NULL AND in_reply_to_message_id IS NULL)),
    CHECK (kind NOT IN ('tune.cases', 'tune.freeze', 'tune.execute', 'tune.score', 'tune.mutate') OR (contest_id IS NOT NULL AND step_id IS NOT NULL AND debate_id IS NULL AND in_reply_to_message_id IS NULL)),
    CHECK (kind<>'tune.execute' OR (prompt_ref IS NULL AND max_output_tokens IS NOT NULL AND max_output_tokens=1024 AND attempt<=2 AND (target='judge' OR context_id='contest:'||contest_id||':'||step_id||':'||target))),
    CHECK (kind NOT IN ('bass_ackwards_prd.done', 'bass_ackwards_prd.freeze', 'bass_ackwards_prd.tree', 'bass_ackwards_prd.merge', 'bass_ackwards_prd.review', 'bass_ackwards_prd.revise', 'bass_ackwards_prd.must_have', 'bass_ackwards_prd.finalize', 'bass_ackwards_prd.apply') OR (contest_id IS NOT NULL AND step_id IS NOT NULL AND debate_id IS NULL AND in_reply_to_message_id IS NULL)),
    CHECK (kind NOT IN ('grill.question','grill.answer','grill.rebuild') OR (contest_id IS NOT NULL AND step_id IS NOT NULL AND debate_id IS NULL AND round BETWEEN 1 AND 10 AND attempt <= 2)),
    CHECK (kind NOT IN ('survey.vote','survey.revote') OR context_id = 'contest:' || contest_id || ':' || step_id || ':' || target),
    CHECK (kind NOT LIKE 'survey.%' OR (contest_id IS NOT NULL AND step_id IS NOT NULL AND debate_id IS NULL AND round IS NULL)),
    CHECK (kind NOT LIKE 'probe.%' OR (contest_id IS NOT NULL AND step_id IS NOT NULL AND debate_id IS NULL AND round IS NULL)),
    CHECK (kind <> 'judge.tournament' OR (replay IS NOT NULL AND round IS NOT NULL AND round >= 1 AND contest_id IS NOT NULL AND debate_id IS NULL AND attempt <= 3 AND max_output_tokens IS NOT NULL AND max_output_tokens=4096)),
    CHECK (kind <> 'reply' OR round IS NULL OR replay IS NOT NULL),
    CHECK (kind <> 'reply' OR in_reply_to_message_id IS NOT NULL),
    CHECK (
        kind <> 'debate.turn'
        OR (debate_id IS NOT NULL AND round IS NOT NULL)
    ),
    CHECK (
        debate_id IS NULL
        OR (contest_id IS NOT NULL AND contest_id = debate_id)
    ),
    CHECK (
        round IS NULL OR contest_id IS NOT NULL
    ),
    CHECK (
        (kind IN ('judge', 'judge.round', 'probe.report', 'bass_ackwards_prd.freeze', 'bass_ackwards_prd.merge', 'bass_ackwards_prd.revise', 'bass_ackwards_prd.finalize', 'bass_ackwards_prd.apply', 'tune.freeze', 'tune.execute', 'tune.score', 'forge.judge', 'forecast.frame', 'forecast.cruxes', 'decide.shortlist', 'decide.freeze', 'decide.explain', 'negotiate.brief', 'negotiate.playbook', 'blow_it_up.rule', 'readback.diff', 'readback.rewrite', 'debug.merge', 'debug.select', 'debug.report', 'trace.merge', 'trace.assemble', 'rank.explain', 'survey.extract', 'survey.report', 'crosscheck.goal', 'crosscheck.normalize', 'crosscheck.rule', 'judge.tournament', 'census.merge', 'census.final') AND target = 'judge'
            AND case_id IS NOT NULL AND context_id = 'judge:' || case_id)
        OR (kind IN ('reply', 'debate.turn', 'probe.explain', 'bass_ackwards_prd.done', 'bass_ackwards_prd.tree', 'bass_ackwards_prd.review', 'bass_ackwards_prd.must_have', 'tune.cases', 'tune.execute', 'tune.mutate', 'forge.draft', 'forge.rank', 'forge.fuse', 'forecast.estimate', 'forecast.revise', 'decide.options', 'decide.criteria', 'decide.score', 'negotiate.map', 'negotiate.package', 'negotiate.move', 'negotiate.counter', 'blow_it_up.attack', 'negative_nancy.attack', 'blow_it_up.challenge', 'negative_nancy.revision', 'readback.interpret', 'debug.hypothesize', 'debug.test', 'trace.extract', 'trace.verify', 'rank.compare', 'probe.check', 'probe.predict', 'grill.question', 'grill.answer', 'grill.rebuild', 'survey.vote', 'survey.revote', 'crosscheck.inventory', 'crosscheck.cell', 'crosscheck.audit', 'census.hunt', 'census.rate') AND target <> 'judge'
            AND case_id IS NULL AND (
                context_id = target
                OR (kind='reply' AND contest_id IS NULL AND step_id IS NULL
                    AND context_id='followup:' || trigger_event_id || ':' || target)
                OR (kind IN ('reply','debate.turn') AND contest_id IS NOT NULL AND step_id IS NULL
                    AND context_id='contest:' || contest_id || ':followup:' || target)
                OR (kind IN ('reply', 'probe.explain', 'bass_ackwards_prd.done', 'bass_ackwards_prd.tree', 'bass_ackwards_prd.review', 'bass_ackwards_prd.must_have', 'tune.cases', 'tune.execute', 'tune.mutate', 'forge.draft', 'forge.rank', 'forge.fuse', 'forecast.estimate', 'forecast.revise', 'decide.options', 'decide.criteria', 'decide.score', 'negotiate.map', 'negotiate.package', 'negotiate.move', 'negotiate.counter', 'blow_it_up.attack', 'negative_nancy.attack', 'blow_it_up.challenge', 'negative_nancy.revision', 'readback.interpret', 'debug.hypothesize', 'debug.test', 'trace.extract', 'trace.verify', 'rank.compare', 'probe.check', 'probe.predict', 'grill.question', 'grill.answer', 'grill.rebuild', 'survey.vote', 'survey.revote', 'crosscheck.inventory', 'crosscheck.cell', 'crosscheck.audit', 'census.hunt', 'census.rate') AND contest_id IS NOT NULL AND step_id IS NOT NULL
                    AND context_id =
                        'contest:' || contest_id || ':' || step_id || ':' || target)
            ))
    ),
    CHECK (
        status <> 'running'
        OR (
            attempt >= 1
            AND history_through IS NOT NULL
            AND lease_owner IS NOT NULL
            AND lease_until IS NOT NULL
        )
    ),
    CHECK (
        provider_may_have_started = 0
        OR attempt >= 1
    ),
    CHECK (
        kind <> 'judge.round'
        OR (
            debate_id IS NOT NULL
            AND round IS NOT NULL
            AND round BETWEEN 1 AND 20
            AND attempt <= 2
            AND max_output_tokens IS NOT NULL
            AND max_output_tokens = 512
        )
    )
) STRICT;
INSERT INTO work_nancy SELECT * FROM work;
DROP TABLE work;
ALTER TABLE work_nancy RENAME TO work;
CREATE INDEX work_context_queue_idx
    ON work(context_id, status, runnable, trigger_event_seq, work_id);
CREATE INDEX work_unfinished_lease_idx
    ON work(status, lease_until);
CREATE INDEX work_debate_idx
    ON work(debate_id, round, target);
CREATE INDEX work_contest_idx
    ON work(contest_id, round, target);
CREATE INDEX work_held_contest_idx
    ON work(held_by_contest_id) WHERE held_by_contest_id IS NOT NULL;
CREATE INDEX work_case_idx
    ON work(case_id);
CREATE UNIQUE INDEX work_round_judge_idx
    ON work(debate_id, round) WHERE kind = 'judge.round';
CREATE INDEX work_step_idx
    ON work(step_id, target);
CREATE UNIQUE INDEX tournament_work_slot
    ON work(contest_id,round,replay,target)
    WHERE kind='reply' AND round IS NOT NULL AND debate_id IS NULL;
CREATE UNIQUE INDEX tournament_jury_case_slot
    ON work(contest_id,round,replay,case_id) WHERE kind='judge.tournament';
DROP TRIGGER IF EXISTS survey_sources_kind;
CREATE TRIGGER survey_sources_kind BEFORE INSERT ON survey_sources BEGIN
 SELECT CASE WHEN NOT EXISTS(SELECT 1 FROM contests WHERE contest_id=NEW.contest_id AND kind='survey') THEN RAISE(ABORT,'survey identity mismatch') END;
END;
DROP TRIGGER IF EXISTS survey_votes_member;
CREATE TRIGGER survey_votes_member BEFORE INSERT ON survey_votes BEGIN
 SELECT CASE WHEN NOT EXISTS(SELECT 1 FROM survey_sources s,json_each(s.setup_json,'$.participants') p WHERE s.contest_id=NEW.contest_id AND p.value=NEW.nick) THEN RAISE(ABORT,'survey voter mismatch') END;
END;
DROP TRIGGER IF EXISTS grill_plans_kind;
CREATE TRIGGER grill_plans_kind BEFORE INSERT ON grill_plans
WHEN NOT EXISTS (SELECT 1 FROM contests WHERE contest_id=NEW.contest_id AND kind='grill')
BEGIN SELECT RAISE(ABORT, 'grill plan requires grill contest'); END;
DROP TRIGGER IF EXISTS grill_turns_kind;
CREATE TRIGGER grill_turns_kind BEFORE INSERT ON grill_turns
WHEN NOT EXISTS (SELECT 1 FROM contests WHERE contest_id=NEW.contest_id AND kind='grill')
BEGIN SELECT RAISE(ABORT, 'grill turn requires grill contest'); END;
DROP TRIGGER IF EXISTS probe_roles_kind;
CREATE TRIGGER probe_roles_kind BEFORE INSERT ON probe_roles BEGIN
 SELECT CASE WHEN NOT EXISTS(SELECT 1 FROM contests WHERE contest_id=NEW.contest_id AND kind='probe') THEN RAISE(ABORT,'probe kind mismatch') END;
END;
DROP TRIGGER IF EXISTS bass_ackwards_prd_hold_reply;
CREATE TRIGGER bass_ackwards_prd_hold_reply AFTER INSERT ON work
WHEN NEW.kind='reply' AND NEW.status='queued' AND NEW.contest_id IS NULL
BEGIN
 UPDATE work SET held_by_contest_id=(
  SELECT c.contest_id FROM contests c JOIN bass_ackwards_prd_records r USING(contest_id)
  WHERE c.active=1 AND c.kind='bass_ackwards_prd' AND r.record_key='setup'
   AND json_extract(c.state_json,'$.state') NOT IN ('PREFLIGHT','AWAITING_HUMAN')
   AND EXISTS(SELECT 1 FROM json_each(r.body,'$.participants') WHERE value=NEW.target)
 ),runnable=0
 WHERE work_id=NEW.work_id AND EXISTS(
  SELECT 1 FROM contests c JOIN bass_ackwards_prd_records r USING(contest_id)
  WHERE c.active=1 AND c.kind='bass_ackwards_prd' AND r.record_key='setup'
   AND json_extract(c.state_json,'$.state') NOT IN ('PREFLIGHT','AWAITING_HUMAN')
   AND EXISTS(SELECT 1 FROM json_each(r.body,'$.participants') WHERE value=NEW.target)
 );
END;
DROP TRIGGER IF EXISTS tournament_judge_round_slot;
CREATE TRIGGER tournament_judge_round_slot BEFORE INSERT ON work
WHEN NEW.kind='judge.tournament'
 AND NOT EXISTS (SELECT 1 FROM contest_private_maps WHERE contest_id=NEW.contest_id AND scope_key='tournament.setup' AND json_extract(map_json,'$.jury')='peers')
 AND EXISTS (SELECT 1 FROM work WHERE kind='judge.tournament' AND contest_id=NEW.contest_id AND round=NEW.round AND replay=NEW.replay)
BEGIN SELECT RAISE(ABORT,'duplicate tournament judge round'); END;
DROP TRIGGER IF EXISTS tournament_judge_round_slot_update;
CREATE TRIGGER tournament_judge_round_slot_update BEFORE UPDATE OF kind,contest_id,round,replay ON work
WHEN NEW.kind='judge.tournament'
 AND NOT EXISTS (SELECT 1 FROM contest_private_maps WHERE contest_id=NEW.contest_id AND scope_key='tournament.setup' AND json_extract(map_json,'$.jury')='peers')
 AND EXISTS (SELECT 1 FROM work WHERE work_id<>NEW.work_id AND kind='judge.tournament' AND contest_id=NEW.contest_id AND round=NEW.round AND replay=NEW.replay)
BEGIN SELECT RAISE(ABORT,'duplicate tournament judge round'); END;
CREATE TABLE negative_nancy_runs (contest_id TEXT PRIMARY KEY REFERENCES contests(contest_id) ON DELETE CASCADE,setup_json TEXT NOT NULL CHECK(json_valid(setup_json))) STRICT;
CREATE TABLE negative_nancy_ballots (contest_id TEXT NOT NULL REFERENCES negative_nancy_runs(contest_id) ON DELETE CASCADE,nick TEXT NOT NULL,stage TEXT NOT NULL,body TEXT NOT NULL CHECK(json_valid(body)),event_seq INTEGER NOT NULL REFERENCES events(seq),PRIMARY KEY(contest_id,nick,stage)) STRICT;
PRAGMA legacy_alter_table=OFF;
