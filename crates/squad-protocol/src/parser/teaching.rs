use super::*;

/// Stable Levenshtein ranking: ties retain inventory/roster order.
pub fn nearest<'a>(query: &str, names: &[&'a str]) -> &'a str {
    names
        .iter()
        .copied()
        .min_by_key(|name| distance(&query.to_lowercase(), &name.to_lowercase()))
        .unwrap_or("help")
}
// row has b.chars().count() + 1 entries, matching the inner enumerate range.
// Distances are at most max(a.chars().count(), b.chars().count()); adding one
// stays within usize because each string allocation is bounded by isize::MAX.
fn distance(a: &str, b: &str) -> usize {
    let mut row: Vec<usize> = (0..=b.chars().count()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut previous = row[0];
        row[0] = i + 1;
        for (j, y) in b.chars().enumerate() {
            let old = row[j + 1];
            row[j + 1] = (row[j] + 1)
                .min(old + 1)
                .min(previous + usize::from(x != y));
            previous = old;
        }
    }
    row.last().copied().unwrap_or(0)
}
pub(super) fn recipient_error(name: &str, span: Span, roster: &[crate::Nick]) -> ParseError {
    let mut names: Vec<_> = roster.iter().map(|n| n.as_str()).collect();
    names.sort_by_key(|n| distance(&name.to_lowercase(), &n.to_lowercase()));
    let first = names.first().copied().unwrap_or("all");
    ParseError {
        code: crate::ErrorCode::UNKNOWN_RECIPIENT,
        span,
        message: format!(
            "Unknown recipient; live roster: {}.\nTry: @{first} Hello",
            names
                .iter()
                .map(|n| format!("@{n}"))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}
#[allow(clippy::unwrap_used)] // Names are generated from the same static Verb inventory used by from_name.
pub fn export_scopes() -> Vec<&'static str> {
    std::iter::once("room")
        .chain(Verb::NAMES.iter().copied().filter(|name| {
            let verb = Verb::from_name(name).unwrap();
            *name != "why_it_fails"
                && !verb.reserved()
                && verb.new_mode_kind().is_none_or(super::mode_enabled)
        }))
        .collect()
}
/// Complete command reference built from the parser/completion vocabulary.
pub fn command_help() -> String {
    let mut text =
        String::from("Commands\n@nick <message> — ask a member; @all addresses the roster\n");
    for (name, syntax) in SLASH_COMMANDS {
        text.push_str(&format!("{name} {syntax}\n"));
    }
    text.push_str("\nSettings (apply to the next contest)\n");
    for v in VARIABLE_INVENTORY {
        text.push_str(&format!(
            "{}: {}-{}, default {} — {}\n",
            v.name.as_str(),
            v.min,
            v.max,
            v.default,
            v.description
        ));
    }
    text.push_str("\nTournament: $tournament <brief> — first four available members, with participants judging and an honorary judge only if needed. Add @all for everyone or @judge for a single judge.\n");
    text.push_str("\nModes\n");
    for mode in export_scopes().into_iter().filter(|m| *m != "room") {
        if mode == "negative_nancy" {
            text.push_str(&format!(
                "@all ${mode} <plan> (alias $why_it_fails) — {}\n",
                crate::negative_nancy::DESCRIPTION
            ));
        } else {
            text.push_str(&format!("@all ${mode} <prompt>\n"));
        }
    }
    text.push_str(&format!(
        "\nExport scopes: {}\nContest IDs: copy the ID beside a contest heading in /export room.\nTry: /export debate",
        export_scopes().join(", ")
    ));
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse_fixture as parse;
    use crate::parser::parser_tests::{context, nick};

    #[test]
    fn settings_inventory_drives_discovery_defaults_and_boundaries() {
        let ctx = context();
        assert!(matches!(
            parse("/set", &ctx).unwrap(),
            ParsedInput::Slash {
                action: SlashAction::Settings,
                ..
            }
        ));
        for input in ["/set", "/set ROUNDS 2"] {
            let ast = parse(input, &ctx).unwrap();
            let request =
                crate::Request::from_parsed(crate::EventId::new(), ast, &Default::default(), false)
                    .unwrap();
            assert!(
                matches!(request, crate::Request::Configure { updates, .. } if updates.len() == usize::from(input != "/set"))
            );
        }
        let vars = RoomVariables {
            rounds: 7,
            ..Default::default()
        };
        let table = settings_table(&vars);
        assert!(table.contains("ROUNDS | 7 | 1-20 | 10 | Debate argument rounds"));
        assert_eq!(VARIABLE_INVENTORY.len(), 8);
        for v in VARIABLE_INVENTORY {
            assert_eq!(v.name.value(&RoomVariables::default()), v.default);
            assert!(table.contains(v.name.as_str()));
            assert!(table.contains(v.description));
            assert!(variable_usage().contains(v.name.as_str()));
            for n in [v.min, v.max] {
                assert!(parse(&format!("/set {} {n}", v.name.as_str()), &ctx).is_ok());
            }
            let err = parse(&format!("/set {} {}", v.name.as_str(), v.max + 1), &ctx).unwrap_err();
            assert!(
                err.message
                    .contains(&format!("from {} to {}", v.min, v.max))
            );
            assert!(err.message.contains("Try: /set"));
        }
        let error = parse("/set RONUDS 2", &ctx).unwrap_err();
        assert!(error.message.contains("did you mean ROUNDS?"));
        for v in VARIABLE_INVENTORY {
            assert!(error.message.contains(v.name.as_str()));
        }
    }

    #[test]
    fn mistakes_suggest_live_vocabulary_and_short_export_recovery() {
        let mut ctx = context();
        ctx.roster = ["alpha", "bravo", "charlie"].map(nick).to_vec();
        for input in ["@brvo Hello", "/stop @brvo", "@all -brvo Hello"] {
            let error = parse(input, &ctx).unwrap_err();
            assert_eq!(
                error.message,
                "Unknown recipient; live roster: @bravo, @alpha, @charlie.\nTry: @bravo Hello"
            );
        }
        assert_eq!(
            parse("/hlep", &ctx).unwrap_err().message,
            "Unknown command; did you mean /help? See /help.\nTry: /help"
        );
        assert_eq!(
            parse("@all $debte Why?", &ctx).unwrap_err().message,
            "Unknown mode; did you mean $debate?\nTry: @all $debate <prompt>"
        );
        let error = parse("/export debte", &ctx).unwrap_err();
        assert_eq!(
            error.message,
            "Unknown export scope; did you mean debate? See /help export.\nTry: /export debate"
        );
        assert_eq!(error.message.lines().count(), 2);
        assert!(parse("/help export", &ctx).is_ok());
        for input in ["/export debate broken", "/judge broken"] {
            assert!(
                parse(input, &ctx)
                    .unwrap_err()
                    .message
                    .contains("find IDs in /export room")
            );
        }
        let answer = parse("/answer", &ctx).unwrap_err();
        assert!(answer.message.contains("responds to human review prompts"));
        assert!(answer.message.contains("Try:"));
    }

    #[test]
    fn help_covers_every_registered_command_and_enabled_mode() {
        let help = command_help();
        for (command, _) in SLASH_COMMANDS {
            assert!(help.contains(command));
        }
        for mode in export_scopes().into_iter().filter(|m| *m != "room") {
            assert!(help.contains(&format!("${mode}")));
        }
        for v in VARIABLE_INVENTORY {
            assert!(help.contains(v.description));
        }
        assert!(help.contains("contest heading in /export room"));
    }
}
