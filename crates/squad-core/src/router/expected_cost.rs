//! Expected tournament costs are forecasts; dispatch reservations remain hard bounds.
use super::bounds::{Step, reasoning_budget};
use rusqlite::Connection;
use squad_protocol::*;
use squad_store::{Result, StoreError, accounting::CatalogPrices};
use std::collections::BTreeMap;

/// Price the actual roster, with equal survival probability before judging.
/// First attempts only. Three prior observations keep a single short answer
/// from erasing the cold estimate. Historical tokens are repriced at today's catalog.
pub fn expected(
    db: &Connection,
    bindings: &BTreeMap<String, ExecutorBinding>,
    steps: &[Step],
) -> Result<f64> {
    let mut total = 0.;
    for step in steps {
        // Native stages have one frozen primary. Alternatives are failure
        // recovery, not equally probable first callers. Tournament survivor
        // alternatives retain the existing weighted forecast.
        let targets: Vec<_> = if step.kind.new_mode_kind().is_some() {
            vec![&step.target]
        } else {
            std::iter::once(&step.target)
                .chain(&step.alternatives)
                .collect()
        };
        for target in &targets {
            let binding = bindings.get(*target).ok_or(StoreError::Domain(
                ErrorCode::MODEL_UNAVAILABLE,
                "Cost forecast references an unavailable model binding",
            ))?;
            let (pricing, supported): (String, String) = db.query_row(
                "SELECT pricing_json,supported_params_json FROM catalog WHERE slug=?",
                [binding.model.as_str()],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?;
            let supported: Vec<String> = serde_json::from_str(&supported)?;
            let prices = CatalogPrices::for_model(
                binding.model.as_str(),
                &serde_json::from_str(&pricing)?,
                &supported,
            )?;
            // Byte-based safety bounds are deliberately not presented as token forecasts.
            let cold_input = step
                .template
                .saturating_add(step.schema)
                .saturating_add(step.data)
                .saturating_add(160) as f64
                / 4.;
            let reasoning = if supported.iter().any(|s| s == "reasoning") {
                reasoning_budget(if step.kind == WorkKind::JudgeTournament {
                    constants::DEFAULT_FINAL_JUDGE_REASONING_EFFORT
                } else {
                    binding.effort
                })
            } else {
                0
            };
            let cold_output =
                u64::from(step.visible).saturating_add(u64::from(reasoning)) as f64 / 4.;
            let kind = super::bounds::kind_key(&step.kind);
            let mode = step
                .kind
                .new_mode_kind()
                .map_or("tournament", |kind| kind.as_str());
            let (n, input, output): (f64, f64, f64) = db.query_row(
                "SELECT COUNT(*),COALESCE(SUM(json_extract(usage_json,'$.inputTokens')),0),COALESCE(SUM(json_extract(usage_json,'$.outputTokens')),0) FROM (SELECT a.usage_json FROM attempts a JOIN work w ON w.work_id=a.work_id JOIN contests c ON c.contest_id=a.contest_id WHERE c.kind=? AND a.model=? AND w.kind=? AND a.attempt=1 AND a.outcome='completed' AND a.unresolved=0 AND json_type(a.usage_json,'$.inputTokens')='integer' AND json_type(a.usage_json,'$.outputTokens')='integer' ORDER BY a.started_at DESC LIMIT 32)",
                rusqlite::params![mode,binding.model.as_str(), kind],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )?;
            let input = token_estimate(((3. * cold_input + input) / (3. + n)).ceil())?;
            let output = token_estimate(((3. * cold_output + output) / (3. + n)).ceil())?;
            total += f64::from(step.calls) / targets.len() as f64 * prices.cost(input, output);
        }
    }
    if !total.is_finite() || total < 0.0 {
        return Err(invalid_forecast());
    }
    Ok(total)
}
fn invalid_forecast() -> StoreError {
    StoreError::Domain(
        ErrorCode::COST_UNKNOWN,
        "Cost forecast contains invalid or overflowing token samples",
    )
}
fn token_estimate(value: f64) -> Result<u64> {
    // u64::MAX rounds up in f64. Equality is already outside the safe cast range.
    if !value.is_finite() || value < 0.0 || value >= u64::MAX as f64 {
        return Err(invalid_forecast());
    }
    Ok(value as u64)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> (Connection, BTreeMap<String, ExecutorBinding>, Vec<Step>) {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE catalog(slug TEXT,context_length INTEGER,pricing_json TEXT,supported_params_json TEXT,max_output INTEGER); CREATE TABLE contests(contest_id TEXT,kind TEXT); CREATE TABLE work(work_id TEXT,kind TEXT); CREATE TABLE attempts(work_id TEXT,contest_id TEXT,model TEXT,attempt INTEGER,outcome TEXT,unresolved INTEGER,usage_json TEXT,started_at TEXT); INSERT INTO catalog VALUES ('fixture/model',1000000,'{\"prompt\":\"0.000001\",\"completion\":\"0.000002\"}','[]',NULL); INSERT INTO contests VALUES ('contest','tournament'); INSERT INTO work VALUES ('work','reply');").unwrap();
        let bindings = BTreeMap::from([(
            "a".into(),
            ExecutorBinding {
                model: "fixture/model".parse().unwrap(),
                effort: ReasoningEffort::Low,
            },
        )]);
        let steps = vec![Step {
            repair_extra: Some(2048),
            kind: WorkKind::Reply,
            target: "a".into(),
            alternatives: vec![],
            template: 128,
            schema: 0,
            data: 128,
            visible: 100,
            calls: 1,
            attempts: 4,
        }];
        (db, bindings, steps)
    }
    #[test]
    fn missing_bindings_and_hostile_samples_return_errors() {
        let (db, bindings, mut steps) = fixture();
        steps[0].target = "missing".into();
        assert!(
            expected(&db, &bindings, &steps)
                .unwrap_err()
                .to_string()
                .contains("unavailable model binding")
        );
        steps[0].target = "a".into();
        steps[0].data = u64::MAX;
        steps[0].schema = u64::MAX;
        steps[0].template = u64::MAX;
        assert!(expected(&db, &bindings, &steps).unwrap().is_finite());
        for bad in [f64::NAN, f64::INFINITY, -1.0, u64::MAX as f64] {
            assert!(
                token_estimate(bad)
                    .unwrap_err()
                    .to_string()
                    .contains("token samples")
            );
        }
        assert_eq!(token_estimate(0.0).unwrap(), 0);
        assert_eq!(token_estimate(1.0).unwrap(), 1);
    }

    #[test]
    fn calibrates_recent_successful_same_model_calls_without_changing_safety_bounds() {
        let (db, bindings, steps) = fixture();
        let cold = expected(&db, &bindings, &steps).unwrap();
        let bounds = super::super::bounds::price(&db, &bindings, &steps).unwrap();
        assert!((cold - 0.000154).abs() < 1e-12);
        for n in 0..40 {
            db.execute("INSERT INTO attempts VALUES ('work','contest','fixture/model',1,'completed',0,'{\"inputTokens\":12,\"outputTokens\":8}',?)",[n.to_string()]).unwrap();
        }
        // The last 32 observations plus three cold priors: ceil(696/35)=20
        // input and ceil(331/35)=10 output, priced at $1/$2 per million.
        assert!((expected(&db, &bindings, &steps).unwrap() - 0.000040).abs() < 1e-12);
        db.execute_batch("INSERT INTO attempts VALUES ('work','contest','fixture/model',1,'failed',0,'{\"inputTokens\":999999,\"outputTokens\":999999}','z'); INSERT INTO attempts VALUES ('work','contest','fixture/model',2,'completed',0,'{\"inputTokens\":999999,\"outputTokens\":999999}','z'); INSERT INTO attempts VALUES ('work','contest','other/model',1,'completed',0,'{\"inputTokens\":999999,\"outputTokens\":999999}','z');").unwrap();
        assert!((expected(&db, &bindings, &steps).unwrap() - 0.000040).abs() < 1e-12);
        assert_eq!(
            super::super::bounds::price(&db, &bindings, &steps)
                .unwrap()
                .reserved_micros,
            bounds.reserved_micros
        );
    }
    #[test]
    fn roster_weighting_prices_each_member_instead_of_multiplying_the_dearest() {
        let (db, mut bindings, mut steps) = fixture();
        db.execute("INSERT INTO catalog VALUES ('fixture/expensive',1000000,'{\"prompt\":\"0.00001\",\"completion\":\"0.00002\"}','[]',NULL)",[]).unwrap();
        bindings.insert(
            "b".into(),
            ExecutorBinding {
                model: "fixture/expensive".parse().unwrap(),
                effort: ReasoningEffort::Low,
            },
        );
        steps[0].alternatives.push("b".into());
        steps[0].calls = 2;
        assert!((expected(&db, &bindings, &steps).unwrap() - 0.001694).abs() < 1e-12);
    }
    #[test]
    fn tournament_judge_forecast_and_upper_bound_keep_fixed_high_effort() {
        let (db, mut bindings, mut steps) = fixture();
        db.execute(
            "UPDATE catalog SET supported_params_json='[\"reasoning\"]'",
            [],
        )
        .unwrap();
        bindings.insert("judge".into(), bindings["a"].clone());
        steps[0].target = "judge".into();
        steps[0].kind = WorkKind::JudgeTournament;
        steps[0].visible = constants::FINAL_JUDGE_VISIBLE_TOKENS;
        let estimate = expected(&db, &bindings, &steps).unwrap();
        assert!((estimate - 0.006248).abs() < 1e-12);
        let priced = super::super::bounds::price(&db, &bindings, &steps).unwrap();
        assert_eq!(priced.shares["judge.tournament:judge"], 43680);
        assert_eq!(
            constants::effective_effort(&WorkKind::JudgeTournament, ReasoningEffort::Low),
            ReasoningEffort::High
        );
    }
    #[test]
    fn captured_c_prd_receipts_calibrate_likely_cost_without_relaxing_dispatch_bounds() {
        let captured: serde_json::Value =
            serde_json::from_str(include_str!("../../tests/fixtures/captured-c-costs.json"))
                .unwrap();
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE catalog(slug TEXT,context_length INTEGER,pricing_json TEXT,supported_params_json TEXT,max_output INTEGER); CREATE TABLE contests(contest_id TEXT,kind TEXT); CREATE TABLE work(work_id TEXT,kind TEXT); CREATE TABLE attempts(work_id TEXT,contest_id TEXT,model TEXT,attempt INTEGER,outcome TEXT,unresolved INTEGER,usage_json TEXT,started_at TEXT); INSERT INTO contests VALUES('captured','bass_ackwards_prd');").unwrap();
        for model in captured["catalog"].as_array().unwrap() {
            db.execute(
                "INSERT INTO catalog VALUES(?,?,?,?,?)",
                rusqlite::params![
                    model["id"].as_str().unwrap(),
                    model["context"].as_i64().unwrap(),
                    model["pricing"].to_string(),
                    model["supported"].to_string(),
                    model["outputLimit"].as_i64().unwrap()
                ],
            )
            .unwrap();
        }
        let bindings: BTreeMap<String, ExecutorBinding> =
            serde_json::from_value(captured["bindings"].clone()).unwrap();
        let setup = squad_protocol::bass_ackwards_prd::BassAckwardsPrdSetup {
            contest_id: ContestId::new(),
            end_result: captured["goal"].as_str().unwrap().into(),
            today: None,
            participants: serde_json::from_value(captured["participants"].clone()).unwrap(),
            human_review: false,
            rotation: vec![],
            models: bindings.clone(),
            prompt_refs: Default::default(),
            room_words: 500,
            plan_words: 1200,
            prd_words: 2400,
            data_dir: ".".into(),
            redaction_tokens: vec![],
        };
        let pack = crate::prompts::PromptPack::from_override_dir(None).unwrap();
        let steps = super::super::bass_ackwards_prd::steps(&setup, &pack).unwrap();
        let hard_before = super::super::bounds::price(&db, &bindings, &steps)
            .unwrap()
            .reserved_micros;
        let cold = expected(&db, &bindings, &steps).unwrap();
        for (index, attempt) in captured["attempts"].as_array().unwrap().iter().enumerate() {
            let work = format!("receipt-{index}");
            db.execute(
                "INSERT INTO work VALUES(?,?)",
                rusqlite::params![work, attempt["kind"].as_str().unwrap()],
            )
            .unwrap();
            db.execute(
                "INSERT INTO attempts VALUES(?,'captured',?,?,?,?,?,?)",
                rusqlite::params![
                    work,
                    attempt["model"].as_str().unwrap(),
                    attempt["attempt"].as_i64().unwrap(),
                    attempt["outcome"].as_str().unwrap(),
                    0,
                    attempt["usage"].to_string(),
                    format!("2026-12-03T17:{index:02}:00Z")
                ],
            )
            .unwrap();
        }
        let observed = expected(&db, &bindings, &steps).unwrap();
        assert!(
            observed < cold,
            "native stage first-attempt receipts must inform likely cost instead of being ignored: cold={cold}, observed={observed}"
        );
        assert!(observed < captured["quoted"]["remainingUsd"].as_f64().unwrap());
        assert_eq!(
            super::super::bounds::price(&db, &bindings, &steps)
                .unwrap()
                .reserved_micros,
            hard_before,
            "empirical estimates must never weaken a dispatch ceiling"
        );
    }
}
