#!/usr/bin/env python3
"""Blind, capped external PRD comparison. Explicit invocation spends OpenRouter money."""
import argparse
import json
import random
import re
import urllib.request
from pathlib import Path


def bundle(folder):
    files = sorted(folder.glob("*-*.prd.md"))
    # Compare the same completed writer stage even when a later stage was refused.
    writers = [p for p in files if re.search(r"-(gemini|gpt|grok|haiku|kimi)(?:-via-[^.]+)?\.prd\.md$", p.name)]
    texts = []
    for index, path in enumerate(writers):
        text = path.read_text()
        text = re.sub(r"(?i)\b(gemini|gpt|grok|haiku|kimi|muse|opus|openrouter|anthropic|openai|meta)\b", "[source]", text)
        texts.append(f"Document {index + 1}\n{text}")
    if not texts:
        raise ValueError("No completed writer PRDs; quality ranking unavailable")
    return "\n\n".join(texts)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("key_file", type=Path)
    parser.add_argument("a_folder", type=Path)
    parser.add_argument("b_folder", type=Path)
    parser.add_argument("evidence", type=Path)
    args = parser.parse_args()
    args.evidence.mkdir(parents=True, exist_ok=True)
    if (args.evidence / "response.json").exists():
        parser.error("Quality attempt already recorded; preserve it and choose another evidence folder")
    key = next(line.split("=", 1)[1].strip() for line in args.key_file.read_text().splitlines() if line.startswith("OPENROUTER_API_KEY="))
    arms = [("A", bundle(args.a_folder)), ("B", bundle(args.b_folder))]
    random.SystemRandom().shuffle(arms)
    system = (
        "You are an independent software PRD reviewer. Sources are blinded. Rank the two bundles by implementability, correctness, consistency, testable acceptance criteria, edge cases, migration and operations. "
        "Do not reward length alone; identify consequential omissions in shorter documents and needless verbosity in longer ones. "
        "Check the habit tracker request: mark/unmark per date, today's listing, seven-day history, ISO dates, local-date default, invalid dates, unknown habits, atomic saves and old JSON compatibility. "
        "Return JSON: winner (X, Y or tie), scores (X and Y 0-10), reasons, omissions. Compare completed writer PRDs only; make no claim about later stages."
    )
    user = f"BUNDLE X\n{arms[0][1]}\n\nBUNDLE Y\n{arms[1][1]}"
    # Conservative character bound at the explicit $/M caps, including every output token.
    worst = (len(system) + len(user) + 2048) * .15 / 1_000_000 + 1200 * .6 / 1_000_000
    if worst >= .10:
        parser.error("Quality request would exceed $0.10; choose smaller matched evidence or exit")
    body = {"model": "google/gemini-2.5-flash-lite", "messages": [{"role": "system", "content": system}, {"role": "user", "content": user}], "max_tokens": 1200, "temperature": 0, "reasoning": {"enabled": False}, "response_format": {"type": "json_object"}, "usage": {"include": True}, "provider": {"max_price": {"prompt": .15, "completion": .6}}}
    (args.evidence / "request.json").write_text(json.dumps(body, indent=2))
    (args.evidence / "blind-map.json").write_text(json.dumps({"X": arms[0][0], "Y": arms[1][0], "worstUsd": worst}))
    request = urllib.request.Request("https://openrouter.ai/api/v1/chat/completions", data=json.dumps(body).encode(), headers={"Authorization": "Bearer " + key, "Content-Type": "application/json"})
    with urllib.request.urlopen(request, timeout=240) as response:
        raw = response.read()
    (args.evidence / "response.json").write_bytes(raw)
    result = json.loads(raw)
    usage = result.get("usage", {})
    print(json.dumps({"actualUsd": usage.get("cost"), "worstUsd": worst, "blindMap": {"X": arms[0][0], "Y": arms[1][0]}, "ranking": result.get("choices", [{}])[0].get("message", {}).get("content")}))
    print("Next: 1. Inspect the blinded ranking and omissions (recommended). 2. Export the actual cost to the pair record. 3. Exit.")


if __name__ == "__main__":
    main()
