# 🔎 Claim audit shards

Bulk triage closed 7,995 of 10,643 open candidates. 2,648 remain. Exclusions are recorded as “not a product claim” in `dispositions.json` with the first matching rule. Duplicate entries identify the retained candidate.

| Rule | Closed |
| --- | ---: |
| report-file | 7,940 |
| past-version-changelog | 0 |
| test-fixture-prose | 10 |
| heading | 0 |
| link-text | 0 |
| exact-duplicate | 45 |

| Shard | Open candidates |
| --- | ---: |
| [Shard 1](shard-1.md) | 331 |
| [Shard 2](shard-2.md) | 331 |
| [Shard 3](shard-3.md) | 331 |
| [Shard 4](shard-4.md) | 331 |
| [Shard 5](shard-5.md) | 331 |
| [Shard 6](shard-6.md) | 331 |
| [Shard 7](shard-7.md) | 331 |
| [Shard 8](shard-8.md) | 331 |

Return one row per ID in this format:

| id | true on trunk / false / branch-only / cannot tell | evidence file:line | corrected wording if false |
| --- | --- | --- | --- |

Use exactly one verdict per row. Prefix the evidence location with the source revision when helpful. For branch-only, name the branch and give the evidence location on that branch. For cannot tell, say what evidence is missing. For false, quote wording the cited source supports. Use the pinned release source or a committed CLI help snapshot or test. Preserve historical measurements as historical and cite their recorded evidence.
