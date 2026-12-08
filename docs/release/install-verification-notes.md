# Install verification notes

Internal QA notes moved out of [docs/install.md](../install.md). They are not user instructions.

## Homebrew sandbox note

The isolated fresh-HOME test hit a Homebrew sandbox restriction on this host; the transcript records that failure. The real user's Homebrew was not changed.

## Stock-machine checks

`python3 scripts/test-stock-machine.py` tests native user-entry paths with a fresh
HOME and stock system PATH. `--seed-missing-tool` must fail. The closed-PATH
installer contracts run through `scripts/test-setup.sh` without modifying the host.

## Demo-tool prerequisite row (removed from the install troubleshooting table)

| Symptom | Next step |
|:--|:--|
| A demo tool reports missing Cargo, tmux or Python | These are demo/source prerequisites, separate from binary installation. Follow the offline-fixture or walkthrough guide; omit `--tmux` for an ordinary terminal. |
