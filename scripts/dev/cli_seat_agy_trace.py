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
