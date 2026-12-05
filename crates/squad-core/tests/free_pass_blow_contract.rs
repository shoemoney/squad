use squad_core::prompts::PromptPack;
use squad_protocol::{WorkKind, blow_it_up};

#[test]
fn blow_ruling_instruction_documents_every_schema_status_and_its_scope() {
    let schema = blow_it_up::output_schema(&WorkKind::BlowItUpRule).unwrap();
    let statuses = schema["$defs"]["RebuttalStatus"]["enum"]
        .as_array()
        .expect("ruling schema status enum");
    let pack = PromptPack::embedded().unwrap();
    let prompt = pack.template("blow_it_up.rule").unwrap();
    let instruction = prompt
        .split_once("rebuttalStatus is ")
        .expect("explicit status instruction")
        .1
        .split('.')
        .next()
        .unwrap();
    for status in statuses {
        let status = status.as_str().unwrap();
        assert!(
            instruction.contains(status),
            "schema allows {status} but the instruction says {instruction}"
        );
    }
    assert!(prompt.contains("no challenge verdicts"));
    assert!(prompt.contains("per-finding"));
    assert!(prompt.contains("whole-report"));
}
