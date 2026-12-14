"""Read argv from strace execve records without splitting inside quoted settings."""
import json
import re


def observed_agy_execs(trace, binary):
    paths, unexpected = [], 0
    for line in trace.read_text(errors='replace').splitlines():
        match = re.search(r'execve\("([^"]+)",\s*', line)
        if not match or match.group(1) != str(binary):
            continue
        args, _ = json.JSONDecoder().raw_decode(line[match.end():])
        args = args[1:]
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
    for line in raw.splitlines():
        match = re.search(r'execve\("([^"]+)",\s*', line)
        if not match or not line.rstrip().endswith('= 0'):
            continue
        image = match.group(1)
        if squad is not None and image == str(squad):
            continue
        args, _ = json.JSONDecoder().raw_decode(line[match.end():])
        args = args[1:]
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
