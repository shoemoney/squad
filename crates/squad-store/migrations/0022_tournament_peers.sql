-- Entrants still have one answer slot per execution. Peer voters and a
-- possible fallback judge each have a separate, capability-scoped case.
DROP INDEX tournament_work_slot;
CREATE UNIQUE INDEX tournament_work_slot
    ON work(contest_id,round,replay,target)
    WHERE kind='reply' AND round IS NOT NULL AND debate_id IS NULL;
CREATE UNIQUE INDEX tournament_jury_case_slot
    ON work(contest_id,round,replay,case_id) WHERE kind='judge.tournament';
