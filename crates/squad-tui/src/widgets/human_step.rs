//! Shared committed human-step presentation.
use squad_protocol::parser::PendingHuman;
pub fn lines(pending: &PendingHuman) -> Vec<String> {
    let mut out = vec![
        squad_protocol::human::label(&pending.kind).to_uppercase(),
        pending.prompt.clone(),
        if pending.items.is_empty() {
            format!("{} answered", pending.answers.len())
        } else {
            format!(
                "{} of {} answered",
                pending.answers.len(),
                pending.items.len()
            )
        },
    ];
    for (i, item) in pending.items.iter().enumerate() {
        out.push(format!("{}. {}", i + 1, item));
        if let Some(choices) = pending.choices.get(i) {
            for (j, choice) in choices.iter().enumerate() {
                out.push(format!("  {}: {}", (b'a' + j as u8) as char, choice));
            }
        }
    }
    let context = squad_protocol::parser::ParseContext {
        pending_human: Some(pending.clone()),
        ..Default::default()
    };
    if let Some(row) = crate::pause::default_row(&context) {
        out.push(row);
    }
    out.push(crate::pause::continuation_explanation(pending.kind).into());
    use squad_protocol::ContestKind;
    out.push(match pending.kind {
        ContestKind::Readback => "1b 2a or /answer 3: your own reading".into(),
        ContestKind::Debugging => format!(
            "/answer {} <what you saw> · Outcomes: {}",
            pending
                .outcome_labels
                .first()
                .map(String::as_str)
                .unwrap_or("other"),
            pending.outcome_labels.join(", ")
        ),
        _ => "/answer your-note, then /continue".into(),
    });
    out
}
