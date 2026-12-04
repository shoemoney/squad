-- A settled estimate and an actual receipt are different evidence, but both
-- consume the same integer budget authority. Schema 28 fences older writers.
ALTER TABLE attempts ADD COLUMN settled_cost_micros INTEGER CHECK (settled_cost_micros >= 0);
UPDATE attempts
SET settled_cost_micros = COALESCE(
    reported_cost_micros,
    CASE WHEN unresolved = 0 AND estimated_cost_usd IS NOT NULL
         THEN CAST(ROUND(estimated_cost_usd * 1000000) AS INTEGER) END
);

-- A failed/replaced entrant releases the seat; malformed legacy metadata is live.
DROP INDEX tournament_work_slot;
CREATE UNIQUE INDEX tournament_work_slot ON work(contest_id,round,replay,target)
WHERE kind='reply' AND round IS NOT NULL AND debate_id IS NULL
  AND (CASE WHEN json_valid(scheduling_meta)
            THEN json_type(scheduling_meta,'$.replacedBy') ELSE NULL END) IS NULL;
