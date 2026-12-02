-- Work table from integration/v0.8.0 source 41276b3e (schema 24).
CREATE TABLE "work" (
    work_id TEXT PRIMARY KEY,
    kind TEXT NOT NULL CHECK (kind IN ('reply', 'debate.turn', 'judge', 'judge.round', 'probe.explain', 'bass_ackwards_prd.done', 'bass_ackwards_prd.tree', 'bass_ackwards_prd.review', 'bass_ackwards_prd.must_have', 'tune.cases', 'tune.execute', 'tune.mutate', 'forge.draft', 'forge.rank', 'forge.fuse', 'forecast.estimate', 'forecast.revise', 'decide.options', 'decide.criteria', 'decide.score', 'negotiate.map', 'negotiate.package', 'negotiate.move', 'negotiate.counter', 'blow_it_up.attack', 'blow_it_up.challenge', 'readback.interpret', 'debug.hypothesize', 'debug.test', 'trace.extract', 'trace.verify', 'rank.compare', 'probe.check', 'probe.predict', 'probe.report', 'bass_ackwards_prd.freeze', 'bass_ackwards_prd.merge', 'bass_ackwards_prd.revise', 'bass_ackwards_prd.finalize', 'bass_ackwards_prd.apply', 'tune.freeze', 'tune.execute', 'tune.score', 'forge.judge', 'forecast.frame', 'forecast.cruxes', 'decide.shortlist', 'decide.freeze', 'decide.explain', 'negotiate.brief', 'negotiate.playbook', 'blow_it_up.rule', 'readback.diff', 'readback.rewrite', 'debug.merge', 'debug.select', 'debug.report', 'trace.merge', 'trace.assemble', 'rank.explain', 'grill.question', 'grill.answer', 'grill.rebuild', 'survey.extract', 'survey.vote', 'survey.revote', 'survey.report', 'crosscheck.inventory', 'crosscheck.cell', 'crosscheck.audit', 'crosscheck.goal', 'crosscheck.normalize', 'crosscheck.rule', 'judge.tournament', 'census.hunt', 'census.rate', 'census.merge', 'census.final')),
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
    CHECK (kind NOT IN ('forge.draft', 'forge.rank', 'forge.fuse', 'forge.judge', 'forecast.frame', 'forecast.estimate', 'forecast.revise', 'forecast.cruxes', 'decide.options', 'decide.shortlist', 'decide.criteria', 'decide.freeze', 'decide.score', 'decide.explain', 'negotiate.map', 'negotiate.brief', 'negotiate.package', 'negotiate.move', 'negotiate.counter', 'negotiate.playbook', 'blow_it_up.attack', 'blow_it_up.challenge', 'blow_it_up.rule', 'readback.interpret', 'readback.diff', 'readback.rewrite', 'debug.hypothesize', 'debug.merge', 'debug.test', 'debug.select', 'debug.report', 'trace.extract', 'trace.merge', 'trace.verify', 'trace.assemble', 'rank.compare', 'rank.explain') OR (contest_id IS NOT NULL AND step_id IS NOT NULL AND debate_id IS NULL AND in_reply_to_message_id IS NULL)),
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
        OR (kind IN ('reply', 'debate.turn', 'probe.explain', 'bass_ackwards_prd.done', 'bass_ackwards_prd.tree', 'bass_ackwards_prd.review', 'bass_ackwards_prd.must_have', 'tune.cases', 'tune.execute', 'tune.mutate', 'forge.draft', 'forge.rank', 'forge.fuse', 'forecast.estimate', 'forecast.revise', 'decide.options', 'decide.criteria', 'decide.score', 'negotiate.map', 'negotiate.package', 'negotiate.move', 'negotiate.counter', 'blow_it_up.attack', 'blow_it_up.challenge', 'readback.interpret', 'debug.hypothesize', 'debug.test', 'trace.extract', 'trace.verify', 'rank.compare', 'probe.check', 'probe.predict', 'grill.question', 'grill.answer', 'grill.rebuild', 'survey.vote', 'survey.revote', 'crosscheck.inventory', 'crosscheck.cell', 'crosscheck.audit', 'census.hunt', 'census.rate') AND target <> 'judge'
            AND case_id IS NULL AND (
                context_id = target
                OR (kind='reply' AND contest_id IS NULL AND step_id IS NULL
                    AND context_id='followup:' || trigger_event_id || ':' || target)
                OR (kind IN ('reply','debate.turn') AND contest_id IS NOT NULL AND step_id IS NULL
                    AND context_id='contest:' || contest_id || ':followup:' || target)
                OR (kind IN ('reply', 'probe.explain', 'bass_ackwards_prd.done', 'bass_ackwards_prd.tree', 'bass_ackwards_prd.review', 'bass_ackwards_prd.must_have', 'tune.cases', 'tune.execute', 'tune.mutate', 'forge.draft', 'forge.rank', 'forge.fuse', 'forecast.estimate', 'forecast.revise', 'decide.options', 'decide.criteria', 'decide.score', 'negotiate.map', 'negotiate.package', 'negotiate.move', 'negotiate.counter', 'blow_it_up.attack', 'blow_it_up.challenge', 'readback.interpret', 'debug.hypothesize', 'debug.test', 'trace.extract', 'trace.verify', 'rank.compare', 'probe.check', 'probe.predict', 'grill.question', 'grill.answer', 'grill.rebuild', 'survey.vote', 'survey.revote', 'crosscheck.inventory', 'crosscheck.cell', 'crosscheck.audit', 'census.hunt', 'census.rate') AND contest_id IS NOT NULL AND step_id IS NOT NULL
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
