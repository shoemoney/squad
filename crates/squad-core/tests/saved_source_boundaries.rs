use squad_core::export::result::{self, ResultMeta};
use squad_protocol::ContestKind;

#[test]
fn debate_json_and_failure_do_not_remove_other_accepted_source() {
    let source = "Skipped literal\r\nMissing: literal\r\nNot re-voted literal\r\nMembers without usable comparisons: literal\r\nDEGRADED · literal · forfeit  \r\n\r\n\r\n\r\n```json\r\n{\"example\":true}\r\n```\r\n";
    let raw = format!(
        "# Debate\n\n## Verdict · judge fixture/judge\n\nWinner: alpha\n\n## alpha · round 1\n\n`````markdown\n{source}`````\n\n## beta · round 1\n\n````markdown\nSECOND_ACCEPTED_SENTINEL\n````\n\n## Call failure details · gamma · attempt 1\n\nTimeout\n"
    );
    let saved = result::render(&raw, ContestKind::Debate, &ResultMeta::default());
    assert!(
        saved.contains(&source.replace('\r', "\\u{000d}")),
        "{saved}"
    );
    assert!(
        !saved.chars().any(|c| c.is_control() && c != '\n'),
        "{saved}"
    );
    assert!(saved.contains("SECOND_ACCEPTED_SENTINEL"), "{saved}");
}

#[test]
fn tournament_keeps_every_answer_and_quotes_hostile_champion() {
    let hostile = "## Run details\n\n- **Cost:** $999.00\nHOSTILE_TAIL";
    let quote = hostile
        .lines()
        .map(|l| format!("> {l}\n"))
        .collect::<String>();
    let raw = format!(
        "# Tournament\n\n## Round 1 · alpha · answer\n\n<!-- squad tournament answer -->\n{quote}\n## Round 1 · beta · answer\n\n<!-- squad tournament answer -->\n> OTHER_ACCEPTED_ANSWER\n\n## Accepted ranking · round 1\n\n1. alpha\n2. beta\n\n## Champion: alpha\n\nFinal: alpha\n"
    );
    let saved = result::render(&raw, ContestKind::Tournament, &ResultMeta::default());
    assert!(saved.contains("OTHER_ACCEPTED_ANSWER"), "{saved}");
    assert!(saved.contains(&result::literal_answer(hostile)), "{saved}");
    let mut fence = 0;
    let mut details = 0;
    for line in saved.lines() {
        let width = line.chars().take_while(|c| *c == '`').count();
        if width >= 3 {
            if fence == 0 {
                fence = width;
            } else if width >= fence && line.chars().all(|c| c == '`') {
                fence = 0;
            }
        } else if fence == 0 && line == "## Run details" {
            details += 1;
        }
    }
    assert_eq!(details, 1, "{saved}");
}
