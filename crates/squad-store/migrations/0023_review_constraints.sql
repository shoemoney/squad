-- Peer cases can share a round; ordinary judge mode still has exactly one
-- judge execution per round/replay. Include updates so identity cannot drift.
CREATE TRIGGER tournament_judge_round_slot BEFORE INSERT ON work
WHEN NEW.kind='judge.tournament'
 AND NOT EXISTS (SELECT 1 FROM contest_private_maps WHERE contest_id=NEW.contest_id AND scope_key='tournament.setup' AND json_extract(map_json,'$.jury')='peers')
 AND EXISTS (SELECT 1 FROM work WHERE kind='judge.tournament' AND contest_id=NEW.contest_id AND round=NEW.round AND replay=NEW.replay)
BEGIN SELECT RAISE(ABORT,'duplicate tournament judge round'); END;
CREATE TRIGGER tournament_judge_round_slot_update BEFORE UPDATE OF kind,contest_id,round,replay ON work
WHEN NEW.kind='judge.tournament'
 AND NOT EXISTS (SELECT 1 FROM contest_private_maps WHERE contest_id=NEW.contest_id AND scope_key='tournament.setup' AND json_extract(map_json,'$.jury')='peers')
 AND EXISTS (SELECT 1 FROM work WHERE work_id<>NEW.work_id AND kind='judge.tournament' AND contest_id=NEW.contest_id AND round=NEW.round AND replay=NEW.replay)
BEGIN SELECT RAISE(ABORT,'duplicate tournament judge round'); END;
CREATE INDEX question_reply_trigger ON events(json_extract(payload,'$.triggerEventId'),seq) WHERE kind='message.final';
