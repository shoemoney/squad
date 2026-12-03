#!/usr/bin/env python3
"""Extract the release-sensitive surface; missing table rows fail the Rust gate.

This does not infer test coverage. A row marked GAP remains a release gap.
"""
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[2]
DOCUMENT = ROOT / "docs/e2e/features-mcp-data.md"


def slug(text):
    return re.sub(r"[^a-z0-9]+", "-", text.lower()).strip("-")


def inventory():
    rows = {}

    def add(identifier, file, line, behavior):
        rows[identifier] = (file, line, behavior)

    def structs(file):
        text = (ROOT / file).read_text()
        for match in re.finditer(r"pub struct (\w+)\s*\{(.*?)\n\}", text, re.S):
            for field in re.finditer(r"pub (\w+): ([^\n]+)", match[2]):
                line = text[:match.start(2) + field.start()].count("\n") + 1
                yield match[1], field[1], field[2], line

    types = "crates/squad-cli/src/mcp/types.rs"
    for struct, field, kind, line in structs(types):
        add(f"mcp-input-{slug(struct)}-{slug(field)}", types, line,
            f"{struct}.{field}: `{kind.rstrip(',')}`")
    module = "crates/squad-cli/src/mcp/mod.rs"
    text = (ROOT / module).read_text()
    for match in re.finditer(r"async fn (squad_\w+)\(", text):
        name = match[1].removeprefix("squad_").replace("_", "-")
        for transport in ("stdio", "http"):
            add(f"mcp-{transport}-{name}", module, text[:match.start()].count("\n") + 1,
                f"{match[1]} over {transport}: valid, invalid and hostile arguments")
    # Include phase-dependent JSON projections and dynamically assigned keys,
    # including nested finding/recovery fields absent from the broad SDK schema.
    for file in ["crates/squad-cli/src/mcp/backend.rs",
                 "crates/squad-cli/src/mcp/backend/modes.rs", types,
                 "crates/squad-cli/src/mcp/tasks.rs"]:
        text = (ROOT / file).read_text().split("#[cfg(test)]")[0]
        for match in re.finditer(r'"([a-zA-Z][a-zA-Z0-9_]*)"\s*:|\["([a-zA-Z][a-zA-Z0-9_]*)"\]\s*=', text):
            field = match[1] or match[2]
            add(f"mcp-output-{slug(field)}", file, text[:match.start()].count("\n") + 1,
                f"Serialized projection/schema key `{field}` (phase dependent)")
    for file in ["crates/squad-core/src/state.rs", "crates/squad-protocol/src/capabilities.rs"]:
        for struct, field, kind, line in structs(file):
            if struct in ("DailySpend", "Model", "Participant", "ParticipantState", "UsageTotal"):
                add(f"mcp-output-{slug(struct)}-{slug(field)}", file, line,
                    f"Roster/result serialized {struct}.{field}: `{kind.rstrip(',')}`")
    for migration in sorted((ROOT / "crates/squad-store/migrations").glob("*.sql")):
        file = str(migration.relative_to(ROOT))
        version = int(migration.name[:4])
        objects = re.findall(r"CREATE (?:UNIQUE )?(?:TABLE|INDEX|TRIGGER)\s+(?:IF NOT EXISTS\s+)?(\w+)", migration.read_text(), re.I)
        add(f"data-migration-{version:02}", file, 1,
            f"Schema v{version}: {migration.stem[5:]}; creates {', '.join(objects) or 'constraints/table rebuilds'}")
    add("data-migration-24", "crates/squad-store/src/schema.rs", 161,
        "Schema v24: follow-up contexts rebuild work while retaining indexes/triggers; v24 Nancy branch detected separately")
    file = "crates/squad-protocol/src/parser/types.rs"
    text = (ROOT / file).read_text()
    block = re.search(r"pub enum ExportScope \{(.*?)\n\}", text, re.S)
    rename = None
    for offset, line in enumerate(block[1].splitlines()):
        named = re.search(r'rename = "(.*?)"', line)
        if named:
            rename = named[1]
        variant = re.fullmatch(r"\s*(\w+),", line)
        if variant:
            name = rename or variant[1].lower()
            add(f"data-export-{slug(name)}", file,
                text[:block.start(1)].count("\n") + offset + 1,
                f"Markdown export scope `{name}`; stdout and private file destination, re-read")
            rename = None
    file = "crates/squad-protocol/src/config.rs"
    for struct, field, kind, line in structs(file):
        if struct == "BudgetConfig":
            add(f"data-budget-{slug(field)}", file, line, f"BudgetConfig.{field}: `{kind.rstrip(',')}`")
    return rows


def check():
    text = DOCUMENT.read_text()
    documented = re.findall(r"^\| `((?:mcp|data)-[^`]+)` \|", text, re.M)
    if len(set(documented)) != len(documented):
        raise AssertionError("duplicate feature IDs in MCP/data inventory")
    missing = set(inventory()) - set(documented)
    if missing:
        raise AssertionError("MCP/data features have no inventory row: " + ", ".join(sorted(missing)))
    print(f"MCP/data inventory: {len(documented)} unique rows; all extracted features mapped")


if __name__ == "__main__":
    if sys.argv[1:] == ["--check"]:
        check()
    else:
        for identifier, (file, line, behavior) in inventory().items():
            print(f"| `{identifier}` | `{file}:{line}` | {behavior} | GAP |")
