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
        let targets: Vec<_> = std::iter::once(&step.target)
            .chain(&step.alternatives)
            .collect();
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
            let (n, input, output): (f64, f64, f64) = db.query_row(
                "SELECT COUNT(*),COALESCE(SUM(json_extract(usage_json,'$.inputTokens')),0),COALESCE(SUM(json_extract(usage_json,'$.outputTokens')),0) FROM (SELECT a.usage_json FROM attempts a JOIN work w ON w.work_id=a.work_id JOIN contests c ON c.contest_id=a.contest_id WHERE c.kind='tournament' AND a.model=? AND w.kind=? AND a.attempt=1 AND a.outcome='completed' AND a.unresolved=0 AND json_type(a.usage_json,'$.inputTokens')='integer' AND json_type(a.usage_json,'$.outputTokens')='integer' ORDER BY a.started_at DESC LIMIT 32)",
                rusqlite::params![binding.model.as_str(), kind],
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
        assert_eq!(priced.shares["judge.tournament"], 43680);
        assert_eq!(
            constants::effective_effort(&WorkKind::JudgeTournament, ReasoningEffort::Low),
            ReasoningEffort::High
        );
    }
}
