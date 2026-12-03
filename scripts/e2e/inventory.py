#!/usr/bin/env python3
"""Code-derived release inventory. --check is run by cargo test.

The compiled clap/registry walk is captured in cli-surface.json by
E2E_UPDATE_INVENTORY=1 cargo test -p squad-cli --test e2e_inventory every_parser.
This scanner supplements it with environment reads and palette literals.
Coverage is assigned explicitly in coverage.json; unknown features stay GAP.
"""
import argparse
import json
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[2]
HERE = Path(__file__).resolve().parent


def location(path, token):
    text = (ROOT / path).read_text()
    pos = text.find(token)
    return f"{path}:{text[:max(pos, 0)].count(chr(10)) + 1}"


def derive():
    rows = json.loads((HERE / 'cli-surface.json').read_text())
    for row in rows:
        identity = row['id']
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
        if identity.startswith('cli.arg.'):
            field = identity.rsplit('.', 1)[-1]
            args_text = (ROOT / path).read_text()
            field_match = re.search(r'\b' + re.escape(field) + r'\s*:', args_text)
            if field_match:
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
        row['source'] = location(path, token)
        if identity == 'cli.command.squad.setup':
            row['area'] = 'tui'
        if identity == 'cli.arg.squad.mcp_http':
            row['area'] = 'mcp-data'
    # Scan production Rust only. Include names in configuration schemas as well
    # as direct std::env reads: config reads from a captured environment map.
    envs = {}
    for path in sorted((ROOT / 'crates').glob('*/src/**/*.rs')):
        relative = str(path.relative_to(ROOT))
        if 'test' in path.name or path.parts[-3] == 'squad-test-support':
            continue
        text = path.read_text().split('#[cfg(test)]')[0]
        patterns = [r'"((?:SQUAD_|OPENROUTER_)[A-Z_]+)(?:\{[^"}]+\})?"',
                    r'(?:var|var_os)\(\s*"([A-Z][A-Z0-9_]+)"',
                    r'(?:get|env|xdg)\(\s*"(HOME|PATH|TERM|COLORTERM|COLORFGBG|NO_COLOR|FORCE_COLOR|CLICOLOR|CLICOLOR_FORCE|XDG_CONFIG_HOME|XDG_DATA_HOME|APPDATA|LOCALAPPDATA|EDITOR|VISUAL|LANG|LC_ALL|LC_CTYPE|SSH_TTY|SSH_CONNECTION|TMUX|TERM_PROGRAM)"']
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
        if name in ('SSH_CONNECTION', 'DISPLAY', 'WAYLAND_DISPLAY'):
            area = 'tui'
        if '/mcp/' in path:
            area = 'mcp-data'
        rows.append(dict(id='env.' + name, feature=name, area=area, source=location(path, token)))
    path = 'crates/squad-tui/src/palette.rs'
    text = (ROOT / path).read_text().split('#[cfg(test)]')[0]
    for title in re.findall(r'title: "([^"\n]+)"', text):
        rows.append(dict(id='tui.palette.' + re.sub(r'[^a-z0-9]+', '-', title.lower()).strip('-'), feature=title, area='tui', source=location(path, 'title: "' + title)))
    for source in sorted((ROOT / 'crates/squad-protocol/src/parser').glob('*.rs')):
        if 'test' in source.name:
            continue
        text = source.read_text().split('#[cfg(test)]')[0]
        for flag in sorted(set(re.findall(r'"(--[a-z][a-z-]*)"', text))):
            relative = str(source.relative_to(ROOT))
            rows.append(dict(id='cli.input.flag.' + flag[2:], feature='Human command option ' + flag,
                             area='cli', source=location(relative, '"' + flag + '"')))
    # Palette also derives one action per binding/slash/mode/setting.
    for row in list(rows):
        if row['id'].startswith(('tui.key.', 'tui.slash.', 'mode.', 'verb.', 'setting.')):
            rows.append(dict(id='tui.palette.' + row['id'], feature='Palette: ' + row['feature'], area='tui', source=location(path, 'pub fn from_app')))
    extras = {
        'cli.exit.0': ('Success', 'crates/squad-cli/src/main.rs', 'fn main'),
        'cli.exit.1': ('Operation failure or human intervention required', 'crates/squad-cli/src/send.rs', 'Progress::AwaitingHuman'),
        'cli.exit.2': ('Usage error', 'crates/squad-cli/src/args.rs', 'Exit codes:'),
        'cli.exit.3': ('Configuration or credentials', 'crates/squad-cli/src/explain.rs', 'pub fn exit_code'),
        'cli.exit.4': ('Storage or session failure', 'crates/squad-cli/src/explain.rs', 'pub fn exit_code'),
        'cli.exit.5': ('Provider unavailable', 'crates/squad-cli/src/explain.rs', 'pub fn exit_code'),
        'cli.exit.6': ('Budget refusal', 'crates/squad-cli/src/explain.rs', 'pub fn exit_code'),
        'cli.exit.130': ('Interrupted', 'crates/squad-cli/src/send.rs', 'Some(ErrorCode::WORK_CANCELLED)'),
        'cli.output.jsonl': ('Versioned JSON lines', 'crates/squad-cli/src/output.rs', 'pub struct Output'),
        'cli.output.markdown': ('Markdown export', 'crates/squad-cli/src/export.rs', 'pub fn'),
        'cli.output.text': ('Human text', 'crates/squad-cli/src/output.rs', 'pub struct Output'),
        'cli.resume': ('Resume newest, UUID or unique prefix', 'crates/squad-cli/src/sessions.rs', 'pub fn select'),
        'cli.precedence': ('Flag > process > selected config > default', 'crates/squad-protocol/src/config.rs', 'pub fn data_dir'),
        'cli.failover': ('Judge fallback after provider failure', 'crates/squad-core/src/router/blow_it_up.rs', ''),
        'cli.completions': ('Generate Bash, Zsh, Fish, PowerShell and Elvish completions', 'crates/squad-cli/src/args.rs', 'pub enum Command'),
        'cli.file.buslog': ('Private JSONL bus diagnostics', 'crates/squad-cli/src/buslog.rs', ''),
        'cli.file.logs': ('logs/squad.jsonl', 'crates/squad-cli/src/logging.rs', 'let logs'),
        'cli.file.theme': ('themes/<name>.toml', 'crates/squad-tui/src/theme.rs', ''),
        'tui.file.setup': ('Private setup configuration and atomic scratch files', 'crates/squad-cli/src/wizard.rs', '.squad-setup-'),
        'tui.file.preferences': ('menu-preferences.json', 'crates/squad-tui/src/guided.rs', 'menu-preferences.json'),
        'tui.file.chains': ('plan-chains.json', 'crates/squad-tui/src/plan_chain.rs', 'plan-chains.json'),
        'tui.file.save': ('Numbered and explicit Markdown saves', 'crates/squad-tui/src/save.rs', 'pub fn write_numbered'),
        'mcp-data.file.catalog': ('catalog/{models,hints,previous,hints-failed}.json and atomic scratch files', 'crates/squad-agents/src/catalog/mod.rs', 'fn read_cache'),
        'mcp-data.file.locks': ('main.lock, .startup.lock and startup receipts', 'crates/squad-cli/src/sessions.rs', '.startup.lock'),
        'mcp-data.file.sessions': ('sessions.db, sessions.lock, sessions/<id>/squad.db and SQLite WAL/SHM', 'crates/squad-cli/src/sessions.rs', 'fn select'),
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
    labels -= {'Fix', 'Most important next step'}
    for label in sorted(labels):
        rows.append(dict(id='cli.doctor.' + re.sub('[^a-z0-9]+', '-', label.lower()), feature='Doctor: ' + label, area='cli', source=location(path, label)))
    unique = {r['id']: r for r in rows}
    assert len(unique) == len(rows), 'duplicate feature ids'
    return sorted(rows, key=lambda r: r['id'])


def render(rows):
    coverage = json.loads((HERE / 'coverage.json').read_text())
    identities = {r['id'] for r in rows}
    assert not coverage.keys() - identities, f'coverage refers to removed features: {coverage.keys() - identities}'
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
        elif proof:
            proof = f'`scripts/e2e/suite.py::{proof}`'
        else:
            proof = 'GAP'
        feature = row['feature'].replace('|', '&#124;').replace('\n', ' ')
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
