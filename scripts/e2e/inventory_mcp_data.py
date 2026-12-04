#!/usr/bin/env python3
"""Extract the release-sensitive surface; missing table rows fail the Rust gate.

This does not infer test coverage. A row marked GAP remains a release gap.
"""
from pathlib import Path
import re
import shutil
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
DOCUMENT = ROOT / "docs/e2e/features-mcp-data.md"


# Historical summary IDs are public citations. Later source-contract rows have
# distinct stable IDs and continue to depend on the original evidence cases.
LATER_DUPLICATE_IDS = {
    **{f"data-migration-{version:02}": f"data-migration-{version:02}-contract" for version in range(1, 20)},
    **{name: name + "-contract" for name in (
        "data-older-binary-newer-schema", "data-session-rename", "data-session-delete",
        "data-session-delete-directory-refusal", "data-session-delete-database-refusal",
        "data-session-delete-hardlink-refusal", "data-session-delete-receipt-exclusive",
        "data-session-delete-confirmation-clean",
    )},
}


def inventory_rows(text):
    """Validate the entire table before any source/transport/proof filtering."""
    rows, seen = [], {}
    for line_number, line in enumerate(text.splitlines(), 1):
        cells = line.split("|")
        if len(cells) < 3 or not line.startswith("|"):
            continue
        identifier = cells[1].strip().strip("`")
        if not re.match(r"^(?:mcp|data)-", identifier):
            continue
        if identifier in seen:
            raise AssertionError(f"duplicate feature ID {identifier} at lines {seen[identifier]} and {line_number}")
        seen[identifier] = line_number
        rows.append((identifier, line_number, cells[-2].strip()))
    return rows


def render(text):
    """Regenerate source rows while retaining reviewed proof text and citations."""
    sources, lines = inventory(), []
    for line in text.splitlines():
        match = re.match(r"^\| `((?:mcp|data)-[^`]+)` \|", line)
        if match:
            identifier = LATER_DUPLICATE_IDS.get(match[1], match[1])
            line = line.replace(f"`{match[1]}`", f"`{identifier}`", 1)
            if identifier in sources:
                file, number, _ = sources[identifier]
                reviewed = line.split(" | ", 2)[-1]
                line = f"| `{identifier}` | `{file}:{number}` | {reviewed}"
        lines.append(line)
    rendered = "\n".join(lines) + "\n"
    inventory_rows(rendered)
    return rendered


def slug(text):
    return re.sub(r"[^a-z0-9]+", "-", text.lower()).strip("-")


def report_contracts():
    """Follow the typed objects copied verbatim into MCP reports and appendices."""
    structures = {}
    for path in (ROOT / "crates/squad-protocol/src").rglob("*.rs"):
        text = path.read_text()
        for match in re.finditer(r"pub struct (\w+)\s*\{(.*?)\n\}", text, re.S):
            fields = []
            for field in re.finditer(r"pub (\w+): ([^\n]+)", match[2]):
                fields.append((field[1], field[2].rstrip(","),
                               text[:match.start(2) + field.start()].count("\n") + 1))
            structures[match[1]] = (str(path.relative_to(ROOT)), fields)
    selected = {}
    pending = ["NegativeNancyReport", "BlowItUpReport", "ForgeReport", "TournamentPlacement", "GrillAppendixEntry"]
    while pending:
        name = pending.pop()
        if name in selected or name not in structures:
            continue
        selected[name] = structures[name]
        for _, kind, _ in structures[name][1]:
            pending.extend(word for word in re.findall(r"\b[A-Z]\w*\b", kind) if word in structures)
    return selected


def inventory():
    rows = {}

    def add(identifier, file, line, behavior):
        rows[LATER_DUPLICATE_IDS.get(identifier, identifier)] = (file, line, behavior)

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
    for match in re.finditer(r'alias = "([^"]+)"', (ROOT / types).read_text()):
        add(f"mcp-input-alias-{slug(match[1])}", types,
            (ROOT / types).read_text()[:match.start()].count("\n") + 1,
            f"Accepted input alias `{match[1]}`")
    module = "crates/squad-cli/src/mcp/mod.rs"
    text = (ROOT / module).read_text()
    for match in re.finditer(r"(?:async\s+)?fn (squad_\w+)\(", text):
        name = match[1].removeprefix("squad_").replace("_", "-")
        for transport in ("stdio", "http"):
            add(f"mcp-{transport}-{name}", module, text[:match.start()].count("\n") + 1,
                f"{match[1]} over {transport}: valid, invalid and hostile arguments")
    for transport in ("stdio", "http"):
        for suffix in ("result-read-arguments", "delivery-quota"):
            harness = "scripts/e2e/mcp_data.py"
            function = "async def protocol_case" if suffix.endswith("arguments") else "async def delivery_case"
            line = (ROOT / harness).read_text().split(function)[0].count("\n") + 1
            add(f"mcp-{transport}-{suffix}", harness, line,
                f"{transport} delivery contract: observed reader arguments or quota code/reset without paid continuation")
    for field in ("code", "reset_at"):
        backend = "crates/squad-cli/src/mcp/backend.rs"
        line = (ROOT / backend).read_text().split("pub(super) fn quota_response")[0].count("\n") + 1
        add(f"mcp-output-freequota-{slug(field)}", backend, line,
            f"Nested freeQuota.{field}: observed stable quota barrier contract on each transport")
    # Include phase-dependent JSON projections and dynamically assigned keys,
    # including nested finding/recovery fields absent from the broad SDK schema.
    for file in ["crates/squad-cli/src/mcp/backend.rs",
                 "crates/squad-cli/src/mcp/backend/modes.rs", types,
                 "crates/squad-cli/src/mcp/tasks.rs", "crates/squad-cli/src/mcp/responses.rs", module,
                 "crates/squad-core/src/router/questions.rs"]:
        text = re.split(r"#\[cfg\(test\)\]\s*mod\s", (ROOT / file).read_text(), maxsplit=1)[0]
        for match in re.finditer(r'"([a-zA-Z][a-zA-Z0-9_]*)"\s*:|\["([a-zA-Z][a-zA-Z0-9_]*)"\]\s*=', text):
            field = match[1] or match[2]
            if field in {"type", "required", "properties", "minLength", "maxLength", "items", "enum",
                         "minimum", "maximum", "anyOf", "oneOf", "additionalProperties", "const"}:
                continue
            add(f"mcp-output-{slug(field)}", file, text[:match.start()].count("\n") + 1,
                f"Serialized projection/schema key `{field}` (phase dependent)")
    for file in ["crates/squad-core/src/state.rs", "crates/squad-protocol/src/capabilities.rs",
                 "crates/squad-protocol/src/envelopes.rs", "crates/squad-core/src/ping.rs"]:
        for struct, field, kind, line in structs(file):
            if struct in ("DailySpend", "Model", "Presence", "ContestActivity", "ContestWorkCounts", "ContestUsage",
                          "RecoveryDecision", "RecoveryOption", "PingReport", "PingResult"):
                add(f"mcp-output-{slug(struct)}-{slug(field)}", file, line,
                    f"Roster/result serialized {struct}.{field}: `{kind.rstrip(',')}`")
    file = "crates/squad-protocol/src/capabilities.rs"
    text = (ROOT / file).read_text()
    serialization = re.search(r"impl Serialize for Model \{(.*?)\n\}", text, re.S)
    for match in re.finditer(r'serialize_entry\("([^"]+)"', serialization[1]):
        field = re.sub(r"(?<!^)([A-Z])", r"_\1", match[1]).lower()
        add(f"mcp-output-model-{slug(field)}", file,
            text[:serialization.start(1) + match.start()].count("\n") + 1,
            f"Model wire field `{match[1]}` including computed classification")
    for struct, (file, fields) in report_contracts().items():
        for field, kind, line in fields:
            if field in ("saved_result_path", "question_event_id", "tie_key"):
                continue  # explicitly removed by public_evidence before MCP serialization
            add(f"mcp-output-{slug(struct)}-{slug(field)}", file, line,
                f"Nested MCP report field {struct}.{field}: `{kind}`")
    referenced = {word for _, fields in report_contracts().values() for _, kind, _ in fields
                  for word in re.findall(r"\b[A-Z]\w*\b", kind)}
    for path in (ROOT / "crates/squad-protocol/src").rglob("*.rs"):
        text = path.read_text()
        for enum in re.finditer(r"pub enum (\w+)\s*\{(.*?)\n\}", text, re.S):
            if enum[1] not in referenced:
                continue
            for field in re.finditer(r"^\s+([a-z_]\w*): ([^\n]+)", enum[2], re.M):
                add(f"mcp-output-{slug(enum[1])}-{slug(field[1])}", str(path.relative_to(ROOT)),
                    text[:enum.start(2) + field.start()].count("\n") + 1,
                    f"Nested report enum field {enum[1]}.{field[1]}")
    for migration in sorted((ROOT / "crates/squad-store/migrations").glob("*.sql")):
        file = str(migration.relative_to(ROOT))
        version = int(migration.name[:4])
        objects = re.findall(r"CREATE (?:UNIQUE )?(?:TABLE|INDEX|TRIGGER)\s+(?:IF NOT EXISTS\s+)?(\w+)", migration.read_text(), re.I)
        add(f"data-migration-{version:02}", file, 1,
            f"Schema v{version}: {migration.stem[5:]}; creates {', '.join(objects) or 'constraints/table rebuilds'}")
    add("data-migration-24", "crates/squad-store/src/schema.rs", 161,
        "Schema v24: follow-up contexts rebuild work while retaining indexes/triggers; v24 Nancy branch detected separately")
    schema_file = "crates/squad-store/src/schema.rs"
    current = re.search(r"CURRENT_VERSION: i64 = (\d+)", (ROOT / schema_file).read_text())
    identifier = f"data-migration-{int(current[1]):02}"
    if identifier not in rows:
        add(identifier, schema_file, 5, "Current schema version requires its own migration row")
    for struct, field, kind, line in structs("crates/squad-cli/src/args.rs"):
        if struct in ("Export", "Mcp"):
            add(f"{'mcp' if struct == 'Mcp' else 'data'}-option-{slug(struct)}-{slug(field)}",
                "crates/squad-cli/src/args.rs", line, f"{struct}.{field}: `{kind.rstrip(',')}`")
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
            add(f"data-save-{slug(name)}", "crates/squad-tui/src/save.rs", 584,
                f"Saved `{name}` result: explicit private Markdown file, no overwrite, result reread; default name uses prompt slug and sequence")
            rename = None
    file = "crates/squad-protocol/src/config.rs"
    for struct, field, kind, line in structs(file):
        if struct == "BudgetConfig":
            add(f"data-budget-{slug(field)}", file, line, f"BudgetConfig.{field}: `{kind.rstrip(',')}`")
    return rows


def check():
    text = DOCUMENT.read_text()
    documented = [identifier for identifier, _, _ in inventory_rows(text)]
    required = set(inventory()) | set(LATER_DUPLICATE_IDS) | set(LATER_DUPLICATE_IDS.values())
    missing = required - set(documented)
    if missing:
        raise AssertionError("MCP/data features have no inventory row: " + ", ".join(sorted(missing)))
    print(f"MCP/data inventory: {len(documented)} unique rows; all extracted features mapped")


def self_test():
    """Prove guard sensitivity by mutating an isolated miniature source tree."""
    global ROOT, DOCUMENT
    original_root, original_document = ROOT, DOCUMENT
    with tempfile.TemporaryDirectory(prefix="squad-inventory-duplicates-") as temporary:
        try:
            DOCUMENT = Path(temporary) / "features.md"
            for first, second in (("data-migration-01", "`data-migration-01`"),
                                  ("data-session-rename", "data-session-rename"),
                                  ("`mcp-output-code`", "`mcp-output-code`")):
                DOCUMENT.write_text(f"| {first} | history |\n| {second} | source |\n")
                try:
                    check()
                except AssertionError as error:
                    if "duplicate feature ID" not in str(error):
                        raise
                else:
                    raise AssertionError("duplicate inventory IDs escaped the gate")
        finally:
            DOCUMENT = original_document
    next_migration = 1 + max(int(path.name[:4]) for path in
                             (ROOT / "crates/squad-store/migrations").glob("[0-9][0-9][0-9][0-9]_*.sql"))
    mutations = [
        ("crates/squad-cli/src/mcp/mod.rs", "\nasync fn squad_new_release_tool() {}\n"),
        ("crates/squad-cli/src/mcp/types.rs", "\npub struct NewArgs {\n    pub new_field: bool,\n}\n"),
        ("crates/squad-cli/src/mcp/backend.rs", '\nlet new_result = json!({"newOutputField": true});\n'),
        (f"crates/squad-store/migrations/{next_migration:04d}_new.sql", "CREATE TABLE new_feature(id INTEGER);"),
        ("crates/squad-cli/src/args.rs", "\npub struct Export {\n    pub format: String,\n}\n"),
        ("crates/squad-protocol/src/config.rs", "\npub struct BudgetConfig {\n    pub per_run_ceiling: f64,\n}\n"),
        ("crates/squad-protocol/src/forge.rs", "NESTED_REPORT_FIELD"),
    ]
    try:
        for file, addition in mutations:
            with tempfile.TemporaryDirectory(prefix="squad-inventory-mutation-") as temporary:
                ROOT = Path(temporary)
                files = {row[0] for row in inventory_at(original_root).values()}
                files.update({"crates/squad-cli/src/mcp/tasks.rs", "crates/squad-cli/src/mcp/backend/modes.rs",
                              "crates/squad-cli/src/mcp/backend.rs"})
                for source in files:
                    target = ROOT / source
                    target.parent.mkdir(parents=True, exist_ok=True)
                    shutil.copyfile(original_root / source, target)
                DOCUMENT = ROOT / "features.md"
                DOCUMENT.write_text(original_document.read_text())
                target = ROOT / file
                # Insert before test-only code so the production extractor sees it.
                text = target.read_text() if target.exists() else ""
                target.write_text(text.replace("pub struct ForgeReport {", "pub struct ForgeReport {\n    pub new_wire_field: bool,")
                                  if addition == "NESTED_REPORT_FIELD" else addition + text)
                try:
                    check()
                except AssertionError as error:
                    if "no inventory row" not in str(error):
                        raise
                else:
                    raise AssertionError("staleness guard missed mutation in " + file)
    finally:
        ROOT, DOCUMENT = original_root, original_document
    print("MCP/data inventory: duplicate IDs and tool, input, output, migration, format and budget mutations all rejected")


def inventory_at(root):
    global ROOT
    previous = ROOT
    try:
        ROOT = root
        return inventory()
    finally:
        ROOT = previous


if __name__ == "__main__":
    if sys.argv[1:] == ["--check"]:
        check()
    elif sys.argv[1:] == ["--self-test"]:
        self_test()
    elif sys.argv[1:] == ["--write"]:
        DOCUMENT.write_text(render(DOCUMENT.read_text()))
        check()
    else:
        for identifier, (file, line, behavior) in inventory().items():
            print(f"| `{identifier}` | `{file}:{line}` | {behavior} | GAP |")
