//! M1.P4.L4.T1 (+ M1.P3.L4.T11): competing claims, persistent pending picks,
//! rejected picks keeping state, ordinary routing while pending, and
//! `pick_cancelled` retention, all against the real store and router.
use squad_core::router::Router;
use squad_protocol::*;
use squad_store::Store;
#[path = "support/mode_starts.rs"]
mod mode_starts;

fn nick(s: &str) -> MemberNick {
    MemberNick::new(s).unwrap()
}

fn fixture() -> (Store, Router) {
    fixture_with_members(&["alice", "bob", "carol"])
}

fn fixture_with_members(names: &[&str]) -> (Store, Router) {
    let store = Store::open(":memory:").unwrap();
    store.call(|db| {
        db.execute("INSERT INTO catalog VALUES ('test/model',131072,65536,'{\"prompt\":\"0\",\"completion\":\"0\"}','[]','2026-11-25T00:00:00Z')", [])?;
        Ok(())
    }).unwrap();
    let roster = names.iter().map(|name| nick(name)).collect();
    let bindings = names
        .iter()
        .copied()
        .chain(std::iter::once("judge"))
        .map(|n| {
            (
                n.into(),
                ExecutorBinding {
                    model: Text::new("test/model").unwrap(),
                    effort: ReasoningEffort::Low,
                },
            )
        })
        .collect();
    let router = Router::new(store.clone(), roster, bindings, 20_000_000).unwrap();
    (store, router)
}

fn scalar(store: &Store, sql: &'static str) -> i64 {
    store
        .call(move |db| Ok(db.query_row(sql, [], |r| r.get(0))?))
        .unwrap()
}

#[test]
fn nineteen_kinds_share_exactly_one_active_claim() {
    let (store, _) = fixture();
    store.call(|db|{
  let kinds=["debate","tournament","grill","census","crosscheck","survey","probe","forge","forecast","decide","negotiate","blow_it_up","readback","debug","trace","rank","tune","bass_ackwards_prd","negative_nancy"];
  for first in kinds {
   db.execute("DELETE FROM contests",[])?;
   db.execute("INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active) VALUES('first',?,1,1,'{}',1)",[first])?;
   for second in kinds {assert!(db.execute("INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active) VALUES('second',?,1,1,'{}',1)",[second]).is_err(),"{first} and {second}");}
  }Ok(())
 }).unwrap();
}

/// A start parsed while the room was idle must still lose to a claim taken after it was
/// parsed: the router, not just the parser, enforces the single active claim.
#[test]
fn a_start_parsed_before_another_claim_is_refused_by_the_router_for_every_new_kind() {
    let starts = mode_starts::STARTS;
    let meta = parser::SubmissionMeta::default();
    for (first_kind, first) in starts {
        for (second_kind, second) in starts {
            let dir = tempfile::tempdir().unwrap();
            let (store, mut router) = mode_starts::room(dir.path());
            let idle = router.parse_context().unwrap();
            let stale = parse(second, &meta, &idle).unwrap();
            let winner = parse(first, &meta, &idle).unwrap();
            let outcome = router
                .process(
                    Request::from_parsed_with_context(EventId::new(), winner, &meta, &idle, false)
                        .unwrap(),
                    None,
                )
                .unwrap();
            assert!(
                matches!(outcome.result, RequestResult::Accepted { .. }),
                "{first_kind}: {:?}",
                outcome.result
            );
            assert_eq!(
                scalar(&store, "SELECT COUNT(*) FROM contests WHERE active=1"),
                1,
                "{first_kind} did not take the claim"
            );
            let work_before = scalar(&store, "SELECT COUNT(*) FROM work");
            let refused = router.process(
                Request::from_parsed_with_context(EventId::new(), stale, &meta, &idle, false)
                    .unwrap(),
                None,
            );
            let code = match refused {
                Ok(out) => match out.result {
                    RequestResult::Rejected { error, .. } => error.code,
                    other => panic!("{second_kind} admitted behind {first_kind}: {other:?}"),
                },
                Err(
                    squad_store::StoreError::Domain(code, _)
                    | squad_store::StoreError::DomainOwned(code, _),
                ) => code,
                Err(other) => panic!("{other:?}"),
            };
            assert!(
                matches!(code, ErrorCode::DEBATE_BUSY | ErrorCode::CONTEST_BUSY),
                "{second_kind} behind {first_kind}: {code:?}"
            );
            assert_eq!(
                scalar(&store, "SELECT COUNT(*) FROM contests WHERE active=1"),
                1
            );
            assert_eq!(scalar(&store, "SELECT COUNT(*) FROM contests"), 1);
            assert_eq!(scalar(&store, "SELECT COUNT(*) FROM work"), work_before);
        }
    }
}
