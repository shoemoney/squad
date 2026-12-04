# Second review follow-up

Crosscheck admissions now retain their effective pack in the private map. The runtime reads that pack rather than current template files. Sessions from release 0dd4b95f that predate this map select the byte-for-byte release normalization template. No old event, work reference or provenance is rewritten. Historical custom overrides that were never stored cannot be recovered if their original files have been lost; the fallback covers the release defaults. Runtime inputs still use the session configuration; this fix preserves template source, not arbitrary later configuration changes.

Tune report JSON includes `gradeSource: "model"`. Legacy reports default to the same known grading path when deserialized; report exports and JSON event presentation also disclose it. No grade or winner changes.

Forecast revision bodies remain unchanged. New accepted events store application warnings separately in `data.warnings`. Legacy event presentation computes the same disclosure without mutating saved events. The warning is about wording, not support, correctness or access to another model's answer. No rejection, repair request or probability change follows from it.

The detector skips paired straight/curly quotes and Markdown block quotes. It recognizes percentages and numeric forms near probability, chance or likelihood, including a number before the probability word. It cannot reliably resolve attribution outside quoted spans, nested or unbalanced quotations, all Markdown/code syntax, spelled-out numbers, every language or all possible probability expressions. Nearby counts can still look like estimates. Quoted model-owned estimates are skipped as well as quoted source numbers. Absence of a warning does not certify compliance or evidence quality.

Offline regression checks cover pending normalization restart message bytes, pack serialization, legacy Tune loading/JSON, numeric and quoted probability forms, and persisted warning annotations with unchanged accepted revision bodies and no extra attempts.
