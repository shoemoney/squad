#!/usr/bin/env python3
"""A tiny fake OpenRouter for developing and screenshotting the Squad web front end. No money, no network.

It answers GET /api/v1/models (a priced list) and POST /api/v1/chat/completions (streamed server-sent events)
with plausible plans, attacks, rulings, debate turns and verdicts, chosen from the words in the prompt.
Python standard library only.

    python3 scripts/dev/mock-openrouter.py --port 8765            # then see scripts/dev/web-demo.sh
    MOCK_DELAY=0.03 MOCK_DUMP=/tmp/prompts python3 scripts/dev/mock-openrouter.py

Environment:
  MOCK_LEAD    seconds of silence before the first streamed word (default 0), to rehearse a long wait
  MOCK_DELAY   seconds between streamed chunks (default 0.03). 0 streams everything at once.
  MOCK_DUMP    folder; every request body is written there as JSON (to see what Squad really sends).
  MOCK_SMALL   comma list of model fragments given a 12,000 token window (shows the fit check on code runs).
  MOCK_LOG     file; one JSON line per chat request ({"model", "messages"}), so a test can read what was sent.
  MOCK_FAIL_ALWAYS comma list of model fragments that fail every call (permanent failure control).
  MOCK_FAIL    comma list of model fragments whose first writer call returns HTTP 500 (to see retries).
"""
import argparse, hashlib, json, os, re, sys, threading, time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

DELAY = float(os.environ.get("MOCK_DELAY", "0.03"))
LEAD = float(os.environ.get("MOCK_LEAD", "0"))  # seconds of silence before the first word, like a model that thinks first
DUMP = os.environ.get("MOCK_DUMP")
LOG = os.environ.get("MOCK_LOG")
SMALL = [f for f in os.environ.get("MOCK_SMALL", "").split(",") if f]
FAIL = [f for f in os.environ.get("MOCK_FAIL", "").split(",") if f]
FAIL_ALWAYS = [f for f in os.environ.get("MOCK_FAIL_ALWAYS", "").split(",") if f]
HITS = {}
TURN = [0]
LOCK = threading.Lock()

MODELS = [
    "~google/gemini-neon-latest", "~anthropic/claude-opus-latest", "~openai/gpt-sol-latest",
    "~x-ai/grok-latest", "~deepseek/deepseek-flash-latest", "~moonshotai/kimi-pro-latest",
    "~anthropic/claude-fable-latest", "~anthropic/claude-haiku-latest", "~qwen/qwen-max-latest", "~mistralai/mistral-large-latest",
]

PLAN = ["Product summary", "Decisions made", "Scope", "Users and key scenarios", "Functional requirements",
        "Non-functional requirements", "Technical design", "Phases and milestones", "Definition of done",
        "Testing plan", "Release and operations", "Risks", "Ready-to-code checklist"]
MASTER = ["Executive summary", "Source map", "Decisions and assumptions", "Scope", "Users, personas and key scenarios",
          "Functional requirements", "Non-functional requirements", "Architecture and technical design",
          "Phases and milestones", "Definition of done", "Testing and QA plan", "Release, deployment and operations",
          "Risks and mitigations", "Dependencies and open items", "Traceability matrix", "Ready-to-code checklist"]
REVIEW = ["Summary and verdict", "Architecture as it is", "Bugs", "Security", "Performance and speed",
          "Maintainability and architecture", "Test gaps", "Fix plan", "Definition of done"]
FEATURE = ["Feature summary", "Decisions made", "Existing code touched", "NEW components", "Integration plan",
           "Data and migration", "Tests", "Phases and milestones", "Definition of done", "Risks", "Ready-to-code checklist"]
DESIGN = ["Summary and verdict", "Scorecard", "Findings", "Not in evidence", "Fix plan", "Definition of done"]

LINES = [
    "{who} treats {topic} as the main promise: a person should reach a useful result in under a minute.",
    "The first release covers {topic} for one person on one device; sharing and teams come later.",
    "Every screen has one primary action, and the keyboard reaches all of it.",
    "Data stays on the device by default. Anything that leaves it is named on the screen before it is sent.",
    "Failures are explained in plain words with the next step, never a code alone.",
    "Each milestone ends with something a person can use, so a stop at any point still ships value.",
    "Load stays under two seconds on a mid-range phone; the budget is checked in the release gate.",
    "Open questions are listed rather than guessed, so the next reviewer sees what is still undecided.",
]


def h(text):
    return int(hashlib.sha1(text.encode()).hexdigest()[:8], 16)


def sections_for(prompt, master=False):
    low = prompt.lower()
    if "design review" in low or "screenshots" in low and "evidence pack" in low:
        return DESIGN
    if "code review" in low or "review of the repository" in low:
        return REVIEW
    if "plan a new feature" in low or "feature request" in low or "existing code" in low and "new components" in low:
        return FEATURE
    return MASTER if master else PLAN


def idea_of(prompt):
    for pat in (r"IDEA:\s*(.+)", r"idea[^\n]*:\s*\n+(.+)", r"Idea\s*\n+(.+)", r"The idea:\s*(.+)"):
        m = re.search(pat, prompt)
        if m:
            return m.group(1).strip()[:90]
    return "the idea"


def prd(title, names, who, topic):
    out = [f"# {title}", ""]
    for i, name in enumerate(names, 1):
        out.append(f"## {i}. {name}")
        out.append("")
        out.append(f"Section {i} sets out the {name.lower()} for {title}.")
        for k in range(3):
            out.append("")
            out.append(LINES[(h(who + name) + k * 3 + i) % len(LINES)].format(who=who, topic=topic))
        if "ready" in name.lower() or "definition" in name.lower():
            out.append("")
            out.append("- [ ] Every requirement above has a test that fails first")
            out.append("- [ ] The release gate passes on a clean checkout")
        out.append("")
    return "\n".join(out)


def findings(prompt, who):
    quotes = re.findall(r"(Section (\d+) sets out the [^\n]+? for [^\n.]+)\.", prompt)
    quotes = list(dict.fromkeys(quotes))  # (text, section number): a finding names the section its quote is in
    n = min(len(quotes), (h(who) % 6) + (0 if "kimi" in who else 2))
    if "deepseek" in who:
        n = 0  # one attacker finds nothing, so the whiff line is real
    kinds = ["CLARIFY", "EXPAND", "WRONG"]
    topics = ["Vague acceptance test", "Missing failure path", "Unstated limit", "Contradicts an earlier section",
              "Thin on data retention", "No owner for the migration", "Unclear first-run state", "Hand-wavy performance claim"]
    out = []
    for i in range(n):
        q, sec = quotes[(i * 2 + h(who)) % len(quotes)]
        out.append(f"### D{i + 1}. {topics[(h(who) + i) % len(topics)]}\n- Type: {kinds[(h(who) + i) % 3]}\n- Section: {sec}\n"
                   f"- Quote: \"{q}\"\n- Problem: The text says what but not how anyone checks it.\n- Fix: State the check, its threshold and who runs it.\n")
    return "\n".join(out) if out else "No problems worth reporting.\n"


def ruling(prompt):
    ids, cur = [], None
    for line in prompt.splitlines():
        m = re.match(r"--- Reviewer ([A-Z]) ---", line)
        if m:
            cur = m.group(1)
            continue
        d = re.match(r"#{2,4}\s*D(\d+)\.", line)
        if cur and d:
            ids.append(f"{cur}-D{d.group(1)}")
    rows = []
    for i, fid in enumerate(ids):
        verdict = ["ACCEPT", "REJECT", "ACCEPT", "ACCEPT", "REJECT"][i % 5]
        rows.append(f"| {fid} | {verdict} | {'Real gap, fixed in v2.' if verdict == 'ACCEPT' else 'The PRD already says this in section 4.'} |")
    sec = re.findall(r"^## (\d+)\. (.+)$", prompt, re.M)
    fix = sec[2] if len(sec) > 2 else ("3", "Scope")
    body = f"# Rulings\n| ID | Verdict | Reason |\n|---|---|---|\n" + "\n".join(rows) + "\n\n# Changed sections\n"
    body += f"## {fix[0]}. {fix[1]}\n\nPatched after the review: every acceptance test now names its check, its threshold and its owner. " + "The scope stays small on purpose. " * 6 + "\n"
    return body


def debate_turn(prompt, model):
    with LOCK:
        TURN[0] += 1
        side = "A" if TURN[0] % 2 else "B"
    pts = {
        "A": ["Tabs let every reader choose their own width, which is an accessibility feature and not a style choice.",
              "A file uses fewer bytes with tabs, and diffs stay clean when someone re-indents a block.",
              "Screen readers announce one tab as one unit, while four spaces are four separate characters."],
        "B": ["Spaces render the same in every editor, terminal and code review tool, so nobody sees a ragged page.",
              "Alignment inside a line, such as a table of arguments, only works if the indent is fixed width.",
              "Most large style guides picked spaces, so a newcomer meets the same layout in every project."],
    }[side]
    return " ".join(pts) + "\n\nSo the rule I would hold the team to: pick one, enforce it with a formatter, and stop arguing."


def verdict(prompt):
    m = re.search(r"Give (\d+) ROUND", prompt)
    n = int(m.group(1)) if m else 3
    rounds = "\n".join(f"ROUND {i}: A={5 + (i % 2)} B={7 - (i % 2)}" for i in range(1, n + 1))
    return (f"WINNER: B\n{rounds}\nSTRONGEST_A: A noticed that a tab is one unit for a screen reader, which the other side never answered.\n"
            "STRONGEST_B: B showed that alignment inside a line breaks with tabs, and that nobody could answer that.\n"
            "WOULD_CHANGE: Evidence that most teams view code in editors that let everyone pick the tab width.\n"
            "REASON: B answered every point A made and added one A could not meet. A's accessibility point was strong but stayed unanswered by B only because B moved the ground to alignment.")


def summary_text():
    return ("# Debate summary\n\n## Question and positions\nTabs or spaces for indentation.\n\n## Strongest arguments for A\n- Readers choose their own width.\n"
            "## Strongest arguments for B\n- Identical rendering everywhere.\n\n## Points both sides accepted\nNone\n\n## Still disputed\nWhether alignment matters more than width.\n\n"
            "## Claims worth checking\n- How many large style guides pick spaces.\n\n## The ruling and what would change it\nB won; evidence about editors would change it.\n\n"
            "## Questions for further research\n- Does tab width choice measurably help readers?\n")


def reply_for(body):
    model = body.get("model", "")
    msgs = body.get("messages", [])
    parts = []
    for m in msgs:
        c = m.get("content")
        if isinstance(c, list):
            c = "\n".join(p.get("text", "") for p in c if isinstance(p, dict))
        parts.append(c or "")
    user = parts[-1] if parts else ""
    allp = "\n".join(parts)
    who = model.split("/")[-1]
    if user.startswith("The PRD below must use exactly"):
        return prd("Repaired plan", PLAN, who, "the plan"), 0.0002
    if "JUDGE THIS DEBATE" in user:
        return verdict(user), 0.02
    if "WRITE THE RESEARCH SUMMARY" in user:
        return summary_text(), 0.02
    if "followed by the findings that independent reviewers made" in user:
        return ruling(user), 0.06
    if "report its most serious problems" in user:
        return findings(user, who), 0.012
    if "DEBATE QUESTION" in allp and "Debater" in allp:
        return debate_turn(allp, model), 0.004
    topic = idea_of(allp)
    names = sections_for(allp)
    # The combine: the leader model reads the drafts and writes the master PRD in the three-part answer.
    if "fable" in model or "ONE complete" in user or "Squad Leader" in allp[:4000] and "drafts" in allp.lower():
        master = sections_for(allp, master=True)
        return (f"# Analysis\nRead every draft; they agree on scope and differ on rollout and testing.\n# Master PRD\n{prd('Ultimate plan', master, 'Squad Leader', topic)}\n# Audit\nPASS\n", 0.05)
    return prd(f"{who.split('-')[0].title()} plan", names, who, topic), 0.01


class Handler(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def log_message(self, *a):
        pass

    def do_GET(self):
        if "/models" in self.path:
            data = [{
                "id": m, "name": m.split("/")[-1], "context_length": 12000 if any(f in m for f in SMALL) else 1000000,
                "pricing": {"prompt": "0.000001", "completion": "0.000004", "input_cache_read": "0.0000001", "input_cache_write": "0.00000125"},
                "top_provider": {"context_length": 12000 if any(f in m for f in SMALL) else 1000000, "max_completion_tokens": 128000},
                "supported_parameters": ["max_tokens", "reasoning"],
                "architecture": {"input_modalities": ["text", "image"]},
            } for m in MODELS]
            raw = json.dumps({"data": data}).encode()
            self.send_response(200)
            self.send_header("content-type", "application/json")
            self.send_header("content-length", str(len(raw)))
            self.end_headers()
            self.wfile.write(raw)
        else:
            self.send_error(404)

    def do_POST(self):
        n = int(self.headers.get("content-length") or 0)
        body = json.loads(self.rfile.read(n) or b"{}")
        if DUMP:
            os.makedirs(DUMP, exist_ok=True)
            with LOCK:
                k = len(os.listdir(DUMP))
            with open(os.path.join(DUMP, f"{k:03d}.json"), "w") as f:
                json.dump(body, f, indent=1)
        model = body.get("model", "")
        if LOG:
            with LOCK, open(LOG, "a") as f:
                f.write(json.dumps({"model": model, "messages": body.get("messages", [])}) + "\n")
        with LOCK:
            HITS[model] = HITS.get(model, 0) + 1
            first = HITS[model] == 1
        if (first and any(f in model for f in FAIL)) or any(f in model for f in FAIL_ALWAYS):
            raw = json.dumps({"error": {"message": "mock failure"}}).encode()
            self.send_response(500)
            self.send_header("content-type", "application/json")
            self.send_header("content-length", str(len(raw)))
            self.end_headers()
            self.wfile.write(raw)
            return
        text, cost = reply_for(body)
        self.send_response(200)
        self.send_header("content-type", "text/event-stream")
        self.send_header("connection", "close")
        self.end_headers()
        w = self.wfile
        w.write(b": OPENROUTER PROCESSING\n\n")
        w.flush()
        if LEAD:
            time.sleep(LEAD * (0.7 + (h(model) % 7) / 10))
        # A little reasoning first for some models, so the Thinking fold has something to show.
        if "opus" in model or "gemini" in model:
            for word in "Let me weigh the options and check the constraints before I commit to a structure. ".split(" "):
                w.write(f"data: {json.dumps({'choices': [{'delta': {'reasoning': word + ' '}}]})}\n\n".encode())
                w.flush(); time.sleep(DELAY)
        step = 48
        for i in range(0, len(text), step):
            chunk = text[i:i + step]
            w.write(f"data: {json.dumps({'model': 'vendor/served', 'choices': [{'delta': {'content': chunk}}]})}\n\n".encode())
            w.flush()
            # Test handshake: keep a writer live until the browser has actually
            # rendered its first content. Polling speed must not decide whether
            # an end-to-end test ever gets to observe a streaming panel.
            hold = os.environ.get("MOCK_STREAM_HOLD")
            deadline = time.monotonic() + 60
            while i == 0 and hold and os.path.exists(hold):
                if time.monotonic() >= deadline:
                    raise TimeoutError("browser did not release the mock stream")
                time.sleep(0.005)
            if DELAY:
                time.sleep(DELAY * (0.6 + (h(chunk) % 10) / 10))
        usage = {"prompt_tokens": 1200, "completion_tokens": max(60, len(text) // 4), "cost": cost}
        w.write(f"data: {json.dumps({'choices': [{'delta': {}, 'finish_reason': 'stop'}], 'usage': usage})}\n\ndata: [DONE]\n\n".encode())
        w.flush()


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--port", type=int, default=8765)
    args = ap.parse_args()
    srv = ThreadingHTTPServer(("127.0.0.1", args.port), Handler)
    print(f"mock OpenRouter on http://127.0.0.1:{srv.server_address[1]}/api/v1/ (delay {DELAY}s)", flush=True)  # --port 0 picks a free port
    try:
        srv.serve_forever()
    except KeyboardInterrupt:
        pass


if __name__ == "__main__":
    sys.exit(main())
