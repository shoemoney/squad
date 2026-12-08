-- Failed judge calls remain billable history. An explicit replacement releases
-- their unique slot; one current or completed work item still owns each slot.
DROP INDEX work_round_judge_idx;
CREATE UNIQUE INDEX work_round_judge_idx ON work(debate_id,round)
WHERE kind='judge.round' AND json_type(scheduling_meta,'$.replacedBy') IS NULL;
DROP INDEX tournament_jury_case_slot;
CREATE UNIQUE INDEX tournament_jury_case_slot ON work(contest_id,round,replay,case_id)
WHERE kind='judge.tournament' AND json_type(scheduling_meta,'$.replacedBy') IS NULL;
DROP TRIGGER tournament_judge_round_slot;
DROP TRIGGER tournament_judge_round_slot_update;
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
DROP TRIGGER IF EXISTS work_replacement_requires_failure;
CREATE TRIGGER work_replacement_requires_failure BEFORE UPDATE OF scheduling_meta ON work
WHEN json_type(OLD.scheduling_meta,'$.replacedBy') IS NULL AND json_type(NEW.scheduling_meta,'$.replacedBy') IS NOT NULL AND OLD.status<>'failed'
BEGIN SELECT RAISE(ABORT,'only failed work may be replaced'); END;
DROP TRIGGER IF EXISTS work_replacement_insert_guard;
CREATE TRIGGER work_replacement_insert_guard BEFORE INSERT ON work
WHEN json_type(NEW.scheduling_meta,'$.replacedBy') IS NOT NULL
BEGIN SELECT RAISE(ABORT,'replacement history must originate from failed work'); END;
DROP TRIGGER IF EXISTS work_replaced_stays_terminal;
CREATE TRIGGER work_replaced_stays_terminal BEFORE UPDATE OF status ON work
WHEN json_type(OLD.scheduling_meta,'$.replacedBy') IS NOT NULL AND NEW.status<>'failed'
BEGIN SELECT RAISE(ABORT,'replaced work remains failed'); END;
