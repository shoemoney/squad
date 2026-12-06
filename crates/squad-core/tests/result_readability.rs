#[path = "support/result_readability.rs"]
mod readability;
use readability::headline_violations;

#[test]
fn guard_rejects_headlines_that_disagree_with_the_body() {
    for doc in [
        "# Debate\n\n8 criterion scores assessed.\n\n## Full result\n| alpha | clarity | 8/10 | Clear |\n",
        "# Survey\n\n25 unique claims.\n\n## Full result\n\n## Supporting evidence\n\n### Accepted claims\n- One claim.\n",
        "# Blow it up\n\n11 retained consolidated finding: 11 survived.\n\n## Full result\nRebuttal: weakened. Residual: Open.\n",
        "# Crosscheck\n\n1 gap found on the coverage grid.\n\n## Full result\n| gap: Missing handling | 37 |\n",
    ] {
        assert!(!headline_violations(doc).is_empty(), "guard accepted {doc}");
    }
}
