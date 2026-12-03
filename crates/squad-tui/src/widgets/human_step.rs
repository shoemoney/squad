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
    out.extend(
        pending
            .items
            .iter()
            .enumerate()
            .map(|(i, item)| format!("{}. {}", i + 1, item)),
    );
    out.push("> [Enter] Continue with /continue · /stop cancels".into());
    if pending.kind == squad_protocol::ContestKind::BassAckwardsPrd {
        out.push("/answer <your note>, then /continue to save".into());
        return out;
    }
    out.push(
        if pending.kind == squad_protocol::ContestKind::Readback {
            "1b 2a or /answer 3: your own reading"
        } else {
            "/answer O1 <what you saw>"
        }
        .into(),
    );
    out
}
