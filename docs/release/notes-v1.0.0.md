# 🚀 v1.0.0 — draft release notes

**Planning draft, not a released version.** The current branch reports 0.9.0-beta.1. The changes below exist on that branch and are candidates for 1.0 after validation; this draft adds no unimplemented feature claims.

## ✨ Since 0.8.0

| Area | What changes for you |
|:--|:--|
| Readable results | Saved reports start with the answer, use readable labels and show failed replies and provenance in Run details |
| Document reader | Long documents stop scrolling at the end, with position cues and Home/End or g/G navigation |
| Guided recovery | Retained plans and findings survive checked retries; context refusals can offer bounded summaries, staged PRDs or suitable models |
| Member fail-over | Eligible failed steps can continue with another room model within their admitted budget; completed critiques are retained |
| Free recovery | Free roster choices include the PRD judge and stay free through the recovery check |
| Terminal and scripting | Explicit plain-mode guidance, offline `squad modes`, clearer input help and theme contrast repairs |
| MCP | Clearer public reports, structured refusals and cancellation cleanup; client configurations link to conformance evidence |

## 🚧 Known limitations

- A model can be wrong even when peers agree. Review saved findings and unagreed criteria.
- Context limits, invalid responses, unavailable models and the daily cap can prevent completion. Summaries explicitly reduce coverage.
- Free models need an OpenRouter key and can be rate-limited or unavailable.
- Fail-over is selective: peer ballots keep their voter and Tune keeps its executor.
- Release archives cover macOS arm64 and Linux x64 with glibc 2.35+. Human screen-reader and broader native-terminal verification remain incomplete.
- Offline fixture runs exercise workflows with synthetic answers and prices; they do not establish live model quality or present-day cost.

## 💾 Upgrade notes

Close Squad and copy its full data directory before upgrading. The database migrates forward and cannot be opened by older versions whose schema is older. Restore the pre-upgrade backup to roll back; there is no downgrade migration. `squad -r` resumes the newest session, while bare `squad` starts a new one.

## 📦 Install

Latest published stable (may be older than this draft):

```bash
curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh | bash
```

```bash
brew install shoemoney/tap/squad
```

For a specific published prerelease, download the installer and pass the exact release tag with `--version`; the tap has no beta formula. [Complete instructions and prerequisites](../install.md) · [Install proof](../install-proof/README.md) · [Full changelog](../../CHANGELOG.md).
