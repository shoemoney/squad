#!/usr/bin/env python3
"""Code-derived release inventory. --check is run by cargo test.

The compiled clap/registry walk is captured in cli-surface.json by
E2E_UPDATE_INVENTORY=1 cargo test -p squad-cli --test e2e_inventory every_parser.
This scanner supplements it with environment reads and palette literals.
Coverage is assigned explicitly in coverage.json; unknown features stay GAP.
"""
import argparse
import html
import json
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[2]
HERE = Path(__file__).resolve().parent
NOT_APPLICABLE = {
    'env.APPDATA': 'Windows is not a supported platform; this variable selects Windows-only paths.',
    'env.LOCALAPPDATA': 'Windows is not a supported platform; this variable selects Windows-only paths.',
}


def location(path, token):
    text = (ROOT / path).read_text()
    pos = text.find(token)
    return f"{path}:{text[:max(pos, 0)].count(chr(10)) + 1}"


def is_test_source(path):
    stem = path.stem
    return ('squad-test-support' in path.parts or 'tests' in path.parts
            or stem in ('test', 'tests') or stem.startswith('test_')
            or stem.endswith(('_test', '_tests')))


def derive():
    rows = json.loads((HERE / 'cli-surface.json').read_text())
    for row in rows:
        identity = row['id']
        if identity in ('cli.value.squad.completions.shell.powershell',
                        'cli.value.squad.completions.shell.elvish'):
            row['feature'] += ' (generate when advertised; otherwise exit 2 with supported shells and help)'
        if identity.startswith('mode.'):
            path, token = 'crates/squad-protocol/src/contest.rs', '"' + identity[5:] + '"'
        elif identity.startswith('verb.'):
            path, token = 'crates/squad-protocol/src/parser/types.rs', '"' + identity.split('.')[-1] + '"'
        elif identity.startswith('setting.'):
            path, token = 'crates/squad-protocol/src/parser/types.rs', 'pub const VARIABLE_INVENTORY'
        elif identity.startswith('tui.slash.'):
            path, token = 'crates/squad-protocol/src/parser/parser.rs', '"/' + identity.split('.')[-1] + '"'
        elif identity.startswith('tui.key.'):
            path, token = 'crates/squad-tui/src/help/bindings.rs', 'pub const BINDINGS'
        else:
            path, token = 'crates/squad-cli/src/args.rs', 'pub struct Cli'
        if identity.startswith(('cli.arg.', 'cli.value.')):
            field = identity.split('.')[-2] if identity.startswith('cli.value.') else identity.rsplit('.', 1)[-1]
            args_text = (ROOT / path).read_text()
            field_match = re.search(r'\b' + re.escape(field) + r'\s*:', args_text)
            if '.export.' in identity and field in ('output', 'id'):
                token = 'clap::Arg::new("' + field + '")'
            elif field_match:
                token = args_text[field_match.start():field_match.end()]
            elif '.export.' in identity:
                token = 'fn augment_args(command:'
        elif identity.startswith('cli.command.'):
            command = identity.rsplit('.', 1)[-1]
            if '.export.' in identity:
                token = 'fn scopes()'
            elif command != 'squad':
                variant = ''.join(word.title() for word in command.split('-'))
                args_text = (ROOT / path).read_text()
                variant_match = re.search(r'^    ' + re.escape(variant) + r'\b', args_text, re.M)
                if variant_match:
                    token = variant_match[0]
        if '.sessions.' in identity and identity.startswith(('cli.command.', 'cli.arg.', 'cli.value.')):
            session_source = (ROOT / path).read_text().split('pub enum SessionCommand', 1)[1]
            field = identity.rsplit('.', 1)[-1]
            command = identity.split('.sessions.', 1)[1].split('.')[0].title()
            specific = re.search(r'^    ' + re.escape(command) + r'\s*\{.*?^    \}',session_source,re.M|re.S)
            region = specific[0] if specific else session_source
            scoped = re.search(r'\b' + re.escape(field) + r'\s*:', region) if identity.startswith('cli.arg.') else None
            variant = re.search(r'^    ' + re.escape(field.title()) + r'\b', session_source, re.M) if identity.startswith('cli.command.') else None
            token = scoped[0] if scoped else variant[0] if variant else 'pub enum SessionCommand'
            # Field names can also occur in SendArgs or ThemeCommand.
            if scoped or variant:
                prefix = (ROOT / path).read_text().split('pub enum SessionCommand', 1)[0] + 'pub enum SessionCommand'
                offset = len(prefix) + ((specific.start() if specific else 0) + scoped.start() if scoped else variant.start())
                row['source'] = f'{path}:{(ROOT / path).read_text()[:offset].count(chr(10)) + 1}'
                continue_source = True
            else:
                continue_source = False
        else:
            continue_source = False
        if not continue_source:
            row['source'] = location(path, token)
        if identity in ('cli.command.squad', 'cli.command.squad.setup') or identity in (
                'cli.arg.squad.theme', 'cli.arg.squad.expert', 'cli.arg.squad.guided'):
            row['area'] = 'tui'
        if identity == 'cli.arg.squad.mcp_http':
            row['area'] = 'mcp-data'
    # Scan production Rust only. Include names in configuration schemas as well
    # as direct std::env reads: config reads from a captured environment map.
    envs = {}
    for path in sorted((ROOT / 'crates').glob('*/src/**/*.rs')):
        relative = path.relative_to(ROOT).as_posix()
        if is_test_source(path):
            continue
        text = path.read_text().split('#[cfg(test)]')[0]
        patterns = [r'"((?:SQUAD_|OPENROUTER_)[A-Z0-9_]+)(?:\{[^"}]+\})?"',
                    r'(?:var|var_os)\(\s*"([A-Z][A-Z0-9_]+)"',
                    r'(?:get|env|xdg)\(\s*"(HOME|PATH|TERM|COLORTERM|COLORFGBG|NO_COLOR|FORCE_COLOR|CLICOLOR|CLICOLOR_FORCE|XDG_CONFIG_HOME|XDG_DATA_HOME|APPDATA|LOCALAPPDATA|EDITOR|VISUAL|LANG|LC_ALL|LC_CTYPE|SSH_TTY|SSH_CONNECTION|TMUX|TERM_PROGRAM)"']
        for alias in re.findall(r'let (\w+)\s*=\s*\|[^|]*\|\s*env\(', text):
            patterns.append(r'\b' + re.escape(alias) + r'\(\s*"([A-Z][A-Z0-9_]+)"')
        for domain, key in re.findall(r'\.args\(\[\s*"read"\s*,\s*"([^"]+)"\s*,\s*"([^"]+)"\s*\]\)', text):
            rows.append(dict(id=f'tui.setting.{domain}.{key}', feature=f'OS preference {domain}/{key}',
                             area='tui', source=location(relative, '"' + key + '"')))
        for pattern in patterns:
            for match in re.finditer(pattern, text):
                name = match[1]
                if name.endswith('_'):
                    name += '<NICK>'
                config_source = 'crates/squad-protocol/src/config.rs'
                if name not in envs or (relative == config_source and envs[name][0] != config_source):
                    envs[name] = (relative, match[0])
    for row in rows:
        if row['id'].startswith('setting.'):
            envs['SQUAD_' + row['id'][8:]] = ('crates/squad-protocol/src/config.rs', 'format!("SQUAD_{}"')
    envs.pop('SQUAD_<NICK>', None)
    for name, (path, token) in sorted(envs.items()):
        area = 'tui' if '/squad-tui/' in path else 'cli'
        if name in ('SSH_CONNECTION', 'DISPLAY', 'WAYLAND_DISPLAY', 'SQUAD_BANNERS',
                    'SQUAD_FX', 'SQUAD_FX_DEBUG', 'SQUAD_TIPS'):
            area = 'tui'
        if name == 'SQUAD_PLAIN':
            area = 'cli'
        if '/mcp/' in path:
            area = 'mcp-data'
        rows.append(dict(id='env.' + name, feature=name, area=area, source=location(path, token)))
    path = 'crates/squad-tui/src/palette.rs'
    text = (ROOT / path).read_text().split('#[cfg(test)]')[0]
    for title in re.findall(r'title: "([^"\n]+)"', text):
        rows.append(dict(id='tui.palette.' + re.sub(r'[^a-z0-9]+', '-', title.lower()).strip('-'), feature=title, area='tui', source=location(path, 'title: "' + title)))
    for source in sorted((ROOT / 'crates/squad-protocol/src/parser').glob('*.rs')):
        if is_test_source(source):
            continue
        text = source.read_text().split('#[cfg(test)]')[0]
        for flag in sorted(set(re.findall(r'"(--[a-z][a-z-]*)"', text))):
            relative = source.relative_to(ROOT).as_posix()
            rows.append(dict(id='cli.input.flag.' + flag[2:], feature='Human command option ' + flag,
                             area='cli', source=location(relative, '"' + flag + '"')))
    # Public MCP tools and their wire argument names are delegated, but still
    # belong in the master inventory. IDs follow tools, not internal type names.
    types_path = 'crates/squad-cli/src/mcp/types.rs'
    types_text = (ROOT / types_path).read_text().split('#[cfg(test)]')[0]
    argument_fields, aliases = {}, {}
    for structure, body in re.findall(r'pub struct (\w+)\s*\{([^}]*)\}', types_text):
        argument_fields[structure] = re.findall(r'pub (\w+)\s*:', body)
        aliases[structure] = re.findall(r'#\[serde\(alias\s*=\s*"([^"\n]+)"\)\]', body)
    for wrapper, inner in re.findall(r'pub struct (\w+)\(pub (\w+)\)', types_text):
        argument_fields[wrapper] = argument_fields.get(inner, [])
        aliases[wrapper] = aliases.get(inner, [])
    path = 'crates/squad-cli/src/mcp/mod.rs'
    text = (ROOT / path).read_text().split('#[cfg(test)]')[0]
    for match in re.finditer(r'#\[tool\((.*?)\)\]\s*(?:pub\s+)?async fn (\w+)\s*\((.*?)\)\s*->', text, re.S):
        override = re.search(r'\bname\s*=\s*"([^"\n]+)"', match[1])
        name = override[1] if override else match[2]
        rows.append(dict(id='mcp-data.tool.' + name, feature=name, area='mcp-data',
                         source=location(path, 'async fn ' + match[2])))
        argument_type = re.search(r'Parameters<(?:types::)?(\w+)>', match[3])
        if argument_type:
            structure = argument_type[1]
            for field in argument_fields.get(structure, []):
                rows.append(dict(id=f'mcp-data.argument.{name}.{field}', feature=f'{name}: {field}',
                                 area='mcp-data', source=location(types_path, 'pub struct ' + structure)))
            for alias in aliases.get(structure, []):
                rows.append(dict(id=f'mcp-data.alias.{name}.{alias}', feature=f'{name}: {alias}',
                                 area='mcp-data', source=location(types_path, 'pub struct ' + structure)))
    handler = text.split('impl ServerHandler for SquadMcp', 1)[1].split('\n}', 1)[0]
    rpc_names = {'get_info': 'initialize', 'call_tool': 'tools.call', 'get_task': 'tasks.get',
                 'update_task': 'tasks.update', 'cancel_task': 'tasks.cancel'}
    for name in re.findall(r'(?:async )?fn (\w+)\(', handler):
        wire_name = rpc_names.get(name, name)
        rows.append(dict(id='mcp-data.rpc.' + wire_name, feature=wire_name, area='mcp-data',
                         source=location(path, 'fn ' + name + '(')))
    rows.append(dict(id='mcp-data.rpc.tools.list', feature='tools/list generated by the tool router',
                     area='mcp-data', source=location(path, '#[tool_handler')))
    help_path = 'crates/squad-tui/src/help/mod.rs'
    help_text = (ROOT / help_path).read_text()
    contexts = re.search(r'contexts!\s*\{(.*?)\n}', help_text, re.S)[1]
    for context in re.findall(r'^\s*(\w+)\s*=>', contexts, re.M):
        rows.append(dict(id='tui.palette.help.' + context, feature='Help: ' + context, area='tui',
                         source=location(help_path, context + ' =>')))
    bindings_text = (ROOT / 'crates/squad-tui/src/help/bindings.rs').read_text()
    mouse_keys = re.findall(r'key:\s*"([^"\n]+)",\s*code:\s*KeyCode::Null', bindings_text)
    # Match the palette's exclusions: setup, palette recursion, help aliases and
    # mouse gestures are real keys, but are not runnable palette actions.
    for row in list(rows):
        if row['id'].startswith('tui.key.') and (
                re.search(r'\.(?:Palette|Setup)\.', row['id'])
                or row['id'].endswith('.Help.?')
                or any(row['id'].endswith('.' + key) for key in mouse_keys)):
            continue
        if row['id'].startswith(('tui.key.', 'tui.slash.', 'mode.', 'verb.', 'setting.')):
            rows.append(dict(id='tui.palette.' + row['id'], feature='Palette: ' + row['feature'], area='tui', source=location('crates/squad-tui/src/palette.rs', 'pub fn from_app')))
    # Session picker dispatch is intentionally separate from the room binding
    # registry. Walk its literal keys and edit states rather than missing new
    # modal actions when that registry stays unchanged.
    picker_path = 'crates/squad-tui/src/session_picker.rs'
    picker = (ROOT / picker_path).read_text().split('#[cfg(test)]')[0]
    picker_keys = {}
    for match in re.finditer(r"KeyCode::(?:Char\('([^']+)'\)|F\((\d+)\)|((?!Char\b)[A-Z][A-Za-z]+))", picker):
        key = match[1] or ('F' + match[2] if match[2] else match[3])
        guard = picker[match.end():].split('\n', 1)[0]
        if match[1] and 'KeyModifiers::CONTROL' in guard:
            key = 'Ctrl+' + key
        picker_keys.setdefault(key, match[0])
    if 'Event::Paste' in picker:
        picker_keys['Paste'] = 'Event::Paste'
    if re.search(r'KeyCode::Char\(\w+\)', picker):
        picker_keys['Text'] = re.search(r'KeyCode::Char\(\w+\)', picker)[0]
    for key, token in picker_keys.items():
        rows.append(dict(id='tui.session-picker.key.' + key, feature='Session picker key: ' + key,
                         area='tui', source=location(picker_path, token)))
    if 'pub enum PickerEdit' in picker:
        states = picker.split('pub enum PickerEdit', 1)[1].split('pub struct SessionPicker', 1)[0]
        for state in re.findall(r'^    ([A-Z]\w*)(?:,|\s*\{)', states, re.M):
            rows.append(dict(id='tui.session-picker.state.' + state.lower(), feature='Session picker: ' + state,
                             area='tui', source=location(picker_path, '    ' + state)))
    for label in sorted(set(re.findall(r'"(Keep(?: \(recommended\))?|Delete conversation[^"\n]*)"', picker))):
        rows.append(dict(id='tui.session-picker.delete-choice.' + re.sub('[^a-z0-9]+', '-', label.split(' (recommended)', 1)[0].lower()),
                         feature='Session delete choice: ' + label, area='tui', source=location(picker_path, '"' + label + '"')))
    extras = {
        'cli.exit.0': ('Success', 'crates/squad-cli/src/main.rs', 'fn main'),
        'cli.exit.1': ('Operation failure or human intervention required', 'crates/squad-cli/src/send.rs', 'Progress::AwaitingHuman'),
        'cli.exit.2': ('Usage error', 'crates/squad-cli/src/args.rs', 'Exit codes:'),
        'cli.exit.3': ('Configuration or credentials', 'crates/squad-cli/src/explain.rs', 'pub fn exit_code'),
        'cli.exit.4': ('Storage or session failure', 'crates/squad-cli/src/explain.rs', 'pub fn exit_code'),
        'cli.exit.5': ('Provider unavailable', 'crates/squad-cli/src/explain.rs', 'pub fn exit_code'),
        'cli.exit.6': ('Budget refusal', 'crates/squad-cli/src/explain.rs', 'pub fn exit_code'),
        'cli.exit.7': ('Account daily free quota paused; reset and resume information retained', 'crates/squad-cli/src/send.rs', 'return Ok(7)'),
        'cli.quota.pause-resume': ('Quota text/JSON/quiet channels and saved-output resume contract', 'crates/squad-cli/src/output.rs', 'pub fn free_quota'),
        'cli.output.notices': ('JSON and quiet suppress writer and upgrade prose while human notices remain visible', 'crates/squad-cli/src/main.rs', 'let mut writer_notice'),
        'cli.exit.130': ('Interrupted', 'crates/squad-cli/src/send.rs', 'Some(ErrorCode::WORK_CANCELLED)'),
        'cli.output.jsonl': ('Versioned JSON lines', 'crates/squad-cli/src/output.rs', 'pub struct Output'),
        'cli.output.markdown': ('Markdown export', 'crates/squad-cli/src/export.rs', 'pub fn'),
        'cli.output.text': ('Human text', 'crates/squad-cli/src/output.rs', 'pub struct Output'),
        'cli.non-tty': ('Refuse fullscreen startup without a TTY, before configuration or storage', 'crates/squad-cli/src/main.rs', 'Full-screen UI unavailable'),
        'cli.resume': ('Resume newest, UUID or unique prefix', 'crates/squad-cli/src/sessions.rs', 'pub fn select'),
        'cli.sessions.rename-validation': ('Rename saved sessions without rewriting conversation history; validate names and IDs', 'crates/squad-cli/src/sessions.rs', 'pub fn rename'),
        'cli.sessions.delete-confirmation': ('Terminal delete confirmation, safe Enter default and explicit --yes for scripts/JSON', 'crates/squad-cli/src/main.rs', 'if !yes {'),
        'cli.sessions.delete-refusals': ('Refuse missing/ambiguous selectors and sessions held by another room', 'crates/squad-cli/src/sessions.rs', 'pub fn delete'),
        'cli.sessions.delete-retention': ('Retain daily spend and external exports; remove session files only with --with-files', 'crates/squad-cli/src/sessions.rs', 'pub fn delete'),
        'cli.precedence': ('Flag > process > selected config > default', 'crates/squad-protocol/src/config.rs', 'pub fn data_dir'),
        'cli.failover': ('Judge fallback after provider failure', 'crates/squad-core/src/router/blow_it_up.rs', ''),
        'cli.completions': ('Generate Bash, Zsh, Fish, PowerShell and Elvish completions', 'crates/squad-cli/src/args.rs', 'pub enum Command'),
        'cli.file.buslog': ('Private JSONL bus diagnostics', 'crates/squad-cli/src/buslog.rs', ''),
        'cli.file.logs': ('logs/squad.jsonl', 'crates/squad-cli/src/logging.rs', 'let logs'),
        'cli.file.theme': ('themes/<name>.toml', 'crates/squad-tui/src/theme/data.rs', 'pub fn starter'),
        'tui.file.setup': ('Private setup configuration and atomic scratch files', 'crates/squad-cli/src/wizard.rs', '.squad-setup-'),
        'tui.file.preferences': ('menu-preferences.json', 'crates/squad-tui/src/guided.rs', 'menu-preferences.json'),
        'tui.file.chains': ('plan-chains.json', 'crates/squad-tui/src/plan_chain.rs', 'plan-chains.json'),
        'tui.file.save': ('Numbered and explicit Markdown saves', 'crates/squad-tui/src/save.rs', 'pub fn write_numbered'),
        'mcp-data.file.catalog': ('catalog/{models,hints,previous,hints-failed}.json and atomic scratch files', 'crates/squad-agents/src/catalog/mod.rs', 'fn read_cache'),
        'mcp-data.file.locks': ('main.lock, .startup.lock and startup receipts', 'crates/squad-cli/src/sessions.rs', '.startup.lock'),
        'mcp-data.file.probes': ('Private .squad-write-check-<uuid> probes, removed after the check', 'crates/squad-core/src/room.rs', 'pub fn check_writable'),
        'mcp-data.file.sessions': ('sessions.db, sessions.lock, sessions/<id>/squad.db and SQLite WAL/SHM', 'crates/squad-cli/src/sessions.rs', 'fn select'),
        'mcp-data.file.retired-ledger': ('deleted-sessions/<id>/ledger.db retains daily accounting after conversation deletion', 'crates/squad-cli/src/sessions.rs', 'let archive = root.join("deleted-sessions")'),
        'mcp-data.file.session-tombstone': ('sessions/<id>/.deleted receipt and session_lifecycle tombstone prevent resurrection', 'crates/squad-store/src/session_lifecycle.rs', 'pub fn is_deleted'),
        'mcp-data.file.roster': ('session-roster.json and atomic temporary file', 'crates/squad-cli/src/sessions.rs', 'session-roster.json'),
        'mcp-data.file.migration': ('session-migration, backups and recovery receipts', 'crates/squad-cli/src/sessions.rs', 'session-migration'),
        'mcp-data.file.results': ('Saved contest Markdown and JSON results', 'crates/squad-cli/src/plan.rs', 'saved'),
    }
    for identity, (feature, path, token) in extras.items():
        if not (ROOT / path).exists():
            path = 'crates/squad-cli/src/main.rs'
        rows.append(dict(id=identity, feature=feature, area='mcp-data' if identity.startswith('mcp-data.') else 'tui' if identity.startswith('tui.') else 'cli', source=location(path, token)))
    # Doctor checks use literal labels in the actual report implementation.
    path = 'crates/squad-cli/src/doctor.rs'
    text = (ROOT / path).read_text().split('#[cfg(test)]')[0]
    labels = set(re.findall(r'"([A-Z][A-Za-z /-]+): (?:PASS|FAIL|\{)', text))
    labels.update(['Configuration', 'Credential presence', 'Data directory', 'Diagnostics', 'Model resolution', 'Logging', 'Terminal capabilities', 'Online checks', 'OpenRouter reachability', 'OpenRouter key validity', 'Store integrity', 'Daily accounting', 'Model identity', 'Storage', 'CENSUS_PASSES', 'Prompt pack'])
    labels -= {'Fix', 'Most important next step', 'Data directory is not writable'}
    for label in sorted(labels):
        origin = 'crates/squad-cli/src/main.rs' if label == 'Online checks' else path
        rows.append(dict(id='cli.doctor.' + re.sub('[^a-z0-9]+', '-', label.lower()), feature='Doctor: ' + label, area='cli', source=location(origin, label)))
    unique = {r['id']: r for r in rows}
    assert len(unique) == len(rows), 'duplicate feature ids'
    validate_palette_origins(rows)
    return sorted(rows, key=lambda r: r['id'])


def validate_palette_origins(rows):
    for row in rows:
        if row['id'].startswith('tui.palette.') and not row['id'].startswith('tui.palette.help.'):
            assert row['source'].startswith('crates/squad-tui/src/palette.rs:'), 'palette origin is outside palette.rs'


def render(rows):
    coverage = json.loads((HERE / 'coverage.json').read_text())
    identities = {r['id'] for r in rows}
    assert not coverage.keys() - identities, f'coverage refers to removed features: {coverage.keys() - identities}'
    assert not NOT_APPLICABLE.keys() - identities, 'platform exclusions refer to removed features'
    assert not coverage.keys() & NOT_APPLICABLE.keys(), 'excluded features cannot claim test proof'
    from suite import CASES
    assert not set(coverage.values()) - CASES.keys(), 'coverage names a missing process test'
    lines = ['# End-to-end release feature inventory', '',
             'Generated from the compiled argument parser and registries plus production source reads.',
             'Regenerate: see [runner instructions](../../scripts/e2e/README.md). GAP is never counted as proof.',
             'The process runner reports actual PASS/FAIL/XFAIL/GAP separately from this coverage assignment.',
             'TUI and MCP/data evidence is owned by the linked sibling inventories.', '',
             '| ID | Feature | Defined at | Owner | End-to-end proof |',
             '| --- | --- | --- | --- | --- |']
    for row in rows:
        identity, area = row['id'], row['area']
        proof = coverage.get(identity)
        if area != 'cli':
            file = 'features-tui.md' if area == 'tui' else 'features-mcp-data.md'
            proof = f'[{area} owner evidence]({file})'
        elif identity in NOT_APPLICABLE:
            proof = 'not applicable: ' + NOT_APPLICABLE[identity]
        elif proof:
            proof = f'`scripts/e2e/suite.py::{proof}`'
        else:
            proof = 'GAP'
        feature = html.escape(row['feature']).replace('|', '&#124;').replace('\n', ' ')
        source, line = row['source'].rsplit(':', 1)
        if area != 'cli':
            lines.append(f'| `{identity}` | — | — | {area} | {proof} |')
            continue
        lines.append(f'| `{identity}` | {feature} | [{row["source"]}](../../{source}#L{line}) | {area} | {proof} |')
    return '\n'.join(lines) + '\n'


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    rows = derive()
    output = render(rows)
    target = ROOT / 'docs/e2e/FEATURES.md'
    if args.check:
        if not target.exists() or target.read_text() != output:
            print('Inventory stale: run python3 scripts/e2e/inventory.py', file=sys.stderr)
            return 1
    else:
        target.write_text(output)
    print(f'{len(rows)} code-derived features')
    return 0


if __name__ == '__main__':
    sys.exit(main())
