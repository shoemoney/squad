use squad_protocol::{parser::*, *};
fn ctx() -> ParseContext {
    ParseContext {
        roster: ["alpha", "beta", "gamma"]
            .map(|n| n.parse().unwrap())
            .to_vec(),
        ..Default::default()
    }
}
#[test]
fn grammar_defaults_bounds_and_markdown() {
    for rounds in [1, 3, 5] {
        let ParsedInput::NegativeNancy{rounds:r,source,scope,author,..}=parse(&format!("@all $negative_nancy --rounds {rounds} --author beta ## Release\n\n- Step one\n- Step two -- capacity"),&Default::default(),&ctx()).unwrap()else{panic!()};
        assert_eq!(r, rounds);
        assert_eq!(author.unwrap().as_str(), "beta");
        assert_eq!(scope.as_deref(), Some("capacity"));
        assert_eq!(
            source,
            PlanSource::Pasted {
                text: "## Release\n\n- Step one\n- Step two".into()
            }
        );
    }
    for value in ["0", "6", "nope", ""] {
        assert!(
            parse(
                &format!("@all $negative_nancy plan --rounds {value}"),
                &Default::default(),
                &ctx()
            )
            .is_err()
        );
    }
    let ParsedInput::NegativeNancy { rounds, .. } =
        parse("@all $negative_nancy plan.md", &Default::default(), &ctx()).unwrap()
    else {
        panic!()
    };
    assert_eq!(rounds, 3);
    let ParsedInput::NegativeNancy { source, author, .. } = parse(
        "@beta $negative_nancy New plan",
        &Default::default(),
        &ctx(),
    )
    .unwrap() else {
        panic!()
    };
    assert_eq!(author.unwrap().as_str(), "beta");
    assert_eq!(
        source,
        PlanSource::Pasted {
            text: "New plan".into()
        }
    );
}
#[test]
fn output_schemas_include_nullable_reminder_and_duplicate_labels() {
    let a = negative_nancy::output_schema(&WorkKind::NegativeNancyAttack).unwrap();
    assert!(a.to_string().contains("offTask"));
    assert!(a.to_string().contains("duplicateOf"));
    assert_eq!(
        WorkKind::NegativeNancyRevision.new_mode_visible_tokens(),
        Some(constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS)
    );
    assert!(!WorkKind::NegativeNancyRevision.new_mode_judge());
}

#[test]
fn fenced_plan_options_are_literal_and_external_options_still_work() {
    let plan = "```text\nRun --rounds 99 and --author beta.\n-- literal focus in the plan\n```";
    let raw = format!("@all $negative_nancy --rounds 1\n{plan}\n--\nexternal focus");
    let ParsedInput::NegativeNancy {
        rounds,
        author,
        scope,
        source,
        ..
    } = parse(&raw, &Default::default(), &ctx()).unwrap()
    else {
        panic!()
    };
    assert_eq!(rounds, 1);
    assert!(author.is_none());
    assert_eq!(scope.as_deref(), Some("external focus"));
    assert_eq!(source, PlanSource::Pasted { text: plan.into() });
}

#[test]
fn plain_alias_uses_the_same_mode_and_options() {
    for (suffix, expected_rounds) in [
        ("plan.md", 3),
        ("--rounds 1 --author beta plan -- capacity", 1),
        ("plan --rounds 5", 5),
    ] {
        for spelling in ["negative_nancy", "why_it_fails"] {
            let ParsedInput::NegativeNancy { rounds, source, .. } = parse(
                &format!("@all ${spelling} {suffix}"),
                &Default::default(),
                &ctx(),
            )
            .unwrap() else {
                panic!("alias must use the same mode")
            };
            assert_eq!(rounds, expected_rounds);
            assert!(matches!(source, PlanSource::Pasted { .. }));
        }
    }
    for rounds in [0, 6] {
        assert!(
            parse(
                &format!("@all $why_it_fails plan --rounds {rounds}"),
                &Default::default(),
                &ctx()
            )
            .is_err()
        );
    }
    let help = command_help();
    assert!(help.contains("$why_it_fails"));
    assert!(help.contains(negative_nancy::DESCRIPTION));
}
