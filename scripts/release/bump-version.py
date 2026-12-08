#!/usr/bin/env python3
"""Lockstep release edits. Historical reports, media and migration fixtures stay intact.

--check NEW_VERSION works on a dirty candidate and validates all current claims,
not just occurrences of the immediately previous version. Mutating and dry-run
modes require a clean index AND worktree, including untracked files. An equal
version is refused (so rerunning cannot add another changelog section).
Requires Python 3.10+, matching the release runners; no third-party modules.
"""
import argparse
from datetime import datetime, timezone
from pathlib import Path
import re
import subprocess

VERSION = r"(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-([0-9A-Za-z.-]+))?(?:\+([0-9A-Za-z.-]+))?"
TOKEN = r"(?<![\w./-])v?\d+\.\d+\.\d+(?:-[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?"


def version(text):
    match = re.fullmatch(VERSION, text)
    if not match:
        raise ValueError(f"Invalid SemVer: {text}")
    major, minor, patch, pre, build = match.groups()
    for group in (pre, build):
        if group is not None and any(not part for part in group.split('.')):
            raise ValueError(f"Invalid SemVer: {text}")
    parts = []
    for part in (pre or '').split('.') if pre else []:
        if part.isdigit() and len(part) > 1 and part[0] == '0':
            raise ValueError(f"Invalid numeric prerelease: {text}")
        parts.append((0, int(part)) if part.isdigit() else (1, part))
    return (int(major), int(minor), int(patch), pre is None, tuple(parts))


def tracked():
    return subprocess.check_output(['git', 'ls-files', '-z']).decode().split('\0')[:-1]


def current_line(path, line):
    # Versioned evidence, release runbooks/plans and recordings describe real
    # previous executions, not the version of the source being prepared.
    if path.startswith(('docs/reports/', 'docs/media/', 'docs/plans/',
                        'docs/install-proof/', 'docs/release-notes/', 'docs/demo/')):
        return False
    if path == 'docs/install.md' and 'Source instructions below' in line:
        return True
    if path.startswith('docs/release/'):
        return 'current branch reports' in line.lower()
    if path == 'README.md':
        if any(s in line for s in ('badge/version-', 'this branch reports',
                   'What’s new in', "What's new in", 'validation:',
                   'formula, currently', '#whats-new-in-', '#what’s-new-in-')):
            return True
    # Other living docs: require a current-version claim, not a bare version.
    return bool(re.search(r'(?i)(?:\bcurrent (?:version|release|branch)|\bthis .*?(?:branch|version)|\bbranch reports|\blatest release|\bv?\d+\.\d+\.\d+ is (?:out|current|available))', line))


def replace_claim(line, new):
    line = re.sub(r'(?<=badge/version-)[\d.]+(?:--[A-Za-z0-9.]+)?', new.replace('-', '--'), line)
    # Link destinations describe evidence; update visible prose independently.
    return ''.join(part if part.startswith('](') else re.sub(
        TOKEN, lambda m: ('v' if m[0].startswith('v') else '') + new, part)
        for part in re.split(r'(\]\([^)]*\))', line))


def roff_version(value):
    return value.replace('-', r'\-')


def stable_install_pin(path, line, new):
    if path != 'docs/install.md' or not version(new)[3]:
        return None
    match = re.search(r'^bash install\.sh --version (v\S+)\s*$', line)
    if not match:
        match = re.search(r'^curl -fSLO https://github\.com/shoemoney/squad/releases/download/(v[^/]+)/', line)
    return match


def validate(files, new):
    errors = []
    root = files['Cargo.toml']
    if workspace_version(root) != new:
        errors.append('Cargo.toml: workspace version mismatch')
    for name, text in files.items():
        if name == 'Cargo.toml':
            for value in re.findall(r'^squad-[^\n]+version = "([^"]+)"', text, re.M):
                if value != new:
                    errors.append(f'{name}: stale internal dependency {value}')
        elif name.endswith('/Cargo.toml') and name.startswith('crates/'):
            if not re.search(r'^version\.workspace\s*=\s*true', text, re.M):
                if not re.search(r'^version\s*=\s*"' + re.escape(new) + '"', text, re.M):
                    errors.append(f'{name}: package version does not match')
        elif name == 'Cargo.lock':
            for value in re.findall(r'name = "squad-[^"]+"\nversion = "([^"]+)"', text):
                if value != new:
                    errors.append(f'{name}: stale workspace entry {value}')
        if name.endswith('.md'):
            for number, line in enumerate(text.splitlines(), 1):
                pin = stable_install_pin(name, line, new)
                if pin and pin[1] != f'v{new}':
                    errors.append(f'{name}:{number}: stale stable install pin {pin[1]}')
                if current_line(name, line):
                    normalized = line.replace('--', '-') if 'badge/version-' in line else line
                    badge = re.search(r'badge/version-([^/]+)-blue', normalized)
                    if badge and badge[1] != new:
                        errors.append(f'{name}:{number}: stale version badge {badge[1]}')
                    normalized = re.sub(r'\]\([^)]*\)', '', normalized)
                    for value in re.findall(TOKEN, normalized):
                        if value.removeprefix('v') != new:
                            errors.append(f'{name}:{number}: stale current version {value}')
        if name.endswith(('.snap', '.rs')):
            for number, line in enumerate(text.splitlines(), 1):
                for match in re.finditer(r'\bsquad (' + TOKEN + ')', line):
                    if match[1].removeprefix('v') != new:
                        errors.append(f'{name}:{number}: stale CLI version expectation {match[1]}')
        if name == 'dist/cli/squad.1':
            if f'"squad {new}"' not in text or f'.SH VERSION\nv{roff_version(new)}\n' not in text:
                errors.append(f'{name}: stale generated manual version')
        # A literal application version in a shipping notice is always suspect.
        # Migration markers and historical compatibility tests are not notices.
        if name.startswith('crates/') and name.endswith('.rs') and '/src/' in name:
            for number, line in enumerate(text.splitlines(), 1):
                if re.search(r'"Squad \d+\.\d+\.\d+', line):
                    errors.append(f'{name}:{number}: use CARGO_PKG_VERSION or versionless notice')
    if len(re.findall(r'^## \[' + re.escape(new) + r'\] - \d{4}-\d{2}-\d{2}$', files['CHANGELOG.md'], re.M)) != 1:
        errors.append('CHANGELOG.md: missing dated release section')
    if errors:
        raise ValueError('\n'.join(errors))


def workspace_version(text):
    section = re.search(r'^\[workspace\.package\]\n(.*?)(?=^\[|\Z)', text, re.M | re.S)
    return re.search(r'^version\s*=\s*"([^"]+)"', section[1], re.M)[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('new_version')
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument('--dry-run', action='store_true')
    mode.add_argument('--check', action='store_true')
    args = parser.parse_args()
    new = args.new_version
    target = version(new)
    paths = [p for p in tracked() if p in ('Cargo.toml', 'Cargo.lock', 'CHANGELOG.md', 'dist/cli/squad.1')
             or p.endswith(('.md', '.snap', '.rs')) or (p.startswith('crates/') and p.endswith('/Cargo.toml'))]
    files = {p: Path(p).read_text() for p in paths}
    old = workspace_version(files['Cargo.toml'])
    if args.check:
        validate(files, new)
        print(f'Current-version checks passed: {new}')
        return
    if subprocess.check_output(['git', 'status', '--porcelain', '--untracked-files=all']):
        raise ValueError('Refusing a dirty tree (including untracked files)')
    if target <= version(old):
        raise ValueError(f'{new} must be greater than {old}; no files changed')
    result = dict(files)
    for path, text in files.items():
        if path == 'Cargo.toml':
            text = re.sub(r'(^\[workspace\.package\]\n.*?^version\s*=\s*")[^"]+"',
                          lambda m: m[1] + new + '"', text, count=1, flags=re.M | re.S)
            text = re.sub(r'(^squad-[^\n]+version = ")[^"]+"',
                          lambda m: m[1] + new + '"', text, flags=re.M)
        elif path.startswith('crates/') and path.endswith('/Cargo.toml'):
            text = re.sub(r'(^version\s*=\s*")' + re.escape(old) + '"', lambda m: m[1] + new + '"', text, flags=re.M)
        elif path == 'Cargo.lock':
            text = re.sub(r'(name = "squad-[^"]+"\nversion = ")[^"]+"', lambda m: m[1] + new + '"', text)
        elif path == 'CHANGELOG.md':
            date = datetime.now(timezone.utc).strftime('%Y-%m-%d')
            heading = f'## [{new}] - {date}'
            if re.search(r'^## \[?Unreleased\]?\s*$', text, re.M | re.I):
                text = re.sub(r'^## \[?Unreleased\]?\s*$', heading, text, count=1, flags=re.M | re.I)
            else:
                top = re.search(r'^## ([^\n]+)$', text, re.M)
                if not top or re.match(r'\[?\d+\.\d+\.\d+', top[1]):
                    raise ValueError('Add an Unreleased section; refusing to rewrite dated release history')
                text = text[:top.start()] + heading + text[top.end():]
        elif path.endswith('.md'):
            lines = []
            for line in text.splitlines(keepends=True):
                pin = stable_install_pin(path, line, new)
                if pin:
                    line = line[:pin.start(1)] + f'v{new}' + line[pin.end(1):]
                elif current_line(path, line):
                    line = replace_claim(line, new)
                lines.append(line)
            text = ''.join(lines)
            if path == 'README.md':
                status = 'prerelease-orange' if '-' in new.split('+')[0] else 'stable-green'
                text = re.sub(r'badge/status-(?:prerelease-orange|stable-green)',
                              'badge/status-' + status, text)
        elif path.endswith('.snap'):
            text = text.replace(old, new)
        elif path == 'dist/cli/squad.1':
            text = text.replace(f'"squad {old}"', f'"squad {new}"').replace(
                f'.SH VERSION\nv{roff_version(old)}\n', f'.SH VERSION\nv{roff_version(new)}\n')
        elif path.endswith('.rs'):
            # Only literal current CLI output assertions; semantic version
            # upgrade/downgrade fixtures must retain their historical ordering.
            text = text.replace(f'squad {old}', f'squad {new}')
        result[path] = text
    validate(result, new)
    for path in sorted(result):
        if result[path] != files[path]:
            print(path)
            if not args.dry_run:
                Path(path).write_text(result[path])


if __name__ == '__main__':
    try:
        main()
    except ValueError as error:
        raise SystemExit(str(error)) from error
