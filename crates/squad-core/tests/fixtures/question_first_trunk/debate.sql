PRAGMA foreign_keys=OFF;
BEGIN TRANSACTION;
CREATE TABLE alias_cache (
    provider TEXT NOT NULL,
    alias TEXT NOT NULL CHECK(substr(alias,1,1)='~'),
    model_json TEXT NOT NULL CHECK(json_valid(model_json)),
    resolved_at INTEGER NOT NULL CHECK(resolved_at >= 0),
    PRIMARY KEY(provider, alias)
) STRICT;
CREATE TABLE attempts (
    work_id TEXT NOT NULL,
    attempt INTEGER NOT NULL CHECK (attempt >= 1),
    epoch INTEGER NOT NULL CHECK (epoch >= 1),
    target TEXT NOT NULL,
    context_id TEXT NOT NULL,
    provider_request_id TEXT,
    model TEXT NOT NULL,
    response_model TEXT,
    day TEXT NOT NULL,
    started_at TEXT NOT NULL,
    ended_at TEXT,
    outcome TEXT NOT NULL CHECK (outcome IN (
        'completed', 'failed', 'cancelled', 'unknown'
    )),
    usage_json TEXT CHECK (
        usage_json IS NULL
        OR (
            json_valid(usage_json)
            AND json_type(usage_json) = 'object'
        )
    ),
    reported_cost_micros INTEGER CHECK (reported_cost_micros >= 0),
    estimated_cost_usd REAL CHECK (estimated_cost_usd >= 0),
    unresolved INTEGER NOT NULL CHECK (unresolved IN (0, 1)),
    debate_id TEXT,
    case_id TEXT,
    contest_id TEXT,
    PRIMARY KEY (work_id, attempt)
) STRICT;
CREATE TABLE bass_ackwards_prd_records (
 contest_id TEXT NOT NULL REFERENCES contests(contest_id) ON DELETE CASCADE,
 record_key TEXT NOT NULL,
 body TEXT NOT NULL CHECK(json_valid(body)),
 PRIMARY KEY(contest_id,record_key)
) STRICT;
CREATE TABLE blow_it_up_ballots (
    contest_id TEXT NOT NULL REFERENCES blow_it_up_runs(contest_id) ON DELETE CASCADE,
    nick TEXT NOT NULL,
    stage TEXT NOT NULL CHECK(stage IN ('attack','challenge','rule')),
    body TEXT NOT NULL CHECK(json_valid(body)),
    event_seq INTEGER NOT NULL REFERENCES events(seq),
    PRIMARY KEY(contest_id,nick,stage)
) STRICT;
CREATE TABLE blow_it_up_runs (
    contest_id TEXT PRIMARY KEY REFERENCES contests(contest_id) ON DELETE CASCADE,
    setup_json TEXT NOT NULL CHECK(json_valid(setup_json)),
    pool_json TEXT CHECK(pool_json IS NULL OR json_valid(pool_json)),
    tally_json TEXT CHECK(tally_json IS NULL OR json_valid(tally_json))
) STRICT;
CREATE TABLE case_events (
    case_id TEXT NOT NULL REFERENCES cases(case_id),
    event_seq INTEGER NOT NULL REFERENCES events(seq),
    PRIMARY KEY (case_id, event_seq)
) STRICT;
CREATE TABLE cases (
    case_id TEXT PRIMARY KEY,
    context_id TEXT NOT NULL UNIQUE,
    epoch INTEGER NOT NULL CHECK (epoch >= 1),
    contest_id TEXT REFERENCES contests(contest_id),
    judge_model TEXT NOT NULL,
    material_json TEXT NOT NULL CHECK (
        json_valid(material_json) AND json_type(material_json) = 'object'
    ),
    opened_event_seq INTEGER NOT NULL REFERENCES events(seq),
    decision_event_seq INTEGER UNIQUE REFERENCES events(seq),
    state_json TEXT NOT NULL CHECK (
        json_valid(state_json) AND json_type(state_json) = 'object'
    ),
    CHECK (context_id = 'judge:' || case_id)
) STRICT;
CREATE TABLE catalog (
    slug TEXT PRIMARY KEY,
    context_length INTEGER NOT NULL CHECK (context_length >= 1),
    max_output INTEGER CHECK (max_output >= 1),
    pricing_json TEXT NOT NULL CHECK (json_valid(pricing_json)),
    supported_params_json TEXT NOT NULL CHECK (
        json_valid(supported_params_json)
    ),
    fetched_at TEXT NOT NULL
) STRICT;
INSERT INTO "catalog" VALUES('fixture/judge',1000000,65536,'{"completion":"0.000002","prompt":"0.000001"}','["reasoning","response_format","structured_outputs"]','2026-12-04T12:11:21+00:00');
INSERT INTO "catalog" VALUES('fixture/member0',1000000,65536,'{"completion":"0.000002","prompt":"0.000001"}','["reasoning","response_format","structured_outputs"]','2026-12-04T12:11:21+00:00');
INSERT INTO "catalog" VALUES('fixture/member1',1000000,65536,'{"completion":"0.000002","prompt":"0.000001"}','["reasoning","response_format","structured_outputs"]','2026-12-04T12:11:21+00:00');
INSERT INTO "catalog" VALUES('fixture/member2',1000000,65536,'{"completion":"0.000002","prompt":"0.000001"}','["reasoning","response_format","structured_outputs"]','2026-12-04T12:11:21+00:00');
CREATE TABLE census_finders (
    contest_id TEXT NOT NULL,
    pass INTEGER NOT NULL,
    gap_id TEXT NOT NULL,
    nick TEXT NOT NULL,
    hunt_event_seq INTEGER NOT NULL REFERENCES events(seq),
    PRIMARY KEY (contest_id, pass, gap_id, nick),
    FOREIGN KEY (contest_id, pass)
        REFERENCES census_passes(contest_id, pass)
) STRICT;
CREATE TABLE census_passes (
    contest_id TEXT NOT NULL REFERENCES contests(contest_id),
    pass INTEGER NOT NULL CHECK (pass BETWEEN 1 AND 5),
    plan_event_seq INTEGER NOT NULL REFERENCES events(seq),
    merged_ledger_event_seq INTEGER REFERENCES events(seq),
    final_ledger_event_seq INTEGER REFERENCES events(seq),
    report_event_seq INTEGER UNIQUE REFERENCES events(seq),
    tally_json TEXT CHECK (
        tally_json IS NULL
        OR (
            json_valid(tally_json)
            AND json_type(tally_json) = 'object'
        )
    ),
    PRIMARY KEY (contest_id, pass)
) STRICT;
CREATE TABLE census_runs (
 contest_id TEXT PRIMARY KEY REFERENCES contests(contest_id),
 setup_json TEXT NOT NULL CHECK(json_valid(setup_json)),
 current_plan_json TEXT NOT NULL CHECK(json_valid(current_plan_json))
) STRICT;
CREATE TABLE census_work_inputs (
 work_id TEXT PRIMARY KEY REFERENCES work(work_id),
 values_json TEXT NOT NULL CHECK(json_valid(values_json))
) STRICT;
CREATE TABLE contest_answers (
    contest_id TEXT NOT NULL REFERENCES contests(contest_id),
    nick TEXT NOT NULL,
    work_id TEXT NOT NULL UNIQUE REFERENCES work(work_id),
    answer_event_seq INTEGER UNIQUE REFERENCES events(seq),
    outcome TEXT NOT NULL CHECK (outcome IN (
        'pending', 'answered', 'failed', 'stopped'
    )),
    PRIMARY KEY (contest_id, nick),
    CHECK (
        (outcome = 'answered' AND answer_event_seq IS NOT NULL)
        OR (outcome <> 'answered' AND answer_event_seq IS NULL)
    )
) STRICT;
INSERT INTO "contest_answers" VALUES('01a240f7-56a9-7461-a640-34d3ab71be50','member0','01a240f7-56aa-7494-9593-ace70d19375f',NULL,'pending');
INSERT INTO "contest_answers" VALUES('01a240f7-56a9-7461-a640-34d3ab71be50','member1','01a240f7-56ac-715f-8777-10c1cb576101',NULL,'pending');
INSERT INTO "contest_answers" VALUES('01a240f7-56a9-7461-a640-34d3ab71be50','member2','01a240f7-56ad-7699-a7bf-ebf1758079c8',NULL,'pending');
CREATE TABLE contest_artifacts (
 event_seq INTEGER PRIMARY KEY REFERENCES events(seq), contest_id TEXT NOT NULL REFERENCES contests(contest_id), step_id TEXT NOT NULL REFERENCES contest_steps(step_id),
 kind TEXT NOT NULL, artifact_kind TEXT NOT NULL, round INTEGER NOT NULL CHECK(round>=0), actor TEXT NOT NULL,
 audience TEXT NOT NULL CHECK(audience IN ('human','case','members')), recipients TEXT NOT NULL CHECK(json_valid(recipients) AND json_type(recipients)='array'),
 body TEXT NOT NULL CHECK(json_valid(body) AND json_type(body)='object'),
 CHECK((audience='members' AND json_array_length(recipients)>0) OR (audience<>'members' AND json_array_length(recipients)=0))
) STRICT;
CREATE TABLE contest_assignments (
    step_id TEXT NOT NULL REFERENCES contest_steps(step_id),
    target TEXT NOT NULL,
    context_id TEXT NOT NULL,
    payload_refs_json TEXT NOT NULL CHECK (
        json_valid(payload_refs_json)
        AND json_type(payload_refs_json) = 'array'
    ),
    assignment_json TEXT NOT NULL CHECK (
        json_valid(assignment_json) AND json_type(assignment_json) = 'object'
    ),
    work_id TEXT UNIQUE REFERENCES work(work_id),
    outcome TEXT NOT NULL CHECK (outcome IN (
        'pending', 'completed', 'skipped', 'cancelled'
    )),
    error_json TEXT CHECK (
        error_json IS NULL OR json_valid(error_json)
    ),
    PRIMARY KEY (step_id, target)
) STRICT;
CREATE TABLE contest_events (
    contest_id TEXT NOT NULL REFERENCES contests(contest_id),
    event_seq INTEGER NOT NULL REFERENCES events(seq),
    PRIMARY KEY (contest_id, event_seq)
) STRICT;
INSERT INTO "contest_events" VALUES('01a240f7-56a9-7461-a640-34d3ab71be50',1);
CREATE TABLE contest_human_steps (
 contest_id TEXT PRIMARY KEY REFERENCES contests(contest_id), step_id TEXT NOT NULL REFERENCES contest_steps(step_id), state_version INTEGER NOT NULL CHECK(state_version>0),
 pending_json TEXT NOT NULL CHECK(json_valid(pending_json)), closed INTEGER NOT NULL DEFAULT 0 CHECK(closed IN (0,1)), updated_seq INTEGER NOT NULL REFERENCES events(seq)
) STRICT;
CREATE TABLE contest_picks (
    contest_id TEXT PRIMARY KEY REFERENCES contests(contest_id),
    requested_event_seq INTEGER NOT NULL UNIQUE REFERENCES events(seq),
    eligible_json TEXT NOT NULL CHECK (
        json_valid(eligible_json)
        AND json_type(eligible_json) = 'array'
    ),
    required_count INTEGER NOT NULL CHECK (required_count IN (1, 2)),
    picked_json TEXT CHECK (
        picked_json IS NULL
        OR (
            json_valid(picked_json)
            AND json_type(picked_json) = 'array'
        )
    ),
    picked_event_seq INTEGER UNIQUE REFERENCES events(seq),
    CHECK (
        (picked_json IS NULL AND picked_event_seq IS NULL)
        OR (picked_json IS NOT NULL AND picked_event_seq IS NOT NULL)
    )
) STRICT;
CREATE TABLE contest_private_maps (
    contest_id TEXT NOT NULL REFERENCES contests(contest_id),
    scope_key TEXT NOT NULL,
    map_json TEXT NOT NULL CHECK (
        json_valid(map_json) AND json_type(map_json) = 'object'
    ),
    PRIMARY KEY (contest_id, scope_key)
) STRICT;
CREATE TABLE contest_steps (
    step_id TEXT PRIMARY KEY,
    contest_id TEXT NOT NULL REFERENCES contests(contest_id),
    ordinal INTEGER NOT NULL CHECK (ordinal >= 1),
    script_version TEXT NOT NULL,
    move TEXT NOT NULL CHECK (move IN (
        'collect', 'pick', 'fanout', 'turns',
        'judge', 'tally', 'barrier', 'report'
    )),
    pass INTEGER CHECK (pass BETWEEN 1 AND 5),
    state_json TEXT NOT NULL CHECK (
        json_valid(state_json) AND json_type(state_json) = 'object'
    ),
    inputs_json TEXT NOT NULL CHECK (
        json_valid(inputs_json) AND json_type(inputs_json) = 'array'
    ),
    committed INTEGER NOT NULL DEFAULT 0 CHECK (committed IN (0, 1)),
    updated_seq INTEGER REFERENCES events(seq),
    UNIQUE (contest_id, ordinal)
) STRICT;
CREATE TABLE "contests" (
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
INSERT INTO "contests" VALUES('01a240f7-56a9-7461-a640-34d3ab71be50','debate',1,1,'{"contestId":"01a240f7-56a9-7461-a640-34d3ab71be50","kind":"debate","state":"COLLECTING_ANSWERS","stateVersion":1,"questionMessageId":"01a240f7-56a8-75b7-8299-7984c2224e0c","addressed":["member0","member1","member2"],"answers":[],"requiredPicks":2}',1,NULL,NULL,'{"rounds":10}',NULL,NULL);
CREATE TABLE crosscheck_audit_samples (
    step_id TEXT NOT NULL REFERENCES contest_steps(step_id),
    auditor TEXT NOT NULL,
    sample_json TEXT NOT NULL CHECK (
        json_valid(sample_json) AND json_type(sample_json) = 'array'
    ),
    audit_event_seq INTEGER REFERENCES events(seq),
    PRIMARY KEY (step_id, auditor)
) STRICT;
CREATE TABLE crosscheck_cells (
    contest_id TEXT NOT NULL REFERENCES contests(contest_id),
    cell_id TEXT NOT NULL,
    grid_event_seq INTEGER REFERENCES events(seq),
    origin_event_seq INTEGER REFERENCES events(seq),
    items_json TEXT NOT NULL CHECK (
        json_valid(items_json) AND json_type(items_json) = 'array'
    ),
    originators_json TEXT NOT NULL CHECK (
        json_valid(originators_json)
        AND json_type(originators_json) = 'array'
    ),
    reviewer TEXT,
    review_event_seq INTEGER REFERENCES events(seq),
    ruling_event_seq INTEGER REFERENCES events(seq),
    status TEXT NOT NULL CHECK (status IN (
        'pending', 'covered', 'inapplicable', 'gap', 'accepted'
    )),
    evidence_json TEXT NOT NULL CHECK (
        json_valid(evidence_json) AND json_type(evidence_json) = 'object'
    ),
    acceptance_event_seq INTEGER REFERENCES events(seq),
    PRIMARY KEY (contest_id, cell_id),
    CHECK (status <> 'accepted' OR acceptance_event_seq IS NOT NULL),
    CHECK ((grid_event_seq IS NOT NULL AND origin_event_seq IS NULL)
        OR (grid_event_seq IS NULL AND origin_event_seq IS NOT NULL))
) STRICT;
CREATE TABLE debugging_runs (
 contest_id TEXT PRIMARY KEY REFERENCES contests(contest_id) ON DELETE CASCADE,
 setup_json TEXT NOT NULL CHECK(json_valid(setup_json)),
 data_json TEXT NOT NULL CHECK(json_valid(data_json))
) STRICT;
CREATE TABLE decide_records (
 contest_id TEXT NOT NULL REFERENCES contests(contest_id) ON DELETE CASCADE,
 record_key TEXT NOT NULL,
 body TEXT NOT NULL CHECK(json_valid(body)),
 PRIMARY KEY(contest_id,record_key)
) STRICT;
CREATE TABLE deferred_history (
    contest_id TEXT NOT NULL REFERENCES contests(contest_id),
    context_id TEXT NOT NULL,
    origin_event_id TEXT NOT NULL REFERENCES events(id),
    projection_key TEXT NOT NULL,
    projection_json TEXT NOT NULL CHECK(json_valid(projection_json)),
    UNIQUE(context_id,origin_event_id,projection_key)
) STRICT;
CREATE TABLE "events" (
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
INSERT INTO "events" VALUES(1,'01a240f7-56a8-75b7-8299-7984c2224e0c','main',1,1,'user.message','01a240f7-56a8-75b7-8299-7984c2224e0c','01a240f7-56a8-75b7-8299-7984c2224e0c','me','["member0","member1","member2"]','{"body":"Compare designs","contestId":"01a240f7-56a9-7461-a640-34d3ab71be50","messageId":"01a240f7-56a8-75b7-8299-7984c2224e0c","resolvedQuotes":[],"text":"@all $debate Compare designs"}','2026-12-04T12:11:21.129776994+00:00','2026-12-04T12:11:21.129252583+00:00',1,0,2);
INSERT INTO "events" VALUES(2,'01a240f7-56aa-7494-9593-ace6663d2c3a','main',1,1,'contest.collecting','01a240f7-56a8-75b7-8299-7984c2224e0c','01a240f7-56a8-75b7-8299-7984c2224e0c','system','["me"]','{"addressed":["member0","member1","member2"],"contestId":"01a240f7-56a9-7461-a640-34d3ab71be50","kind":"debate","question":"Compare designs","questionMessageId":"01a240f7-56a8-75b7-8299-7984c2224e0c"}','2026-12-04T12:11:21.130535430+00:00','2026-12-04T12:11:21.129252583+00:00',1,1,2);
CREATE TABLE forecast_records (
 contest_id TEXT NOT NULL REFERENCES contests(contest_id) ON DELETE CASCADE,
 record_key TEXT NOT NULL,
 body TEXT NOT NULL CHECK(json_valid(body)),
 event_seq INTEGER REFERENCES events(seq),
 PRIMARY KEY(contest_id,record_key)
) STRICT;
CREATE TABLE forecast_runs (
 contest_id TEXT PRIMARY KEY REFERENCES contests(contest_id) ON DELETE CASCADE,
 setup_json TEXT NOT NULL CHECK(json_valid(setup_json)),
 case_id TEXT NOT NULL,
 frame_json TEXT CHECK(frame_json IS NULL OR json_valid(frame_json)),
 first_aggregate_json TEXT CHECK(first_aggregate_json IS NULL OR json_valid(first_aggregate_json)),
 final_aggregate_json TEXT CHECK(final_aggregate_json IS NULL OR json_valid(final_aggregate_json))
) STRICT;
CREATE TABLE forecast_work_inputs (
 work_id TEXT PRIMARY KEY REFERENCES work(work_id) ON DELETE CASCADE,
 input_json TEXT NOT NULL CHECK(json_valid(input_json))
) STRICT;
CREATE TABLE forge_inputs (
 work_id TEXT PRIMARY KEY REFERENCES work(work_id) ON DELETE CASCADE,
 input_json TEXT NOT NULL CHECK(json_valid(input_json))
) STRICT;
CREATE TABLE grill_plans (
    contest_id TEXT NOT NULL REFERENCES contests(contest_id),
    version INTEGER NOT NULL CHECK (version >= 1),
    round INTEGER NOT NULL CHECK (round >= 0),
    event_seq INTEGER NOT NULL UNIQUE REFERENCES events(seq),
    content TEXT NOT NULL,
    PRIMARY KEY (contest_id, version)
) STRICT;
CREATE TABLE grill_turns (
    contest_id TEXT NOT NULL REFERENCES contests(contest_id),
    round INTEGER NOT NULL CHECK (round BETWEEN 1 AND 10),
    turn INTEGER NOT NULL CHECK (turn >= 1),
    griller TEXT NOT NULL,
    angle TEXT NOT NULL,
    plan_version INTEGER NOT NULL CHECK (plan_version >= 1),
    question_event_seq INTEGER UNIQUE REFERENCES events(seq),
    answer_event_seq INTEGER UNIQUE REFERENCES events(seq),
    pass_event_seq INTEGER UNIQUE REFERENCES events(seq),
    state_json TEXT NOT NULL CHECK (
        json_valid(state_json) AND json_type(state_json) = 'object'
    ),
    PRIMARY KEY (contest_id, round, turn),
    FOREIGN KEY (contest_id, plan_version)
        REFERENCES grill_plans(contest_id, version),
    CHECK (
        pass_event_seq IS NULL
        OR (question_event_seq IS NULL AND answer_event_seq IS NULL)
    )
) STRICT;
CREATE TABLE history (
    pos INTEGER PRIMARY KEY CHECK (pos >= 1),
    context_id TEXT NOT NULL,
    event_seq INTEGER NOT NULL REFERENCES events(seq),
    origin_event_id TEXT NOT NULL REFERENCES events(id),
    projection_key TEXT NOT NULL,
    role TEXT NOT NULL CHECK (role IN ('system', 'user', 'assistant')),
    name TEXT,
    content TEXT NOT NULL,
    meta TEXT NOT NULL CHECK (
        json_valid(meta) AND json_type(meta) = 'object'
    ),
    excluded INTEGER NOT NULL DEFAULT 0 CHECK (excluded IN (0, 1)),
    UNIQUE (context_id, origin_event_id, projection_key)
) STRICT;
INSERT INTO "history" VALUES(1,'member0',1,'01a240f7-56a8-75b7-8299-7984c2224e0c','ordinary.input','user',NULL,'Compare designs','{"originEventId":"01a240f7-56a8-75b7-8299-7984c2224e0c","originSeq":"1","author":"me","projectionKey":"ordinary.input"}',0);
INSERT INTO "history" VALUES(2,'member1',1,'01a240f7-56a8-75b7-8299-7984c2224e0c','ordinary.input','user',NULL,'Compare designs','{"originEventId":"01a240f7-56a8-75b7-8299-7984c2224e0c","originSeq":"1","author":"me","projectionKey":"ordinary.input"}',0);
INSERT INTO "history" VALUES(3,'member2',1,'01a240f7-56a8-75b7-8299-7984c2224e0c','ordinary.input','user',NULL,'Compare designs','{"originEventId":"01a240f7-56a8-75b7-8299-7984c2224e0c","originSeq":"1","author":"me","projectionKey":"ordinary.input"}',0);
CREATE TABLE judge_repairs (
    work_id TEXT NOT NULL REFERENCES work(work_id),
    attempt INTEGER NOT NULL CHECK (attempt >= 1),
    case_id TEXT NOT NULL REFERENCES cases(case_id),
    rejected_output TEXT NOT NULL,
    validation_errors_json TEXT NOT NULL CHECK (
        json_valid(validation_errors_json)
        AND json_type(validation_errors_json) = 'array'
    ),
    PRIMARY KEY (work_id, attempt)
) STRICT;
CREATE TABLE mode_artifacts (
    event_seq INTEGER PRIMARY KEY REFERENCES events(seq),
    contest_id TEXT NOT NULL REFERENCES contests(contest_id),
    step_id TEXT NOT NULL REFERENCES contest_steps(step_id),
    artifact_kind TEXT NOT NULL,
    work_id TEXT UNIQUE REFERENCES work(work_id),
    source_refs_json TEXT NOT NULL CHECK (
        json_valid(source_refs_json)
        AND json_type(source_refs_json) = 'array'
    )
) STRICT;
CREATE TABLE mode_repairs (
 work_id TEXT NOT NULL REFERENCES work(work_id), attempt INTEGER NOT NULL CHECK(attempt IN (2,3)),
 rejected_output TEXT NOT NULL, validation_errors_json TEXT NOT NULL CHECK(json_valid(validation_errors_json)),
 PRIMARY KEY(work_id,attempt)
) STRICT;
CREATE TABLE models (
    nick TEXT PRIMARY KEY,
    role TEXT NOT NULL CHECK (role IN ('member', 'judge')),
    roster_order INTEGER UNIQUE CHECK (
        roster_order IS NULL OR roster_order >= 0
    ),
    requested_slug TEXT NOT NULL,
    resolved_slug TEXT NOT NULL,
    context_length INTEGER NOT NULL CHECK (context_length >= 1),
    pricing_json TEXT NOT NULL CHECK (json_valid(pricing_json)),
    resolved_at TEXT NOT NULL,
    CHECK (
        (role = 'member' AND roster_order IS NOT NULL)
        OR (role = 'judge' AND roster_order IS NULL)
    )
) STRICT;
INSERT INTO "models" VALUES('member0','member',0,'fixture/member0','fixture/member0',1000000,'{"completion":"0.000002","prompt":"0.000001"}','2026-12-04T12:11:21.116409910+00:00');
INSERT INTO "models" VALUES('member1','member',1,'fixture/member1','fixture/member1',1000000,'{"completion":"0.000002","prompt":"0.000001"}','2026-12-04T12:11:21.116412425+00:00');
INSERT INTO "models" VALUES('member2','member',2,'fixture/member2','fixture/member2',1000000,'{"completion":"0.000002","prompt":"0.000001"}','2026-12-04T12:11:21.116414088+00:00');
INSERT INTO "models" VALUES('judge','judge',NULL,'fixture/judge','fixture/judge',1000000,'{"completion":"0.000002","prompt":"0.000001"}','2026-12-04T12:11:21.116626862+00:00');
CREATE TABLE negative_nancy_ballots (contest_id TEXT NOT NULL REFERENCES negative_nancy_runs(contest_id) ON DELETE CASCADE,nick TEXT NOT NULL,stage TEXT NOT NULL,body TEXT NOT NULL CHECK(json_valid(body)),event_seq INTEGER NOT NULL REFERENCES events(seq),PRIMARY KEY(contest_id,nick,stage)) STRICT;
CREATE TABLE negative_nancy_runs (contest_id TEXT PRIMARY KEY REFERENCES contests(contest_id) ON DELETE CASCADE,setup_json TEXT NOT NULL CHECK(json_valid(setup_json))) STRICT;
CREATE TABLE negotiate_inputs (
 work_id TEXT PRIMARY KEY REFERENCES work(work_id) ON DELETE CASCADE,
 input_json TEXT NOT NULL CHECK(json_valid(input_json))
) STRICT;
CREATE TABLE negotiate_journal (
 contest_id TEXT NOT NULL REFERENCES contests(contest_id) ON DELETE CASCADE,
 key TEXT NOT NULL,
 value_json TEXT NOT NULL CHECK(json_valid(value_json)),
 PRIMARY KEY(contest_id,key)
) STRICT;
CREATE TABLE probe_roles (
 contest_id TEXT NOT NULL REFERENCES contests(contest_id), nick TEXT NOT NULL,
 role TEXT NOT NULL CHECK(role IN ('explainer','checker','sitting_out')),
 initial_event_seq INTEGER REFERENCES events(seq), prediction_event_seq INTEGER REFERENCES events(seq),
 PRIMARY KEY(contest_id,nick), CHECK(role='explainer' OR prediction_event_seq IS NULL)
) STRICT;
CREATE TABLE rank_runs (
  contest_id TEXT PRIMARY KEY REFERENCES contests(contest_id) ON DELETE CASCADE,
  setup_json TEXT NOT NULL CHECK(json_valid(setup_json)),
  run_json TEXT NOT NULL CHECK(json_valid(run_json))
);
CREATE TABLE readback_runs (
 contest_id TEXT PRIMARY KEY REFERENCES contests(contest_id) ON DELETE CASCADE,
 setup_json TEXT NOT NULL CHECK(json_valid(setup_json)),
 data_json TEXT NOT NULL CHECK(json_valid(data_json))
) STRICT;
CREATE TABLE receipts (
    request_id TEXT PRIMARY KEY,
    epoch INTEGER NOT NULL CHECK (epoch >= 1),
    producer_identity TEXT NOT NULL,
    normalized_digest TEXT NOT NULL,
    result_json TEXT NOT NULL CHECK (json_valid(result_json)),
    committed_cursor INTEGER REFERENCES events(seq)
) STRICT;
INSERT INTO "receipts" VALUES('01a240f7-569a-7277-9307-ed1f29295ae1',1,'model-resolver','d2d3593ae4ece27a4101f9aee942e0f5e91a516a10ef680d80b3920baef65c6f','{"Accepted":{"requestId":"01a240f7-569a-7277-9307-ed1f29295ae1","eventIds":[]}}',NULL);
INSERT INTO "receipts" VALUES('01a240f7-569b-7745-9796-94c0cff6f45c',1,'model-resolver','d2d3593ae4ece27a4101f9aee942e0f5e91a516a10ef680d80b3920baef65c6f','{"Accepted":{"requestId":"01a240f7-569b-7745-9796-94c0cff6f45c","eventIds":[]}}',NULL);
INSERT INTO "receipts" VALUES('01a240f7-56a8-75b7-8299-7984c2224e0c',1,'me','60c41f44c7862da43f39eba3f421b498d7ef8ce6da3f113688bbd7e94df77858','{"Accepted":{"requestId":"01a240f7-56a8-75b7-8299-7984c2224e0c","eventIds":["01a240f7-56a8-75b7-8299-7984c2224e0c","01a240f7-56aa-7494-9593-ace6663d2c3a"],"cursor":"2"}}',2);
CREATE TABLE reservations (
    reservation_id TEXT PRIMARY KEY,
    epoch INTEGER NOT NULL CHECK (epoch >= 1),
    work_id TEXT,
    attempt INTEGER CHECK (attempt >= 1),
    debate_id TEXT,
    plan_id TEXT,
    amount_usd REAL NOT NULL CHECK (amount_usd >= 0),
    unresolved INTEGER NOT NULL DEFAULT 0
        CHECK (unresolved IN (0, 1)),
    meta TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(meta)),
    contest_id TEXT,
    day TEXT NOT NULL,
    amount_micros INTEGER NOT NULL CHECK (amount_micros >= 0)
) STRICT;
CREATE TABLE room_meta (
    room_id TEXT PRIMARY KEY CHECK (room_id = 'main'),
    schema_version INTEGER NOT NULL CHECK (schema_version >= 1),
    epoch INTEGER NOT NULL CHECK (epoch >= 1),
    next_event_seq INTEGER NOT NULL CHECK (next_event_seq >= 1),
    next_history_pos INTEGER NOT NULL CHECK (next_history_pos >= 1),
    replay_floor INTEGER CHECK (replay_floor >= 1)
) STRICT;
INSERT INTO "room_meta" VALUES('main',2,1,3,4,NULL);
CREATE TABLE room_questions (
    run_id TEXT PRIMARY KEY,
    request_json TEXT NOT NULL CHECK(json_valid(request_json)),
    participants_json TEXT NOT NULL CHECK(json_valid(participants_json)),
    estimated_usd REAL NOT NULL CHECK(estimated_usd >= 0),
    worst_case_usd REAL NOT NULL CHECK(worst_case_usd >= 0),
    status TEXT NOT NULL CHECK(status IN ('pending_confirmation','running','cancelled','expired')),
    expires_at TEXT NOT NULL
) STRICT;
CREATE TABLE round_scores (
    debate_id TEXT NOT NULL REFERENCES contests(contest_id),
    case_id TEXT NOT NULL REFERENCES cases(case_id),
    round INTEGER NOT NULL CHECK (round BETWEEN 1 AND 20),
    work_id TEXT NOT NULL UNIQUE REFERENCES work(work_id),
    event_seq INTEGER NOT NULL UNIQUE REFERENCES events(seq),
    scores_json TEXT CHECK (
        scores_json IS NULL
        OR (
            json_valid(scores_json)
            AND json_type(scores_json) = 'object'
        )
    ),
    tally_json TEXT NOT NULL CHECK (
        json_valid(tally_json) AND json_type(tally_json) = 'object'
    ),
    reason TEXT,
    PRIMARY KEY (debate_id, round),
    CHECK (
        (scores_json IS NULL AND reason IS NOT NULL AND reason = 'unscored')
        OR (scores_json IS NOT NULL AND reason IS NULL)
    )
) STRICT;
CREATE TABLE scores (
    nick TEXT PRIMARY KEY,
    wins INTEGER NOT NULL CHECK (wins >= 0),
    losses INTEGER NOT NULL CHECK (losses >= 0),
    trophies INTEGER NOT NULL DEFAULT 0 CHECK (trophies >= 0),
    updated_seq INTEGER REFERENCES events(seq)
) STRICT;
CREATE TABLE session_lifecycle (
    singleton INTEGER PRIMARY KEY CHECK(singleton = 1),
    name TEXT,
    deleted INTEGER NOT NULL DEFAULT 0 CHECK(deleted IN (0,1))
) STRICT;
INSERT INTO "session_lifecycle" VALUES(1,NULL,0);
CREATE TABLE spend_daily (
    day TEXT PRIMARY KEY,
    spent_micros INTEGER NOT NULL CHECK (spent_micros >= 0),
    reserved_micros INTEGER NOT NULL CHECK (reserved_micros >= 0),
    unknown_calls INTEGER NOT NULL CHECK (unknown_calls >= 0)
) STRICT;
CREATE TABLE startup_resolution (id INTEGER PRIMARY KEY CHECK(id=1), snapshot_json TEXT NOT NULL CHECK(json_valid(snapshot_json))) STRICT;
INSERT INTO "startup_resolution" VALUES(1,'{"catalog":{"fetched_at":1796386281,"models":{"fixture/judge":{"id":"fixture/judge","context_length":1000000,"output_limit":65536,"supported_parameters":["reasoning","response_format","structured_outputs"],"reasoning_efforts":[],"pricing":{"completion":"0.000002","prompt":"0.000001"}},"fixture/member0":{"id":"fixture/member0","context_length":1000000,"output_limit":65536,"supported_parameters":["reasoning","response_format","structured_outputs"],"reasoning_efforts":[],"pricing":{"completion":"0.000002","prompt":"0.000001"}},"fixture/member1":{"id":"fixture/member1","context_length":1000000,"output_limit":65536,"supported_parameters":["reasoning","response_format","structured_outputs"],"reasoning_efforts":[],"pricing":{"completion":"0.000002","prompt":"0.000001"}},"fixture/member2":{"id":"fixture/member2","context_length":1000000,"output_limit":65536,"supported_parameters":["reasoning","response_format","structured_outputs"],"reasoning_efforts":[],"pricing":{"completion":"0.000002","prompt":"0.000001"}}}},"cached":false,"members":[{"nick":"member0","configured":"fixture/member0","model":{"id":"fixture/member0","context_length":1000000,"output_limit":65536,"supported_parameters":["reasoning","response_format","structured_outputs"],"reasoning_efforts":[],"pricing":{"completion":"0.000002","prompt":"0.000001"}},"error":null,"probes":[],"free":false},{"nick":"member1","configured":"fixture/member1","model":{"id":"fixture/member1","context_length":1000000,"output_limit":65536,"supported_parameters":["reasoning","response_format","structured_outputs"],"reasoning_efforts":[],"pricing":{"completion":"0.000002","prompt":"0.000001"}},"error":null,"probes":[],"free":false},{"nick":"member2","configured":"fixture/member2","model":{"id":"fixture/member2","context_length":1000000,"output_limit":65536,"supported_parameters":["reasoning","response_format","structured_outputs"],"reasoning_efforts":[],"pricing":{"completion":"0.000002","prompt":"0.000001"}},"error":null,"probes":[],"free":false}],"judge":{"nick":"judge","configured":"fixture/judge","model":{"id":"fixture/judge","context_length":1000000,"output_limit":65536,"supported_parameters":["reasoning","response_format","structured_outputs"],"reasoning_efforts":[],"pricing":{"completion":"0.000002","prompt":"0.000001"}},"error":null,"probes":[],"free":false},"diagnostics":["member0 selection=concrete concrete=fixture/member0 catalog_at=1796386281 cached=false","member1 selection=concrete concrete=fixture/member1 catalog_at=1796386281 cached=false","member2 selection=concrete concrete=fixture/member2 catalog_at=1796386281 cached=false","judge selection=concrete concrete=fixture/judge catalog_at=1796386281 cached=false"]}');
CREATE TABLE superseded (
    superseded_event_id TEXT PRIMARY KEY REFERENCES events(id),
    superseded_message_id TEXT NOT NULL UNIQUE,
    member TEXT NOT NULL,
    in_reply_to_message_id TEXT NOT NULL,
    replacement_work_id TEXT NOT NULL UNIQUE REFERENCES work(work_id),
    replacement_message_id TEXT NOT NULL UNIQUE,
    marker_event_seq INTEGER NOT NULL UNIQUE REFERENCES events(seq)
) STRICT;
CREATE TABLE survey_claims (
 contest_id TEXT NOT NULL REFERENCES survey_sources(contest_id),
 claim_id TEXT NOT NULL,
 extraction_event_seq INTEGER NOT NULL REFERENCES events(seq),
 claim_text TEXT NOT NULL CHECK(length(trim(claim_text))>0),
 origins_json TEXT NOT NULL CHECK(json_valid(origins_json) AND json_type(origins_json)='array' AND json_array_length(origins_json)>0),
 PRIMARY KEY(contest_id,claim_id)
) STRICT;
CREATE TABLE survey_sources (
 contest_id TEXT PRIMARY KEY REFERENCES contests(contest_id),
 setup_json TEXT NOT NULL CHECK(json_valid(setup_json)),
 CHECK(json_extract(setup_json,'$.contestId')=contest_id)
) STRICT;
CREATE TABLE survey_votes (
 contest_id TEXT NOT NULL,
 claim_id TEXT NOT NULL,
 ballot INTEGER NOT NULL CHECK(ballot IN (1,2)),
 nick TEXT NOT NULL,
 vote TEXT NOT NULL CHECK(vote IN ('AGREE','DISAGREE','UNSURE')),
 confidence INTEGER NOT NULL CHECK(confidence BETWEEN 1 AND 5),
 reason TEXT NOT NULL CHECK(length(trim(reason))>0),
 change_evidence TEXT CHECK(ballot<>2 OR (change_evidence IS NOT NULL AND length(trim(change_evidence))>0)),
 event_seq INTEGER NOT NULL REFERENCES events(seq),
 PRIMARY KEY(contest_id,claim_id,ballot,nick),
 FOREIGN KEY(contest_id,claim_id) REFERENCES survey_claims(contest_id,claim_id)
) STRICT;
CREATE TABLE tournament_labels (
    contest_id TEXT NOT NULL REFERENCES contests(contest_id),
    round INTEGER NOT NULL CHECK (round >= 1),
    replay INTEGER NOT NULL CHECK (replay IN (0, 1)),
    label TEXT NOT NULL,
    nick TEXT NOT NULL,
    PRIMARY KEY (contest_id, round, replay, label),
    UNIQUE (contest_id, round, replay, nick)
) STRICT;
CREATE TABLE tournament_results (
    contest_id TEXT NOT NULL REFERENCES contests(contest_id),
    round INTEGER NOT NULL CHECK (round >= 1),
    nick TEXT NOT NULL,
    entry_event_seq INTEGER REFERENCES events(seq),
    result_event_seq INTEGER NOT NULL UNIQUE REFERENCES events(seq),
    rank INTEGER NOT NULL CHECK (rank >= 1),
    score INTEGER CHECK (score BETWEEN 1 AND 10),
    critique TEXT,
    eliminated INTEGER NOT NULL CHECK (eliminated IN (0, 1)),
    PRIMARY KEY (contest_id, round, nick),
    UNIQUE (contest_id, round, rank)
) STRICT;
CREATE TABLE tournament_rounds (
    contest_id TEXT NOT NULL REFERENCES contests(contest_id),
    round INTEGER NOT NULL CHECK (round >= 1),
    replay INTEGER NOT NULL CHECK (replay IN (0, 1)),
    judge_work_id TEXT UNIQUE REFERENCES work(work_id),
    ranking_event_seq INTEGER UNIQUE REFERENCES events(seq),
    state_json TEXT NOT NULL CHECK (
        json_valid(state_json) AND json_type(state_json) = 'object'
    ),
    PRIMARY KEY (contest_id, round, replay)
) STRICT;
CREATE TABLE trace_runs (
 contest_id TEXT PRIMARY KEY REFERENCES contests(contest_id) ON DELETE CASCADE,
 setup_json TEXT NOT NULL CHECK(json_valid(setup_json)),
 data_json TEXT NOT NULL CHECK(json_valid(data_json))
) STRICT;
CREATE TABLE tune_executions (
 contest_id TEXT NOT NULL REFERENCES contests(contest_id) ON DELETE CASCADE,
 candidate_id TEXT NOT NULL,
 case_label TEXT NOT NULL,
 execution_json TEXT NOT NULL CHECK(json_valid(execution_json)),
 PRIMARY KEY(contest_id,candidate_id,case_label)
);
CREATE TABLE tune_runs (
 contest_id TEXT PRIMARY KEY REFERENCES contests(contest_id) ON DELETE CASCADE,
 run_json TEXT NOT NULL CHECK(json_valid(run_json))
);
CREATE TABLE "vars" (
    name TEXT PRIMARY KEY CHECK (name IN (
        'TUNE_GENERATIONS', 'PRD_HUMAN_REVIEW', 'ROUNDS', 'GRILL_ROUNDS', 'CENSUS_PASSES', 'NEGOTIATE_ROUNDS', 'READBACK_ROUNDS', 'DEBUG_ROUNDS'
    )),
    value INTEGER NOT NULL,
    updated_seq INTEGER REFERENCES events(seq),
    CHECK (
        (name = 'TUNE_GENERATIONS' AND value BETWEEN 1 AND 6) OR (name = 'PRD_HUMAN_REVIEW' AND value BETWEEN 0 AND 1) OR (name = 'ROUNDS' AND value BETWEEN 1 AND 20)
        OR (name = 'GRILL_ROUNDS' AND value BETWEEN 1 AND 10)
        OR (name = 'CENSUS_PASSES' AND value BETWEEN 1 AND 5) OR (name IN ('NEGOTIATE_ROUNDS','DEBUG_ROUNDS') AND value BETWEEN 1 AND 6) OR (name='READBACK_ROUNDS' AND value BETWEEN 1 AND 4)
    )
) STRICT;
INSERT INTO "vars" VALUES('NEGOTIATE_ROUNDS',3,NULL);
INSERT INTO "vars" VALUES('READBACK_ROUNDS',2,NULL);
INSERT INTO "vars" VALUES('DEBUG_ROUNDS',3,NULL);
INSERT INTO "vars" VALUES('TUNE_GENERATIONS',3,NULL);
INSERT INTO "vars" VALUES('PRD_HUMAN_REVIEW',0,NULL);
INSERT INTO "vars" VALUES('ROUNDS',10,NULL);
INSERT INTO "vars" VALUES('GRILL_ROUNDS',2,NULL);
INSERT INTO "vars" VALUES('CENSUS_PASSES',2,NULL);
CREATE TABLE "work" (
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
INSERT INTO "work" VALUES('01a240f7-56aa-7494-9593-ace70d19375f','reply','member0','member0',1,'01a240f7-56a8-75b7-8299-7984c2224e0c','01a240f7-56aa-7494-9593-ace8e76b6651','01a240f7-56a8-75b7-8299-7984c2224e0c',NULL,0,'queued',1,NULL,0,NULL,NULL,0,1,NULL,'{"binding":{"effort":"medium","model":"fixture/member0"},"work":{"attempt":1,"contestId":"01a240f7-56a9-7461-a640-34d3ab71be50","contextId":"member0","historyThrough":"1","inReplyToMessageId":"01a240f7-56a8-75b7-8299-7984c2224e0c","kind":"reply","messageId":"01a240f7-56aa-7494-9593-ace8e76b6651","target":"member0","triggerEventId":"01a240f7-56a8-75b7-8299-7984c2224e0c","workId":"01a240f7-56aa-7494-9593-ace70d19375f"}}','01a240f7-56a9-7461-a640-34d3ab71be50',NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL);
INSERT INTO "work" VALUES('01a240f7-56ac-715f-8777-10c1cb576101','reply','member1','member1',1,'01a240f7-56a8-75b7-8299-7984c2224e0c','01a240f7-56ac-715f-8777-10c21d5a6881','01a240f7-56a8-75b7-8299-7984c2224e0c',NULL,0,'queued',1,NULL,0,NULL,NULL,0,1,NULL,'{"binding":{"effort":"medium","model":"fixture/member1"},"work":{"attempt":1,"contestId":"01a240f7-56a9-7461-a640-34d3ab71be50","contextId":"member1","historyThrough":"1","inReplyToMessageId":"01a240f7-56a8-75b7-8299-7984c2224e0c","kind":"reply","messageId":"01a240f7-56ac-715f-8777-10c21d5a6881","target":"member1","triggerEventId":"01a240f7-56a8-75b7-8299-7984c2224e0c","workId":"01a240f7-56ac-715f-8777-10c1cb576101"}}','01a240f7-56a9-7461-a640-34d3ab71be50',NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL);
INSERT INTO "work" VALUES('01a240f7-56ad-7699-a7bf-ebf1758079c8','reply','member2','member2',1,'01a240f7-56a8-75b7-8299-7984c2224e0c','01a240f7-56ad-7699-a7bf-ebf21d966609','01a240f7-56a8-75b7-8299-7984c2224e0c',NULL,0,'queued',1,NULL,0,NULL,NULL,0,1,NULL,'{"binding":{"effort":"medium","model":"fixture/member2"},"work":{"attempt":1,"contestId":"01a240f7-56a9-7461-a640-34d3ab71be50","contextId":"member2","historyThrough":"1","inReplyToMessageId":"01a240f7-56a8-75b7-8299-7984c2224e0c","kind":"reply","messageId":"01a240f7-56ad-7699-a7bf-ebf21d966609","target":"member2","triggerEventId":"01a240f7-56a8-75b7-8299-7984c2224e0c","workId":"01a240f7-56ad-7699-a7bf-ebf1758079c8"}}','01a240f7-56a9-7461-a640-34d3ab71be50',NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL);
CREATE INDEX history_context_pos_idx
    ON history(context_id, pos);
CREATE INDEX history_event_idx
    ON history(event_seq, context_id);
CREATE INDEX contest_events_event_idx
    ON contest_events(event_seq);
CREATE INDEX cases_contest_idx
    ON cases(contest_id);
CREATE INDEX case_events_event_idx
    ON case_events(event_seq);
CREATE INDEX round_scores_case_idx
    ON round_scores(case_id, round);
CREATE INDEX mode_artifacts_contest_step_idx
    ON mode_artifacts(contest_id, step_id, event_seq);
CREATE INDEX receipts_cursor_idx
    ON receipts(committed_cursor);
CREATE INDEX attempts_unresolved_idx
    ON attempts(unresolved, epoch);
CREATE INDEX attempts_day_idx
    ON attempts(day);
CREATE INDEX reservations_work_attempt_idx
    ON reservations(work_id, attempt);
CREATE INDEX reservations_plan_idx
    ON reservations(plan_id);
CREATE INDEX reservations_unresolved_idx
    ON reservations(unresolved, epoch);
CREATE INDEX reservations_day_idx
    ON reservations(day);
CREATE INDEX superseded_member_idx
    ON superseded(member, marker_event_seq);
CREATE UNIQUE INDEX tournament_one_accepted_execution
    ON tournament_rounds(contest_id, round) WHERE ranking_event_seq IS NOT NULL;
CREATE UNIQUE INDEX contests_one_active_idx
    ON contests(active) WHERE active = 1;
CREATE INDEX events_kind_seq_idx
    ON events(kind, seq);
CREATE INDEX events_correlation_seq_idx
    ON events(correlation_id, seq);
CREATE UNIQUE INDEX tournament_entry_slot
    ON events(json_extract(payload,'$.contestId'),json_extract(payload,'$.round'),json_extract(payload,'$.replay'),json_extract(payload,'$.entrant')) WHERE kind='tournament.entry';
CREATE INDEX question_reply_trigger ON events(json_extract(payload,'$.triggerEventId'),seq) WHERE kind='message.final';
CREATE UNIQUE INDEX tournament_work_slot
    ON work(contest_id,round,replay,target)
    WHERE kind='reply' AND round IS NOT NULL AND debate_id IS NULL;
CREATE INDEX work_case_idx
    ON work(case_id);
CREATE INDEX work_contest_idx
    ON work(contest_id, round, target);
CREATE INDEX work_context_queue_idx
    ON work(context_id, status, runnable, trigger_event_seq, work_id);
CREATE INDEX work_debate_idx
    ON work(debate_id, round, target);
CREATE INDEX work_held_contest_idx
    ON work(held_by_contest_id) WHERE held_by_contest_id IS NOT NULL;
CREATE INDEX work_step_idx
    ON work(step_id, target);
CREATE INDEX work_unfinished_lease_idx
    ON work(status, lease_until);
CREATE UNIQUE INDEX work_round_judge_idx ON work(debate_id,round)
WHERE kind='judge.round' AND json_type(scheduling_meta,'$.replacedBy') IS NULL;
CREATE UNIQUE INDEX tournament_jury_case_slot ON work(contest_id,round,replay,case_id)
WHERE kind='judge.tournament' AND json_type(scheduling_meta,'$.replacedBy') IS NULL;
CREATE TRIGGER survey_sources_kind BEFORE INSERT ON survey_sources BEGIN
 SELECT CASE WHEN NOT EXISTS(SELECT 1 FROM contests WHERE contest_id=NEW.contest_id AND kind='survey') THEN RAISE(ABORT,'survey identity mismatch') END;
END;
CREATE TRIGGER survey_votes_member BEFORE INSERT ON survey_votes BEGIN
 SELECT CASE WHEN NOT EXISTS(SELECT 1 FROM survey_sources s,json_each(s.setup_json,'$.participants') p WHERE s.contest_id=NEW.contest_id AND p.value=NEW.nick) THEN RAISE(ABORT,'survey voter mismatch') END;
END;
CREATE TRIGGER grill_plans_kind BEFORE INSERT ON grill_plans
WHEN NOT EXISTS (SELECT 1 FROM contests WHERE contest_id=NEW.contest_id AND kind='grill')
BEGIN SELECT RAISE(ABORT, 'grill plan requires grill contest'); END;
CREATE TRIGGER grill_turns_kind BEFORE INSERT ON grill_turns
WHEN NOT EXISTS (SELECT 1 FROM contests WHERE contest_id=NEW.contest_id AND kind='grill')
BEGIN SELECT RAISE(ABORT, 'grill turn requires grill contest'); END;
CREATE TRIGGER probe_roles_kind BEFORE INSERT ON probe_roles BEGIN
 SELECT CASE WHEN NOT EXISTS(SELECT 1 FROM contests WHERE contest_id=NEW.contest_id AND kind='probe') THEN RAISE(ABORT,'probe kind mismatch') END;
END;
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
CREATE TRIGGER tournament_judge_round_slot BEFORE INSERT ON work
WHEN NEW.kind='judge.tournament'
 AND NOT EXISTS (SELECT 1 FROM contest_private_maps WHERE contest_id=NEW.contest_id AND scope_key='tournament.setup' AND json_extract(map_json,'$.jury')='peers')
 AND EXISTS (SELECT 1 FROM work WHERE kind='judge.tournament' AND contest_id=NEW.contest_id AND round=NEW.round AND replay=NEW.replay AND json_type(scheduling_meta,'$.replacedBy') IS NULL)
BEGIN SELECT RAISE(ABORT,'duplicate tournament judge round'); END;
CREATE TRIGGER tournament_judge_round_slot_update BEFORE UPDATE OF kind,contest_id,round,replay ON work
WHEN NEW.kind='judge.tournament'
 AND NOT EXISTS (SELECT 1 FROM contest_private_maps WHERE contest_id=NEW.contest_id AND scope_key='tournament.setup' AND json_extract(map_json,'$.jury')='peers')
 AND EXISTS (SELECT 1 FROM work WHERE work_id<>NEW.work_id AND kind='judge.tournament' AND contest_id=NEW.contest_id AND round=NEW.round AND replay=NEW.replay AND json_type(scheduling_meta,'$.replacedBy') IS NULL)
BEGIN SELECT RAISE(ABORT,'duplicate tournament judge round'); END;
CREATE TRIGGER work_replacement_requires_failure BEFORE UPDATE OF scheduling_meta ON work
WHEN json_type(OLD.scheduling_meta,'$.replacedBy') IS NULL AND json_type(NEW.scheduling_meta,'$.replacedBy') IS NOT NULL AND OLD.status<>'failed'
BEGIN SELECT RAISE(ABORT,'only failed work may be replaced'); END;
CREATE TRIGGER work_replacement_insert_guard BEFORE INSERT ON work
WHEN json_type(NEW.scheduling_meta,'$.replacedBy') IS NOT NULL
BEGIN SELECT RAISE(ABORT,'replacement history must originate from failed work'); END;
CREATE TRIGGER work_replaced_stays_terminal BEFORE UPDATE OF status ON work
WHEN json_type(OLD.scheduling_meta,'$.replacedBy') IS NOT NULL AND NEW.status<>'failed'
BEGIN SELECT RAISE(ABORT,'replaced work remains failed'); END;
COMMIT;
PRAGMA user_version=27;
PRAGMA foreign_keys=ON;
