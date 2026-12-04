#!/usr/bin/env python3
"""Generate docs/cli.md from every real --help response (no configuration/network)."""
import argparse
import os
from pathlib import Path
import re
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]


def generate(binary):
    sections = []
    with tempfile.TemporaryDirectory(prefix="squad-cli-help-") as home:
        env = {"PATH": os.defpath, "HOME": home, "TERM": "dumb", "NO_COLOR": "1"}

        def visit(path):
            result = subprocess.run([str(binary), *path, "--help"], env=env, cwd=home,
                                    check=True, capture_output=True, text=True)
            text = result.stdout
            command = "squad" + (" " + " ".join(path) if path else "")
            anchor = command.replace(" ", "-")
            purpose = text.splitlines()[0].replace("|", "\\|")
            sections.append((path, command, anchor, purpose, text.rstrip()))
            if path and path[-1] == "help":
                return
            commands = re.search(r"^Commands:\n(.*?)(?=^\S|\Z)", text, re.M | re.S)
            if commands:
                for name in re.findall(r"^  ([a-z][a-z0-9_-]*)\s", commands.group(1), re.M):
                    visit([*path, name])

        identity = subprocess.check_output([str(binary), "--version"], env=env, cwd=home, text=True).strip()
        visit([])
    rendered = []
    for path, command, anchor, purpose, text in sections:
        section = f'<a id="{anchor}"></a>\n\n## 🧰 `{command}`\n\n'
        if len(path) <= 1:
            section += '| Command | Purpose |\n| --- | --- |\n'
            entries = [(command, anchor, purpose)]
            if path:
                entries += [(c, a, p) for child, c, a, p, _ in sections
                            if len(child) == 2 and child[:-1] == path]
            section += ''.join(f'| [`{c}`](#{a}) | {p} |\n' for c, a, p in entries) + '\n'
        section += ('<details>\n<summary>📖 Arguments, flags and examples</summary>\n\n'
                    '```text\n' + text + '\n```\n\n</details>\n')
        rendered.append(section)
    template = (ROOT / "scripts/cli-reference-template.md.in").read_text()
    return template.replace("{{capture_identity}}", "<!-- cli-capture-identity -->Help captured from executable reporting `" + identity.replace("`", "") + "`.<!-- /cli-capture-identity -->").replace("{{help_sections}}", "\n".join(rendered).rstrip())


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path)
    parser.add_argument("--refresh-template", action="store_true",
                        help="Refresh prose around existing historical help blocks; no binary capture")
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    if args.refresh_template:
        output = ROOT / "docs/cli.md"
        existing = output.read_text()
        start = existing.index('<a id="squad"></a>')
        end = existing.index('<a id="session-management-10"></a>')
        sections = existing[start:end].rstrip()
        template = (ROOT / "scripts/cli-reference-template.md.in").read_text()
        identity = re.search(r"<!-- cli-capture-identity -->(.*?)<!-- /cli-capture-identity -->", existing, re.S)
        if not identity:
            raise SystemExit("Missing capture identity; capture a binary before refreshing prose")
        content = template.replace("{{capture_identity}}", identity.group(0)).replace("{{help_sections}}", sections)
        if args.check:
            if existing != content:
                raise SystemExit("CLI reference template prose is stale")
        else:
            output.write_text(content)
        return
    if args.binary is None:
        parser.error("--binary is required unless --refresh-template is used")
    content = generate(args.binary.resolve())
    output = ROOT / "docs/cli.md"
    assets = ROOT / "dist/cli"
    if not args.check:
        assets.mkdir(parents=True, exist_ok=True)
    for name, command in [("squad.bash", ["completions", "bash"]), ("_squad", ["completions", "zsh"]), ("squad.fish", ["completions", "fish"]), ("squad.1", ["man"])]:
        generated = subprocess.check_output([str(args.binary.resolve()), *command], env={"PATH": os.defpath, "HOME": tempfile.gettempdir(), "TERM": "dumb"}, cwd=tempfile.gettempdir())
        asset = assets / name
        if args.check:
            if not asset.exists() or asset.read_bytes() != generated:
                raise SystemExit(f"{asset.relative_to(ROOT)} is stale; regenerate CLI reference")
        else:
            asset.write_bytes(generated)
    if args.check:
        if not output.exists() or output.read_text() != content:
            raise SystemExit("docs/cli.md is stale; run scripts/generate-cli-reference.py --binary PATH")
    else:
        output.write_text(content)


if __name__ == "__main__":
    main()
