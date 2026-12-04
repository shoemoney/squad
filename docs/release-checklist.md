# 🚀 Release checklist

Use this checklist for the candidate being released. Historical checked boxes and old owner decisions do not approve a new candidate. The [release procedure](release/RELEASING.md) and [Release workflow](../.github/workflows/release.yml) define the publishing path.

## 🧭 Candidate to release

```mermaid
flowchart LR
    Candidate[Freeze candidate commit] --> Checks[CI and offline checks]
    Checks --> Install[Supported install evidence]
    Install --> Review[Docs, demos and artifact review]
    Review --> Decision[Owner release decision]
    Decision --> Publish[Release workflow]
    Publish --> Verify[Published assets and tap]
```

## ✅ Candidate evidence

- [ ] 📌 Record candidate SHA, version and date. Verify workspace package versions and the intended changelog section.
- [ ] 🧪 Attach successful [CI](ci.md) evidence for the candidate, including native setup and container installer checks.
- [ ] 🔐 Confirm provider fixtures use synthetic credentials and no live keys enter logs or artifacts.
- [ ] 📦 Review cargo-dist configuration in [`dist-workspace.toml`](../dist-workspace.toml) and generated [Release workflow](../.github/workflows/release.yml).
- [ ] 🧾 Run [`release-notes.py`](../scripts/release-notes.py) for the intended tag and inspect the resulting notes before publishing.

## 📥 Install and behavior evidence

| Route / surface | Required receipt |
|---|---|
| Supported release archives | Platform, archive name, checksum and `squad --version` |
| [Installer](install.md) | Fresh install, existing install and failure handling |
| [Homebrew](homebrew.md) | Formula assets and updater result |
| [Getting started](getting-started.md) | Setup and first saved result |
| [CLI](cli.md) and [MCP](mcp.md) | Current help and offline examples |
| [Data compatibility](data-compatibility.md) | Supported migration and resume evidence |
| [Terminal support](terminal-support.md) | Actual terminal and viewport used |

- [ ] 💾 Exercise save, export and resume with retained artifacts.
- [ ] ⚠️ Keep partial results and failed-member outcomes visible in verification notes.
- [ ] 📊 Attach dated, machine-specific [performance evidence](performance.md) when making performance claims.

## 📚 Documentation and media review

- [ ] 🔗 Run `python3 -m unittest discover -s scripts/docs -p 'test_*.py'` and `python3 scripts/docs/check-links.py`; review external-link status and the per-file [drift report](reports/v1.0.0-docs-drift.md).
- [ ] 📌 Run `python3 scripts/docs/check-source-lock.py`; any code/test/config change requires another claim/tape review before deliberately updating the audit snapshot.
- [ ] 🧩 Render all Mermaid diagrams.
- [ ] 🎬 Rehearse the [demo walkthrough](demo/walkthrough.md), including its price-panel defaults.
- [ ] 🏷️ Label historical recordings and synthetic fixture material accurately.
- [ ] 🗺️ Route future features to [ROADMAP](../ROADMAP.md).

<details>
<summary>🧾 Release decision receipt</summary>

| Field | Candidate evidence |
|---|---|
| Candidate SHA and version | Pending |
| Checks and install receipts | Pending |
| Reviewed artifacts and checksums | Pending |
| Documentation and media review | Pending |
| Owner decision and date | Pending |
| Published release and tap outcome | Pending |

The Release workflow validates notes before building, then plans, builds local and global artifacts, hosts and announces. The reusable Homebrew workflow handles stable releases and reports tap failures separately. Inspect those results after publishing.

</details>
