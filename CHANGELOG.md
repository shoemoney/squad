# Changelog

All notable changes to Squad will be documented in this file, following
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## Unreleased

Changes since v0.9.0-beta.1.


- **Fixed:** Compact setup keeps the resize hint visible and blocks the free-scan shortcut when the screen omits that choice.

- **Fixed:** Startup names the newer database and compatible recovery copies. Narrow setup consent preserves Back and the recommendation, and Help describes the action shown on the consent screen.

- **Fixed:** Short setup screens retain a recommended choice and a way back. A Question review uses the same expiry decision for the control it draws and the key it accepts.

- **Fixed:** Paid setup requires the displayed maximum. Question refresh swaps reviews in one transaction, and cached setup pings retain their original timestamp.
- **Fixed:** Ctrl+C cancels the Question preview in a small terminal. Refresh preserves a resumable review and reconciles the live quote after a refusal.
