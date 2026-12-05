#!/usr/bin/env python3
"""Rebuild the code-derived help inventory. Never opens user configuration."""
from pathlib import Path
import re
import json
import sys
import hashlib

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "docs/reports/help-audit/states.md"
CONTRACTS = ROOT / "docs/help/state-contracts.json"


def read(path):
    return (ROOT / path).read_text()


def enum(source, name):
    body = re.search(r"pub enum " + name + r" \{(.*?)\n\}", source, re.S)
    return re.findall(r"^    (\w+),", body.group(1), re.M) if body else []


def cell(text):
    return str(text).replace("|", " / ").replace("\n", " ").replace("`", "")


def call_sites(text, pattern):
    """Find balanced Rust call expressions, ignoring parentheses inside strings."""
    for match in re.finditer(pattern, text):
        cursor, depth, quoted, escaped = match.end(), 1, False, False
        start = cursor
        while cursor < len(text) and depth:
            char = text[cursor]
            if quoted:
                if escaped:
                    escaped = False
                elif char == "\\":
                    escaped = True
                elif char == '"':
                    quoted = False
            elif char == '"':
                quoted = True
            elif char == "(":
                depth += 1
            elif char == ")":
                depth -= 1
            cursor += 1
        yield match.start(), text[start:cursor - 1]


def arguments(expression):
    """Split top-level Rust arguments without mistaking JSON data for messages."""
    result, start, depth, quoted, escaped = [], 0, 0, False, False
    for index, char in enumerate(expression):
        if quoted:
            if escaped: escaped = False
            elif char == "\\": escaped = True
            elif char == '"': quoted = False
        elif char == '"': quoted = True
        elif char in "([{": depth += 1
        elif char in ")]}": depth -= 1
        elif char == "," and depth == 0:
            result.append(expression[start:index].strip())
            start = index + 1
    result.append(expression[start:].strip())
    return result


def message_literals(expression):
    expression = expression.strip()
    if any(head in expression for head in ("BackendError::", "ErrorData::", "rejection(")):
        return []
    if "explain::human(" in expression or "explain::human\n" in expression:
        return []
    if expression.startswith(('BackendError::', 'ErrorData::', 'rejection(', 'crate::explain::', 'explain::', 'crate::explain\n', 'format!(\"{error}')):
        return [] # the nested constructor is enumerated at its own source site
    return re.findall(r'"((?:[^"\\]|\\.)*)"', expression)[:1]


def topic_source(registry, area):
    """Read a registered help module, whether declared inline or in a file."""
    inline = re.search(
        r"^(?P<indent>[ \t]*)pub mod " + re.escape(area)
        + r" \{\n(?P<body>.*?)^(?P=indent)\}",
        registry, re.M | re.S,
    )
    if inline:
        return inline.group("body"), "help/mod.rs: content::" + area
    return read(f"crates/squad-tui/src/help/content/{area}.rs"), f"help/content/{area}.rs"


def discover():
    rows = []
    def add(state, reached, before, after, keys, exit):
        rows.append(tuple(map(cell, (state, reached, before, after, keys, exit))))

    registry = read("crates/squad-tui/src/help/mod.rs")
    contexts = re.findall(r"^(\w+) => (\w+),", registry, re.M)
    additions = {"GuidedStart", "GuidedBuild", "GuidedBreak", "GuidedMaterial", "GuidedParticipants", "GuidedOffer", "ResultMenu"}
    no_hooks = {"WizardKey", "ModelPicker", "MissingKey", "TooSmall", "RoomLocked", "AdmissionWaiting", "KeyCheck", "ModelScan", "CatalogWait", "CreditsLink", "ResultReader", "ThemePicker", "FollowupConfirm", "ReadinessGate"}
    for context, area in contexts:
        source, site = topic_source(registry, area)
        topic = re.search(r"pub static " + context + r": HelpTopic = HelpTopic \{(.*?)\n\s*\};", source, re.S).group(1)
        identity = re.search(r'id: "(.*?)"', topic).group(1)
        add(f"surface/{context}", f"F1 routing or /help {identity}; {site}",
            "guided-menus (generic)" if context in additions else ("none/generic; registered " + identity if context in no_hooks else identity),
            "none/generic; registered " + identity if context in no_hooks else identity, "Partial: context footer plus global help/exit; see widget handoff", "Esc closes help; Ctrl+C exits room. Startup exceptions in handoff")

    # Visible App flags are discovered independently of the help registry. A new
    # dialog must not escape coverage merely by omitting its HelpContext.
    app_body = re.search(r"pub struct App \{(.*?)\n\}", read("crates/squad-tui/src/app.rs"), re.S).group(1)
    overlay_topics = {
        "completion_open": ("Typeahead",), "action_menu": ("Actions",),
        "participant_details": ("Participants",), "session_picker": ("Sessions",),
        "stop_confirmation": ("Confirm",), "quit_confirmation": ("QuitConfirm",), "debug_open": ("Debug",),
        "search_open": ("Search",), "theme_picker": ("ThemePicker",),
        "palette": ("Palette",), "export_path": ("ExportPath",),
        "transient": ("Settings", "StatusDetails"), "guided": ("GuidedMenus",),
        "now_what": ("ResultMenu",), "readiness_admission": ("ReadinessGate",),
    }
    for flag in re.findall(r"^    (?:pub(?:\([^)]*\))? )?(\w+):", app_body, re.M):
        if not (flag.endswith(("_open", "_confirmation", "_picker")) or flag in overlay_topics):
            continue
        for context in overlay_topics.get(flag, ("Unmapped_" + flag,)):
            add(f"surface/{context}", f"crates/squad-tui/src/app.rs: App.{flag}",
                "Originating widget route; see round-seven baseline", context,
                "Originating controls; runtime F1 and preservation contracts required",
                "Originating state retained while help is open")

    # Enumerate the actual protocol declarations, not a handwritten phase count.
    mode_contexts = re.findall(r"pub static (\w+): HelpTopic", read("crates/squad-tui/src/help/content/modes.rs"))
    for context in mode_contexts:
        module = {"BlowItUp": "blow_it_up", "NegativeNancy": "negative_nancy", "BassAckwardsPrd": "bass_ackwards_prd"}.get(context, context.lower())
        source = f"crates/squad-protocol/src/{module}.rs"
        for variant in enum(read(source), context + "Status"):
            add(f"phase/{context}/{variant}", f"{source}: {context}Status::{variant}",
                f"{module}; generic lifecycle notice", f"{module} + phase answer from help/states.rs",
                "Partial: room footer; stop/save commands depend on phase", "Ctrl+C visible; /stop while running; retained results after end")

    for variant in enum(read("crates/squad-protocol/src/contest.rs"), "ContestSelectionStatus"):
        add(f"selection/{variant}", "protocol/contest.rs: ContestSelectionStatus", "pick or mode; generic", "pick + specific selection-phase answer", "Participant names and Enter; /stop in help", "Ctrl+C; /stop cancels pending selection")

    for code in enum(read("crates/squad-protocol/src/errors.rs"), "ErrorCode"):
        add(f"refusal/{code}", "protocol/errors.rs; provider/router/parser refusal", "error; classify_error recovery group", "error + exhaustive recovery::repair or contextual recovery", "Partial: repair depends on payload and retry target", "Esc dismiss; Ctrl+C exit")

    dead_end_body = re.search(r"dead_ends! \{(.*?)\}", registry, re.S).group(1)
    for name in re.findall(r"\w+", dead_end_body):
        add(f"recovery/{name}", "help::dead_end / classify_error / next_action", "error or startup topic + grouped repair", "error or startup topic + contextual repair", "Next action, help and Ctrl+C in recovery line", "Ctrl+C visible in recovery line")

    # These nested statuses are visible in report details, rather than F1 routes.
    for source in sorted((ROOT / "crates/squad-protocol/src").glob("*.rs")):
        text = source.read_text()
        for name in re.findall(r"pub enum (\w*(?:Status|Reason)) \{", text):
            if name in {c + "Status" for c in mode_contexts} | {"ContestSelectionStatus"}:
                continue
            for variant in enum(text, name):
                add(f"detail/{name}/{variant}", f"{source.relative_to(ROOT)}: {name}::{variant}",
                    "reports / detail / transcript (generic for reason)", "reports / detail / transcript; reason-specific hooks need widget change",
                    "Partial: detail controls; no reason-specific help route", "Esc detail; Ctrl+C exit")

    for category, path, name in [
        ("ping-failure", "crates/squad-core/src/ping.rs", "FailureKind"),
        ("readiness", "crates/squad-agents/src/readiness.rs", "Readiness"),
    ]:
        for variant in enum(read(path), name):
            add(f"{category}/{variant}", f"{path}: {name}::{variant}",
                "pick (generic)" if category == "pick-surface" else "models (generic)",
                "Participant selection: actual phase, eligible names and feedback" if category == "pick-surface" else "Model picker: focused model cause, readiness reason and repair",
                "F1 opens picker help; r rescan; Esc back; q exit", "Esc closes help; picker selection retained")

    for variant in enum(read("crates/squad-tui/src/now_what.rs"), "Action"):
        add(f"menu-action/{variant}", "crates/squad-tui/src/now_what.rs: Action",
            "generic result menu", "Result menu/approval help projects actual options, prices and unavailable reasons",
            "Actual menu key, label and preselected Enter option", "q/Esc leaves or goes back; Ctrl+C exits")

    # Setup error construction sites also remain visible even without an F1 hook.
    for path in ["crates/squad-cli/src/wizard.rs", "crates/squad-tui/src/wizard.rs"] + [str(path.relative_to(ROOT)) for path in sorted((ROOT / "crates/squad-cli/src/wizard").rglob("*.rs"))]:
        text = read(path)
        for offset, expression in call_sites(text, r"(?:return Err|\.map_err|\.ok_or)\("):
            for message in re.findall(r'"((?:[^"\\]|\\.)*)"', expression):
                line = text[:offset].count("\n") + 1
                add(f"setup/{Path(path).stem}/{line}/{message[:30]}", f"{path}:{line}: {message}",
                    "none/generic key or model message", "registered key/model help; F1 hook needs owner change",
                    "Partial: step controls; see widget handoff", "Esc or Ctrl+C; see source-specific diagnostic")

    # Literal terminal reasons and dynamic-reason assignments are both recorded.
    for source in sorted((ROOT / "crates/squad-core/src/router").rglob("*.rs")):
        text = source.read_text()
        for match in re.finditer(r"(?:\.terminal_reason\s*=\s*|terminal_reason:\s*)(.*?);", text, re.S):
            expression = re.sub(r'\.expect\("[^"\n]*"\)', "", match.group(1))
            if expression.lstrip().startswith("None"):
                continue
            reasons = re.findall(r'"([a-z][a-z_]+)"', expression)
            line = text[:match.start()].count("\n") + 1
            for reason in reasons or ["dynamic reason (inspect assignment)"]:
                add(f"terminal/{source.stem}/{line}/{reason}", f"{source.relative_to(ROOT)}:{line}",
                    "mode topic + outcome; generic for reason", "mode + terminal_repair" if reason in read("crates/squad-tui/src/help/recovery.rs") else "mode + outcome; dynamic reason needs inspection",
                    "Partial: result actions and help/exit", "Leave result menu or Ctrl+C")

    # Follow literal callers of helpers that write dynamic terminal reasons.
    for source in sorted((ROOT / "crates/squad-core/src/router").rglob("*.rs")):
        text = source.read_text()
        helpers = re.findall(r"fn (\w+)\(([^)]*\breason:\s*(?:Option<)?&?str[^)]*)\)", text, re.S)
        for helper, _ in helpers:
            for offset, expression in call_sites(text, r"\b" + helper + r"\("):
                for reason in re.findall(r'"([a-z][a-z_]+)"', expression):
                    line = text[:offset].count("\n") + 1
                    add(f"terminal-call/{source.stem}/{line}/{reason}", f"{source.relative_to(ROOT)}:{line}: {helper}",
                        "mode + outcome; generic for reason", "mode + terminal_repair" if reason in read("crates/squad-tui/src/help/recovery.rs") else "mode + outcome; reason needs inspection",
                        "Partial: result actions and help/exit", "Leave result menu or Ctrl+C")

    # Static MCP error messages. Keep each source site, even if text repeats.
    for source in sorted((ROOT / "crates/squad-cli/src/mcp").rglob("*.rs")):
        text = source.read_text()
        pattern = r"(?:BackendError::new|ErrorData::[a-z_]+|return Err|rejection|\.map_err|\.ok_or|\.ok_or_else)\("
        for offset, expression in call_sites(text, pattern):
            head = text[offset:text.index("(", offset)]
            args = arguments(expression)
            message = args[1] if head == "BackendError::new" and len(args) > 1 else args[0]
            for message in message_literals(message):
                if not message or len(message) > 600:
                    continue
                line = text[:offset].count("\n") + 1
                add(f"mcp/{source.stem}/{line}", f"{source.relative_to(ROOT)}:{line}: {message}",
                    "none (headless CLI)", "none (headless CLI); docs/help/mcp.md repair guide", "No TUI footer; JSON/text response", "Client cancellation or process exit; no F1 surface")

    # A few errors are already structured JSON responses, rather than ErrorData.
    for source in sorted((ROOT / "crates/squad-cli/src/mcp").rglob("*.rs")):
        text = source.read_text().split("#[cfg(test)]", 1)[0]
        for offset, expression in call_sites(text, r"CallToolResult::structured_error\("):
            for message in re.findall(r'"message"\s*:\s*"((?:[^"\\]|\\.)*)"', expression):
                line = text[:offset].count("\n") + 1
                add(f"mcp/{source.stem}/{line}/json", f"{source.relative_to(ROOT)}:{line}: {message}",
                    "none (headless CLI)", "structured response with cause repair and recovery options",
                    "No TUI footer; JSON/text response", "Client cancellation or process exit")

    rows = list(dict.fromkeys(rows))
    return rows


def main():
    rows = discover()
    if "--json" in sys.argv:
        print(json.dumps(rows, ensure_ascii=False))
        return
    discovered = contracts(rows)
    if "--accept-contracts" in sys.argv:
        CONTRACTS.write_text(json.dumps(discovered, indent=2, ensure_ascii=False) + "\n")
    approved = json.loads(CONTRACTS.read_text())
    expected = {row["key"]: row for row in approved}
    actual = {row["key"]: row for row in discovered}
    missing = actual.keys() - expected.keys()
    removed = expected.keys() - actual.keys()
    changed = [key for key in actual.keys() & expected.keys() if actual[key]["sites"] != expected[key]["sites"]]
    if missing or removed or changed:
        raise SystemExit("Unreviewed help states: " + repr(sorted(missing)) + "\nRemoved help states: " + repr(sorted(removed)) + "\nChanged site counts: " + repr(sorted(changed)))
    if "--check" in sys.argv:
        print(f"{len(rows)} source sites match {len(approved)} approved help contracts")
        return
    rows = [covered(row) for row in rows]
    counts = {}
    for row in rows:
        category = row[0].split("/")[0]
        counts[category] = counts.get(category, 0) + 1
    header = ["# Code-derived help state inventory", "", "Generated by `python3 docs/help/audit.py`. Source sites are kept separately; repeated reasons may have multiple sites.", "", 
              "F1 before describes the integration base. F1 after describes this branch. A topic registry entry alone is not proof that its originating widget preserves state or exposes F1.", "",
              "This inventory includes dynamic terminal-reason assignment sites explicitly: their possible values are not closed enums. It does not claim those values are exhaustively enumerable. MCP rows are static error construction sites; propagated runtime messages are represented by protocol refusal rows.", "",
              f"Total source states/sites: {len(rows)}. " + "; ".join(f"{key}: {value}" for key, value in counts.items()) + ".", "",
              "| State | How reached / source | F1 before | F1 after | Footer names working keys? | Visible way out? |", "|---|---|---|---|---|---|"]
    OUT.write_text("\n".join(header + ["| " + " | ".join(row) + " |" for row in rows]) + "\n")
    print(f"{len(rows)} states/sites: {counts}")


def contracts(rows):
    """Freeze semantic identities, not line numbers. New literals require review."""
    result = {}
    for state, source, *_ in rows:
        kind = state.split("/")[0]
        cause = source.split(": ", 1)[1] if kind in {"setup", "mcp"} else ""
        key = state
        if kind in {"setup", "mcp"}:
            key = "/".join(state.split("/")[:2]) + "/" + hashlib.sha256(cause.encode()).hexdigest()[:16]
        elif kind in {"terminal", "terminal-call"}:
            key = "/".join(state.split("/")[:2] + state.split("/")[3:])
        sites = result.get(key, {}).get("sites", 0) + 1
        result[key] = {"key": key, "state": state, "cause": cause, "sites": sites}
    return [result[key] for key in sorted(result)]


def covered(row):
    state, source, before, after, keys, exit = row
    kind = state.split("/")[0]
    if kind == "detail":
        after = "Selected status answer from help/details.rs; searchable reference in its owning topic"
        keys = "Owning topic controls; detail/participant selection retained across F1"
    elif kind == "setup":
        after = "Step-specific help plus help/setup.rs cause repair; fatal terminal failures print CLI Fix instead"
        keys = "Step footer and help controls; validation/catalog wait has F1; no input sent from help"
        exit = "Esc closes help or goes back; Ctrl+C exits; fatal errors return to shell"
    elif kind == "mcp":
        after = "Headless response: cause-specific help/mcp.rs repair, structured recovery or task rejection options"
        keys = "No terminal footer; repair and options in response"
        exit = "Client cancellation or server process exit; cancel option is preselected in recovery"
    elif kind in {"terminal", "terminal-call"}:
        after = "Result topic + terminal_explanation: reason repair or preserved dynamic cause and save/export recovery"
        keys = "Result actions and F1; retained result selection"
    elif kind == "surface":
        after = after.removeprefix("none/generic; registered ")
        keys = "Context controls listed in topic; F1/? where interactive; fatal startup exits print repair"
        exit = "Esc closes help and restores originating state; Ctrl+C exits"
        if state == "surface/ThemePicker":
            after = "ThemePicker topic and retained preview; keys/layout dispatch and layering handoff remains mandatory."
            keys = "Picker controls are visible; help uses ThemePicker; close dispatch still needs keys lane"
            exit = "Exact help close remains blocked by theme dispatch; mandatory audit fails until integrated"
        elif state == "surface/MissingKey":
            after = "Inline key/configuration repair plus CLI Fix; no interactive F1 loop"
            keys = "Setup/doctor commands and exit on the failure screen"
        elif state == "surface/RoomLocked":
            after = "Inline owning-process/lock repair plus CLI Fix; no interactive F1 loop"
            keys = "Doctor command and exit on the failure screen"
        elif state == "surface/TooSmall":
            after = "Inline resize and exit answer; full help reader after resizing"
            keys = "Resize instruction and Ctrl+C exit, including a one-row terminal"
    return state, source, before, after, keys, exit


if __name__ == "__main__":
    main()
