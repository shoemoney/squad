"""The fake OpenRouter, plus an answer for the leader's question call (MOCK_ASK=none finds no disagreement)."""
import importlib.util
import json
import os
from pathlib import Path

spec = importlib.util.spec_from_file_location("mock", Path(__file__).resolve().parents[3] / "scripts/dev/mock-openrouter.py")
mock = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mock)


def option(label, means, votes):
    return {"label": label, "means": means, "plans": [f"plan-{c}.prd" for c in "abcdef"[:votes]]}


QUESTIONS = [
    {"question": "Should it work without an account?", "why_first": "Most plans kept it on the phone.", "options": [
        option("No account", "Nothing to sign up for, but a lost phone loses the data.", 4),
        option("Optional account", "Backups survive a new phone, but a server must run.", 2)]},
    {"question": "Who can change a shared plot?", "why_first": "It is the simplest rule.", "options": [
        option("Everyone on the plot", "Easy to start, but work can be undone.", 3),
        option("Each neighbour owns beds", "No surprises, but helping needs permission. <img src=x>", 2)]},
]

reply_for = mock.reply_for


def reply_with_questions(body):
    text = json.dumps(body.get("messages", []))
    if "most important disagreements" in text:
        found = [] if os.environ.get("MOCK_ASK") == "none" else QUESTIONS
        return json.dumps({"questions": found}), 0.02
    return reply_for(body)


mock.reply_for = reply_with_questions
mock.main()
