use squad_core::export::result::{self, ResultMeta};
use squad_protocol::{ContestId, ContestKind};
use squad_tui::{
    app::App, fx::TerminalCaps, now_what::ResultPlan, save::SavedResult, session::LifecycleStatus,
};

fn check(name: &str, kind: ContestKind) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../squad-core/tests/fixtures/results");
    for state in ["healthy", "failed"] {
        let export = std::fs::read_to_string(root.join(format!("{name}.{state}.md"))).unwrap();
        let meta: ResultMeta = serde_json::from_str(
            &std::fs::read_to_string(root.join(format!("{name}.{state}.json"))).unwrap(),
        )
        .unwrap();
        let markdown = result::render(&export, kind, &meta);
        let expected = result::outcome_summary(&markdown).unwrap();
        // Preserve the complete outcome facts; document-relative navigation is
        // separately required to name the local reader on this menu.
        let expected = expected
            .strip_suffix(" Read the result and its supporting evidence below.")
            .unwrap_or(&expected);
        let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
        app.now_what.result = Some(ResultPlan {
            repeat: None,
            chain: None,
            id: ContestId::new(),
            kind,
            question: meta.topic.clone(),
            rematch_prompt: meta.topic,
            rematch_command: None,
            plan: Some("Accepted output".into()),
            action: None,
            champion: None,
            members: meta.members,
            saved: Some(SavedResult {
                path: "result.md".into(),
                markdown,
                acknowledgement: "Saved".into(),
            }),
            root: None,
            findings: None,
            status: LifecycleStatus::Complete,
            error: None,
            can_save: true,
        });
        app.rebuild_now_what();
        let title = app.now_what.menu.as_ref().unwrap().title.join(" ");
        assert!(
            title.contains(expected),
            "{name}/{state}: {title}\nexpected {expected}"
        );
        assert!(
            title.contains(if kind == ContestKind::BassAckwardsPrd {
                "Choose Read the PRD to review structure checks."
            } else {
                "Choose Read the result to review the result and supporting evidence."
            }),
            "{name}/{state}: {title}"
        );
        assert!(
            !title.contains("0 findings remain"),
            "{name}/{state}: {title}"
        );
    }
}
macro_rules! mode {
    ($name:ident, $kind:ident) => {
        #[test]
        fn $name() {
            check(stringify!($name), ContestKind::$kind);
        }
    };
}
mode!(survey, Survey);
mode!(debate, Debate);
mode!(tournament, Tournament);
mode!(grill, Grill);
mode!(census, Census);
mode!(crosscheck, Crosscheck);
mode!(probe, Probe);
mode!(forge, Forge);
mode!(forecast, Forecast);
mode!(decide, Decide);
mode!(negotiate, Negotiate);
mode!(blow_it_up, BlowItUp);
mode!(negative_nancy, NegativeNancy);
mode!(rank, Rank);
mode!(readback, Readback);
mode!(debug, Debugging);
mode!(trace, Trace);
mode!(tune, Tune);
mode!(bass_ackwards_prd, BassAckwardsPrd);
