# Linux verifier proofs

These synthetic checks verify the release tool, not the beta product. They ran inside the Fedora archive container with the exact controller bytes identified in each summary. No live providers were used; fault seeds operate only on synthetic candidate files.

| Input | Verdict | Exit | Sandbox removed |
| --- | --- | --- | --- |
| baseline | PASS | 0 | True |
| swap | FAIL | 1 | True |
| exit | FAIL | 1 | True |
| exit-dev | FAIL | 1 | True |
| skip | FAIL | 1 | True |
| checksum | FAIL | 1 | True |
| residue | FAIL | 1 | True |

The unchanged baseline passes. The binary-swap case prevents later suite execution; the exit cases cover both PASS rows and explicit development-only rows; omitted inventory becomes NOT_RUN; checksum failure prevents candidate execution; uninstall residue is enumerated. Every injected fault returns 1.

Nine network-free contract tests pass in tooling.log. The source-fingerprint log proves the helper receipt matches a 022 checkout of the exact helper source commit; the earlier 077 mismatch is a verifier defect, not a beta defect.

Controller SHA-256: `58cbf6b248d5cdb8c4c414361d9b0d1f1bcf05582865313d035d1cfdf8964708`.

Release acceptance remains unverified pending the complete matrix.
