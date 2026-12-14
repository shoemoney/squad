"""Read argv from strace execve/execveat records without splitting inside quoted settings."""
import json
import re


def exec_entries(raw):
    """Count entries once, resolving unfinished records before excluding failures."""
    entries, pending = [], {}
    for line in raw.splitlines():
        match = re.search(r'execve(?:at)?\((?:[^,]+,\s*)?"([^"]+)",\s*', line)
        if match:
            argv = line[match.end():]
            _, end = json.JSONDecoder().raw_decode(argv)
            entry = [match.group(1), argv, bool(re.search(r'\) = -1 \w+.*$', argv[end:]))]
            entries.append(entry)
            if '<unfinished ...>' in line:
                pending[line[:match.start()].strip()] = entry
        elif re.search(r'<\.\.\. execve(?:at)? resumed>', line):
            entry = pending.pop(re.split(r'<\.\.\. execve(?:at)? resumed>', line)[0].strip(), None)
            if entry is not None and re.search(r'\) = -1 \w+[^\n]*$', line):
                entry[2] = True
    for image, argv, failed in entries:
        if not failed:
            args, _ = json.JSONDecoder().raw_decode(argv)
            yield image, args[1:]


def observed_agy_execs(trace, binary):
    paths, unexpected = [], 0
    for image, args in exec_entries(trace.read_text(errors='replace')):
        if image != str(binary):
            continue
        if args in [['--version'], ['--help'], ['login', '--status'],
                    ['usage', '--json'], ['models']]:
            paths.append(' '.join(args))
        elif args[:2] == ['--input-format', 'stream-json']:
            paths.append('stream-json writer')
        else:
            unexpected += 1
    return paths, unexpected


def updater_detectors(trace, binary, squad=None, initial_args=None):
    """Identical on/off detectors, including successful execs of OTHER images.

    Raw syscall traces are ephemeral: retain only the log flag and counts.
    Known production argv are allowlisted; an updater cannot hide by changing path.
    """
    raw = trace.read_text(errors='replace')
    unexpected = 0
    for image, args in exec_entries(raw):
        if squad is not None and image == str(squad):
            continue
        # smoke::commit_sha stamps receipts before agy starts; this is a harness
        # exec, not an updater. Other git commands remain unexpected.
        if image == '/usr/bin/git' and args == ['rev-parse', 'HEAD']:
            continue
        known = args in [['--version'], ['--help'], ['login', '--status'],
                         ['usage', '--json'], ['models']]
        known |= args[:2] == ['--input-format', 'stream-json']
        known |= initial_args is not None and args == initial_args
        unexpected += int(image != str(binary) or not known)
    return {'updater_log': 'Spawned background update process' in raw,
            'unexpected_process_execs': unexpected}
