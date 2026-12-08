"""Summarize Samply native samples using its presymbolicated sidecar.

Use the final six seconds of the launch probe (the repeated resize phase).
Shares weight samples by threadCPUDelta, not by time asleep in a syscall.
"""
import collections
import gzip
import json
import sys

profile = json.load(gzip.open(sys.argv[1]))
symbols = json.load(open(sys.argv[2]))
names = {
    library["debug_name"]: {
        address: symbols["string_table"][library["symbol_table"][index]["symbol"]]
        if index is not None else "UNKNOWN"
        for address, index in library["known_addresses"]
    }
    for library in symbols["data"]
}
end = max(max(thread["samples"]["time"], default=0) for thread in profile["threads"])
self_cost = collections.Counter()
inclusive = collections.Counter()
total = 0
count = 0
for thread in profile["threads"]:
    def frame_name(index):
        function = thread["frameTable"]["func"][index]
        resource = thread["funcTable"]["resource"][function]
        library = profile["libs"][thread["resourceTable"]["lib"][resource]]["debugName"]
        address = thread["frameTable"]["address"][index]
        fallback = library + ":" + thread["stringArray"][thread["funcTable"]["name"][function]]
        return names.get(library, {}).get(address, fallback)

    for stack, stamp, delta in zip(thread["samples"]["stack"], thread["samples"]["time"], thread["samples"]["threadCPUDelta"]):
        if stack is None or not delta or stamp < end - 6000:
            continue
        total += delta
        count += 1
        self_cost[frame_name(thread["stackTable"]["frame"][stack])] += delta
        seen = set()
        while stack is not None:
            seen.add(frame_name(thread["stackTable"]["frame"][stack]))
            stack = thread["stackTable"]["prefix"][stack]
        for name in seen:
            inclusive[name] += delta

print(f"window_ms={end - 6000:.3f}..{end:.3f} cpu_us={total} nonzero_cpu_samples={count}")
for title, costs in (("SELF", self_cost), ("INCLUSIVE", inclusive)):
    print(title)
    for name, cost in costs.most_common(25):
        print(f"{cost / total * 100:.2f}% {name}")
