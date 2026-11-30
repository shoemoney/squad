//! Clear conversational data in foreign-key order, retaining billing and monotonic counters.
use crate::Result;
#[derive(Debug, Clone, Copy)]
pub struct Defaults {
    pub rounds: u8,
    pub grill_rounds: u8,
    pub census_passes: u8,
    pub negotiate_rounds: u8,
    pub readback_rounds: u8,
    pub debug_rounds: u8,
    pub tune_generations: u8,
    pub prd_human_review: u8,
}
impl Default for Defaults {
    fn default() -> Self {
        let vars = squad_protocol::parser::RoomVariables::default();
        Self {
            rounds: vars.rounds,
            grill_rounds: vars.grill_rounds,
            census_passes: vars.census_passes,
            negotiate_rounds: vars.negotiate_rounds,
            readback_rounds: vars.readback_rounds,
            debug_rounds: vars.debug_rounds,
            tune_generations: vars.tune_generations,
            prd_human_review: vars.prd_human_review,
        }
    }
}
impl From<&squad_protocol::config::RoomDefaults> for Defaults {
    fn from(defaults: &squad_protocol::config::RoomDefaults) -> Self {
        Self {
            rounds: defaults.rounds,
            grill_rounds: defaults.grill_rounds,
            census_passes: defaults.census_passes,
            negotiate_rounds: defaults.negotiate_rounds,
            readback_rounds: defaults.readback_rounds,
            debug_rounds: defaults.debug_rounds,
            tune_generations: defaults.tune_generations,
            prd_human_review: defaults.prd_human_review,
        }
    }
}
pub fn content(db: &rusqlite::Transaction<'_>) -> Result<()> {
    content_with_defaults(db, Defaults::default())
}
pub fn content_with_defaults(db: &rusqlite::Transaction<'_>, defaults: Defaults) -> Result<()> {
    let vars = squad_protocol::parser::RoomVariables {
        rounds: defaults.rounds,
        grill_rounds: defaults.grill_rounds,
        census_passes: defaults.census_passes,
        negotiate_rounds: defaults.negotiate_rounds,
        readback_rounds: defaults.readback_rounds,
        debug_rounds: defaults.debug_rounds,
        tune_generations: defaults.tune_generations,
        prd_human_review: defaults.prd_human_review,
    };
    if squad_protocol::parser::VARIABLE_INVENTORY
        .iter()
        .any(|v| !(v.min..=v.max).contains(&v.name.value(&vars)))
    {
        return Err(crate::error::invalid("Invalid room variable defaults"));
    }
    // Fence first, even though obsolete work will be removed in this transaction.
    db.execute_batch("UPDATE room_meta SET epoch=epoch+1; UPDATE work SET status='cancelled',runnable=0,lease_fence=lease_fence+1,lease_owner=NULL,lease_until=NULL WHERE status IN ('queued','running');")?;
    db.execute_batch("UPDATE spend_daily SET reserved_micros=reserved_micros-COALESCE((SELECT SUM(amount_micros) FROM reservations WHERE reservations.day=spend_daily.day AND attempt IS NULL AND unresolved=0),0); DELETE FROM reservations WHERE attempt IS NULL AND unresolved=0;")?;
    db.execute_batch("DELETE FROM room_questions; DELETE FROM mode_repairs; DELETE FROM contest_artifacts; DELETE FROM contest_human_steps; DELETE FROM probe_roles; DELETE FROM grill_turns; DELETE FROM grill_plans; DELETE FROM survey_votes; DELETE FROM survey_claims; DELETE FROM survey_sources; DELETE FROM crosscheck_audit_samples; DELETE FROM crosscheck_cells; DELETE FROM census_work_inputs; DELETE FROM census_finders; DELETE FROM census_passes; DELETE FROM census_runs; DELETE FROM tournament_results; DELETE FROM tournament_rounds; DELETE FROM tournament_labels; DELETE FROM deferred_history; DELETE FROM superseded; DELETE FROM round_scores; DELETE FROM judge_repairs; DELETE FROM mode_artifacts; DELETE FROM contest_assignments; DELETE FROM contest_answers; DELETE FROM contest_picks; DELETE FROM work; DELETE FROM contest_steps; DELETE FROM contest_private_maps; DELETE FROM case_events; DELETE FROM cases; DELETE FROM contest_events; DELETE FROM contests; DELETE FROM history; DELETE FROM receipts; DELETE FROM scores; UPDATE vars SET updated_seq=NULL; DELETE FROM events; UPDATE room_meta SET replay_floor=next_event_seq;")?;
    for spec in squad_protocol::parser::VARIABLE_INVENTORY {
        let name = spec.name.as_str();
        let value = spec.name.value(&vars);
        db.execute(
            "UPDATE vars SET value=? WHERE name=?",
            rusqlite::params![value, name],
        )?;
    }
    Ok(())
}
