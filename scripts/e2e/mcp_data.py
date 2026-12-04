#!/usr/bin/env python3
"""Binary-only MCP/data gate. No inherited credentials, packages or provider access.

SQUAD_E2E_FIXTURE selects the repository's mock_openrouter executable.
SQUAD_E2E_V080 selects the checksum-verified release executable (see fetch-v080.py).
SQUAD_E2E_RESULT selects the JSON report destination. Missing prerequisites fail.
"""
import asyncio
import contextlib
import codecs
import contextvars
import hashlib
import fcntl
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
import math
import os
from pathlib import Path
import random
import re
import shutil
import sqlite3
import struct
import sys
import tempfile
import termios
import threading
import time
import urllib.error
import urllib.request
import urllib.parse
import uuid
import unicodedata
from datetime import date, datetime
from inventory_mcp_data import LATER_DUPLICATE_IDS, inventory_rows, report_contracts
import artifact_identity
import case_resources

ROOT = Path(__file__).resolve().parents[2]
PROTOCOL = "2025-11-25"
CURRENT_SCHEMA = int(re.search(r"CURRENT_VERSION: i64 = (\d+)", (ROOT / "crates/squad-store/src/schema.rs").read_text())[1])
DIRECT = ["squad_negative_nancy", "squad_blow_it_up", "squad_tournament",
          "squad_grill", "squad_forge"]
LEGACY = ["squad_roster", "squad_ask", "squad_tournament_start",
          "squad_contest_confirm", "squad_contest_cancel", "squad_contest_status",
          "squad_contest_result", "squad_contests_list", "squad_result_read"]
BINARY = None
SOURCE_BINARY = None
SNAPSHOT = None
FIXTURE = None
COMPANION = None
PINS = {}
ARTIFACT_HEADER = {}
COMPANION_TEST_NAMES = set()
TRANSPORT_RESULTS = {}
NEGATIVE_CHECKS = []
DELETE_SAFETY_EVIDENCE = []
RESULTS = {}
EXPECTED_FAILURES = {}
RELEASE_EVIDENCE = {}
ACTIVE_FEATURE = contextvars.ContextVar("active_feature", default="unknown")
OUTPUT_PROOFS = {}
INVENTORY_TEXT = None
REPORT_CONTRACTS = report_contracts()


class NeedsDevBuild(Exception):
    pass


def check(condition, message):
    if not condition:
        raise AssertionError(message)


def transport_gate(statuses):
    if set(statuses) != {"stdio", "http"}:
        return "FAIL"
    if all(value == "PASS" for value in statuses.values()):
        return "PASS"
    if any(value == "FAIL" for value in statuses.values()):
        return "FAIL"
    if any(value == "NEEDS_DEV_BUILD" for value in statuses.values()):
        return "NEEDS_DEV_BUILD"
    return "FAIL"


async def prove_transports(feature, function):
    statuses = {}
    for transport in ("stdio", "http"):
        try:
            await function(transport)
            statuses[transport] = {"status":"PASS"}
        except NeedsDevBuild as error:
            statuses[transport] = {"status":"NEEDS_DEV_BUILD", "detail":str(error)}
        except Exception as error:
            statuses[transport] = {"status":"FAIL", "detail":str(error)}
    TRANSPORT_RESULTS[feature] = statuses
    outcome = transport_gate({key:value["status"] for key,value in statuses.items()})
    if outcome == "NEEDS_DEV_BUILD":
        raise NeedsDevBuild(str(statuses))
    check(outcome == "PASS", "transport proof failed: " + str(statuses))


def output_proof(field, structure=None):
    suffix = re.sub(r"(?<!^)(?=[A-Z])", "_", field).lower().replace("_", "-")
    if structure == "task":
        suffix = field.lower().replace("_", "-")
    identifier = f"mcp-output-{structure}-{suffix}" if structure else "mcp-output-" + field.lower().replace("_", "-")
    OUTPUT_PROOFS.setdefault(identifier, set()).add(ACTIVE_FEATURE.get())


def numeric(value):
    return type(value) in (int, float) and math.isfinite(value) and value >= 0


def timestamp(value):
    check(isinstance(value, str) and datetime.fromisoformat(value.replace("Z", "+00:00")).tzinfo is not None,
          "timestamp has no timezone")


def validate_report_type(value, kind):
    """Wire types plus independent equality with durable report bytes below."""
    kind = kind.strip()
    generic = re.fullmatch(r"(?:\w+::)*(\w+)<(.*)>", kind)
    if generic:
        outer, inner = generic.groups()
        if outer == "Option":
            if value is not None:
                validate_report_type(value, inner)
            return
        if outer == "Vec":
            check(isinstance(value, list), f"nested report {kind} is not an array")
            for entry in value:
                validate_report_type(entry, inner)
            return
        if outer in ("BTreeMap", "HashMap"):
            check(isinstance(value, dict), "nested report map is not an object")
            for entry in value.values():
                validate_report_type(entry, inner.split(",", 1)[1])
            return
    if kind in REPORT_CONTRACTS:
        check(isinstance(value, dict), f"nested {kind} not an object")
        check(not {"savedResultPath", "questionEventId", "tieKey"}.intersection(value),
              "public report exposed a private locator or tie-break seed")
        fields = REPORT_CONTRACTS[kind][1]
        known = set()
        for field, field_type, _ in fields:
            camel = re.sub(r"_([a-z])", lambda m: m[1].upper(), field)
            wire = field if field in value else camel
            known.add(wire)
            if wire not in value:
                continue  # omitted optional/default fields earn no observation
            validate_report_type(value[wire], field_type)
            output_proof(field, kind.lower())
        check(not set(value) - known, f"unlisted nested {kind} wire keys: {set(value) - known}")
    elif kind in ("String", "Text", "MemberNick", "EventId", "ContestId", "WorkId"):
        check(isinstance(value, str), f"nested {kind} not text")
        if kind.endswith("Id"):
            uuid.UUID(value)
    elif re.fullmatch(r"u\d+|usize", kind):
        check(type(value) is int and value >= 0, f"nested {kind} not an unsigned integer")
    elif kind == "bool":
        check(type(value) is bool, "nested report flag not Boolean")
    elif re.fullmatch(r"f\d+", kind):
        check(type(value) in (int, float) and math.isfinite(value), "nested report amount not finite")
    elif kind.rsplit("::", 1)[-1] in ("Severity", "Likelihood", "ReasonStatus", "RebuttalStatus", "VectorStatus"):
        variants = {
            "Severity": {"critical", "high", "medium", "low"},
            "Likelihood": {"likely", "possible", "unlikely"},
            "ReasonStatus": {"fixed_by_revision", "survived", "new_after_revision"},
            "RebuttalStatus": {"unruled_kept", "survived", "weakened"},
            "VectorStatus": {"killed", "contested", "standing", "unchallenged"},
        }
        check(value in variants[kind.rsplit("::", 1)[-1]], "unknown nested report lifecycle enum")


def compare_public_report(actual, durable):
    """All evidence survives; private locators disappear; IDs have a bijective public alias."""
    aliases, originals = {}, {}
    hidden = {"savedResultPath", "questionEventId", "tieKey"}

    def alias(public, private):
        check(isinstance(public, str) and re.fullmatch(r"source-[1-9]\d*", public), "invalid public evidence label")
        check(aliases.setdefault(private, public) == public, "one evidence source acquired two labels")
        check(originals.setdefault(public, private) == private, "two evidence sources share a label")

    def compare(public, private):
        if isinstance(private, dict):
            check(isinstance(public, dict) and set(public) == set(private) - hidden,
                  "public report lost evidence fields or exposed private fields")
            for key in public:
                if key == "vectorId":
                    alias(public[key], private[key])
                elif key == "sourceVectorIds":
                    check(len(public[key]) == len(private[key]), "source evidence lost")
                    for p, d in zip(public[key], private[key]):
                        alias(p, d)
                else:
                    compare(public[key], private[key])
        elif isinstance(private, list):
            check(isinstance(public, list) and len(public) == len(private), "report list changed during serialization")
            for p, d in zip(public, private):
                compare(p, d)
        else:
            check(public == private, "MCP report value differs from durable artifact")

    compare(actual, durable)


def validate_options(options, recovery=False):
    check(isinstance(options, list) and options, "recovery options missing")
    output_proof("options")
    if recovery:
        output_proof("options", "recoverydecision")
    for option in options:
        check(isinstance(option, dict) and isinstance(option.get("label"), str) and option["label"], "option label missing")
        output_proof("label")
        if recovery:
            output_proof("label", "recoveryoption")
        for field in ("description", "action", "key"):
            if field in option:
                check(isinstance(option[field], str) and option[field], f"invalid option {field}")
                output_proof(field)
                if recovery:
                    output_proof(field, "recoveryoption")
        if "selected" in option:
            check(type(option["selected"]) is bool, "option selection is not Boolean")
            output_proof("selected")
            if recovery:
                output_proof("selected", "recoveryoption")
        if option.get("entryTokens") is not None:
            check(type(option["entryTokens"]) is int and 256 <= option["entryTokens"] <= 8192, "invalid recovery entry ceiling")
            output_proof("entryTokens", "recoveryoption")
        if option.get("draft") is not None:
            check(isinstance(option["draft"], str) and option["draft"], "empty recovery draft")
            output_proof("draft", "recoveryoption")
        if "call" in option:
            call = option["call"]
            check(isinstance(call, dict) and call.get("name") in DIRECT + LEGACY, "suggestion names an unknown tool")
            check(isinstance(call.get("arguments"), dict), "suggestion arguments missing")
            check("max_usd" not in call["arguments"], "suggestion reused paid authorization")
            for field in ("call", "name", "arguments"):
                output_proof(field)
            for field, value in call["arguments"].items():
                if value is None:
                    continue
                if field in ("subject", "path", "focus"):
                    check(isinstance(value, str) and value, "empty suggested material")
                    output_proof(field)
                elif field == "members":
                    check(isinstance(value, list) and len(value) == len(set(value)), "invalid suggested roster")
                    output_proof(field)
                elif field == "rounds":
                    check(type(value) is int and 1 <= value <= 10, "invalid suggested rounds")
                    output_proof(field)
        if "steps" in option:
            check(isinstance(option["steps"], list) and option["steps"], "empty recovery steps")
            output_proof("steps")
            for step in option["steps"]:
                check(isinstance(step, dict) and step, "invalid recovery step")
                for field in ("command", "action"):
                    if field in step:
                        check(isinstance(step[field], str) and step[field], "empty recovery command/action")
                        output_proof(field)


def validate_delivery(value):
    def observe(field, valid):
        check(valid, "invalid/missing delivery field: " + field)
        output_proof(field)
    if value.get("code") == "RESPONSE_TRUNCATED":
        observe("code", True)
        observe("truncated", value.get("truncated") is True)
        observe("result_id", isinstance(value.get("result_id"), str) and bool(uuid.UUID(value["result_id"])))
        observe("total_bytes", type(value.get("total_bytes")) is int and value["total_bytes"] > 0)
        observe("expires_in_seconds", value.get("expires_in_seconds") == 300)
        observe("encoding", value.get("encoding") == "utf-8-json")
        observe("next_call", "next_call" in value and value.get("next_call") == {"name":"squad_result_read","arguments":{"result_id":value["result_id"],"offset":0}})
    if "data" in value:
        observe("data", isinstance(value.get("data"),str) and len(value["data"].encode()) <= 4096)
        observe("result_id", isinstance(value.get("result_id"),str) and bool(uuid.UUID(value["result_id"])))
        observe("offset", type(value.get("offset")) is int and value["offset"] >= 0)
        observe("total_bytes", type(value.get("total_bytes")) is int and value["total_bytes"] >= 0)
        observe("next_offset", value.get("next_offset") == value["offset"] + len(value["data"].encode()))
        observe("done", type(value.get("done")) is bool and value["done"] == (value["next_offset"] == value["total_bytes"]))
        observe("encoding", value.get("encoding") == "utf-8-json")
        observe("next_call", "next_call" in value and value.get("next_call") == (None if value["done"] else {"name":"squad_result_read","arguments":{"result_id":value["result_id"],"offset":value["next_offset"]}}))
    if "freeQuota" in value:
        observe("freeQuota", isinstance(value["freeQuota"],dict))
        check(value["freeQuota"].get("next_call") == {"name":"squad_contest_status","arguments":{"run_id":value["runId"]}}, "quota recovery call mismatch")
        output_proof("next_call")
        output_proof("run_id")
        check(value["freeQuota"].get("code") == "FREE_QUOTA_EXHAUSTED", "quota code missing")
        validate_delivery(value["freeQuota"])
        output_proof("code", "freequota")
        output_proof("reset_at", "freequota")
    if value.get("code") == "FREE_QUOTA_EXHAUSTED":
        observe("code", True)
        timestamp(value.get("reset_at"))
        observe("reset_at", isinstance(value.get("reset_at"),str))
        observe("paid_continuation", value.get("paid_continuation") is False)
        options = value.get("options",[])
        observe("options", len(options) == 2 and {o.get("action") for o in options} == {"wait_until", "cancel"})
        observe("at", any(o.get("action") == "wait_until" and o.get("at") == value["reset_at"] for o in options))
        observe("tool", any(o.get("action") == "cancel" and o.get("tool") == "squad_contest_cancel" for o in options))
    if "result_recovery" in value:
        recovery = value["result_recovery"]
        observe("result_recovery", isinstance(recovery,dict))
        observe("durable_mcp", recovery.get("durable_mcp") is False)
        observe("task_retention_seconds", recovery.get("task_retention_seconds") == 300)
        observe("instructions", all(fragment in recovery.get("instructions", "") for fragment in (
            "Save this complete answer", "cannot be fetched through MCP after task expiry", "server restart",
            "MCP-only clients need their own saved copy", "Repeating a review starts new potentially paid work", "fresh authorization")))
        observe("report_path", recovery.get("report_path") == value.get("report_path") and isinstance(recovery.get("report_path"),str))

async def delivery_case(transport, quota=False):
    with tempfile.TemporaryDirectory(prefix="squad-delivery-") as directory:
        async with Provider() as provider:
            with BillingProxy(provider, delivery="quota" if quota else "large") as wire:
                async with Server(directory, provider, transport) as server:
                    run = await server.tool("squad_ask", {"prompt":"Explain only delivery", "participants":["member0"]})
                    marker = None
                    for _ in range(300):
                        value = await server.tool("squad_contest_status", {"run_id":run["runId"]})
                        if quota and "freeQuota" in value:
                            break
                        if not quota and value.get("truncated"):
                            marker = value
                            break
                        await asyncio.sleep(.02)
                    else:
                        raise AssertionError("delivery contract never observed")
                    if quota:
                        check(value["freeQuota"]["code"] == "FREE_QUOTA_EXHAUSTED", "quota code missing")
                        before = len(wire.posts)
                        refusal = await server.tool("squad_grill", {"subject":"Review this plan", "members":["member0","member1"]}, error=True)
                        check(refusal.get("code") == "FREE_QUOTA_EXHAUSTED", "direct quota refusal missing")
                        check(refusal.get("reset_at") == value["freeQuota"]["reset_at"], "direct reset differs")
                        check(len(wire.posts) == before, "quota refusal dispatched work")
                        await server.tool("squad_contest_cancel", {"run_id":run["runId"]})
                    else:
                        check(marker.get("code") == "RESPONSE_TRUNCATED", "truncation code missing")
                        joined = ""
                        call = marker["next_call"]
                        before = len(wire.posts)
                        while True:
                            chunk = await server.tool(call["name"],call["arguments"])
                            joined += chunk["data"]
                            if chunk["done"]: break
                            call = chunk["next_call"]
                        original = json.loads(joined)
                        check(json.loads(original["content"][0]["text"]) == original["structuredContent"], "joined mirrors disagree")
                        check(len(wire.posts) == before, "reading started generation")


def validate_output(value, home):
    """Independent field contracts; observed fields earn proof only if the case passes."""
    global INVENTORY_TEXT
    validate_delivery(value)
    if INVENTORY_TEXT is None:
        INVENTORY_TEXT = (ROOT / "docs/e2e/features-mcp-data.md").read_text()
    for key in value:
        identifier = "mcp-output-" + key.lower().replace("_", "-")
        check(f"| `{identifier}` |" in INVENTORY_TEXT, f"unlisted structured output field: {identifier}")
    if "billingNotices" in value:
        notices=value["billingNotices"]
        check(isinstance(notices,list),"billingNotices must be an array")
        output_proof("billingNotices")
        for notice in notices:
            check(isinstance(notice,dict),"billing notice must be an object")
            check(notice.get("code") in ("BILLING_CONSERVATIVE_FINALIZATION","BILLING_CORRECTION_OVER_LIMIT","BILLING_COST_CORRECTED"),"unknown retained billing notice")
            check(isinstance(notice.get("text"),str) and notice["text"],"billing notice text missing")
            uuid.UUID(notice["eventId"]);timestamp(notice["acceptedAt"])
            output_proof("eventId");output_proof("acceptedAt")
    if "room" in value:
        check(value["room"] == "main", "unknown room identity")
        output_proof("room")
    if "trophies" in value:
        check(isinstance(value["trophies"], dict) and all(type(n) is int and n >= 0 for n in value["trophies"].values()),
              "invalid trophy counts")
        output_proof("trophies")
    for field in ("summary", "message", "fix", "reservationPolicy", "juryRule", "phase"):
        if value.get(field) is not None:
            check(isinstance(value[field], str) and value[field], f"empty {field}")
            output_proof(field)
    if "code" in value:
        check(isinstance(value["code"], str) and re.fullmatch(r"[A-Z_0-9]+", value["code"]), "invalid refusal code")
        output_proof("code")
    if "status" in value:
        check(value["status"] in ("COMPLETE", "PARTIAL", "FAILED", "STOPPED", "running", "complete", "completed",
                                  "pending_confirmation", "blocked_by_free_quota", "cancelled", "failed", "expired", "stopped"), "unknown run status")
        output_proof("status")
    for field in ("runId", "contestId"):
        if value.get(field) is not None:
            uuid.UUID(value[field])
            output_proof(field)
    for field in ("estimatedUsd", "reservedUsd", "worstCaseUsd", "max_usd", "worst_case_usd", "round", "replay", "votingCalls", "modelCalls"):
        if value.get(field) is not None:
            check(numeric(value[field]), f"invalid {field}")
            output_proof(field)
    if value.get("expiresAt") is not None:
        timestamp(value["expiresAt"])
        output_proof("expiresAt")
    for field in ("report_path", "revised_plan", "champion_answer", "winnerPlan", "markdown", "terminal_reason"):
        if value.get(field) is not None:
            check(isinstance(value[field], str) and value[field], f"invalid result text {field}")
            if field == "report_path":
                check(not Path(value[field]).is_absolute(), "report locator must be relative to the server working folder")
                path = (Path(home) / value[field]).resolve()
                check(path.is_relative_to(Path(home).resolve()) and path.is_file(), "report locator escaped isolated storage")
            output_proof(field)
    for field in ("cost", "usage"):
        if field not in value:
            continue
        usage = value[field]
        check(isinstance(usage, dict), "usage is not an object")
        for key in ("calls", "unknownCalls", "inputTokens", "outputTokens"):
            if key in usage:
                check(type(usage[key]) is int and usage[key] >= 0, f"invalid usage {key}")
                output_proof(key)
                output_proof(key, "contestusage")
        check(numeric(usage.get("costUsd")), "invalid costUsd")
        check(usage.get("unknownCalls", 0) <= usage.get("calls", 0), "unknown calls exceed total calls")
        output_proof("costUsd")
        output_proof("costUsd", "contestusage")
        output_proof(field)
    if "work" in value:
        check(isinstance(value["work"], dict), "work counts not an object")
        for key in ("queued", "running", "completed", "failed", "cancelled"):
            check(type(value["work"].get(key)) is int and value["work"][key] >= 0, "invalid work count")
            output_proof(key)
            output_proof(key, "contestworkcounts")
        output_proof("work")
        output_proof("work", "contestactivity")
    if "usage" in value:
        output_proof("usage", "contestactivity")
    if "dailySpend" in value:
        spend = value["dailySpend"]
        date.fromisoformat(spend["day"])
        output_proof("day", "dailyspend")
        for key in ("spentUsd", "reservedUsd", "limitUsd", "unknownCalls"):
            check(numeric(spend[key]), "invalid daily-spend amount")
            output_proof(key, "dailyspend")
        check(type(spend["hasUnreconciledCharges"]) is bool, "invalid reconciliation flag")
        output_proof("hasUnreconciledCharges", "dailyspend")
        output_proof("dailySpend")
    if "models" in value:
        check(isinstance(value["models"], list) and value["models"], "roster model inventory empty")
        for model in value["models"]:
            for key in model:
                identifier = "mcp-output-model-" + re.sub(r"(?<!^)([A-Z])", r"-\1", key).lower().replace("_", "-")
                check(f"| `{identifier}` |" in INVENTORY_TEXT, f"unlisted model output: {identifier}")
            for field in ("nick", "requestedSlug", "resolvedSlug"):
                check(isinstance(model[field], str) and model[field], "model identity missing")
                output_proof(field, "model")
            check(type(model["contextLength"]) is int and model["contextLength"] > 0, "invalid model context")
            output_proof("contextLength", "model")
            if model.get("rosterOrder") is not None:
                check(type(model["rosterOrder"]) is int and model["rosterOrder"] >= 0, "invalid model order")
                output_proof("rosterOrder", "model")
            timestamp(model["resolvedAt"])
            output_proof("resolvedAt", "model")
            check(isinstance(model["pricing"], dict), "pricing missing")
            for key in ("prompt", "completion"):
                check(numeric(float(model["pricing"][key])), "invalid model text price")
            check(type(model["free"]) is bool and model["free"] == all(
                float(price) == 0 for price in model["pricing"].values()), "incorrect model free classification")
            output_proof("free", "model")
            output_proof("pricing", "model")
        output_proof("models")
    if "participants" in value:
        check(isinstance(value["participants"], list) and value["participants"], "participants empty")
        for participant in value["participants"]:
            if isinstance(participant, str):
                check(re.fullmatch(r"[a-z][a-z0-9_]*", participant), "invalid participant name")
                continue
            check(isinstance(participant, dict) and participant["nick"], "presence identity missing")
            output_proof("nick", "presence")
            check(participant["status"] in ("idle", "thinking", "streaming", "error", "offline"), "unknown presence status")
            output_proof("status", "presence")
            check(type(participant["queueDepth"]) is int and participant["queueDepth"] >= 0, "invalid queue depth")
            output_proof("queueDepth", "presence")
            timestamp(participant["observedAt"])
            output_proof("observedAt", "presence")
            if participant.get("workId") is not None:
                uuid.UUID(participant["workId"])
                output_proof("workId", "presence")
            check(participant.get("errorCode") is None, "MCP emitted unsupported probe-derived presence error; review N/A claim")
            output_proof("errorCode", "presence")
        output_proof("participants")
    if "modelChecks" in value:
        report = value["modelChecks"]
        check(isinstance(report, dict) and isinstance(report["models"], list), "startup report missing")
        for model in report["models"]:
            for field in ("nick", "model", "detail"):
                check(isinstance(model[field], str) and model[field], "startup check identity/detail missing")
                output_proof(field, "pingresult")
            for field in ("free", "priceKnown", "ok"):
                check(type(model[field]) is bool, "startup check flag not Boolean")
                output_proof(field, "pingresult")
            check(numeric(model["latencyMs"]), "negative startup latency")
            output_proof("latencyMs", "pingresult")
            for field in ("response", "cachedAgeSeconds", "readiness"):
                check(field in model, "nullable startup field omitted")
                if model[field] is not None:
                    check(isinstance(model[field], str) if field == "response" else numeric(model[field]) if field == "cachedAgeSeconds" else isinstance(model[field], dict),
                          "invalid cached check metadata")
                output_proof(field, "pingresult")
        output_proof("models", "pingreport")
        check("notice" in report, "startup notice field omitted")
        if report["notice"] is not None:
            check(isinstance(report["notice"], str) and report["notice"], "empty model notice")
        output_proof("notice", "pingreport")
        output_proof("modelChecks")
    for field in ("freeModelsNotice", "champion", "jury"):
        if value.get(field) is not None:
            check(isinstance(value[field], str) and value[field], "invalid model/jury notice")
            output_proof(field)
    if "kind" in value:
        check(value["kind"] == "question", "ordinary run kind changed")
        output_proof("kind")
    if value.get("report") is not None:
        check(isinstance(value["report"], dict) and value["report"], "mode report missing")
        report = value["report"]
        kind = "NegativeNancyReport" if "finished" in report else "ForgeReport" if "tally" in report else "BlowItUpReport"
        validate_report_type(report, kind)
        artifact_kind = {"NegativeNancyReport": "negative_nancy.report", "BlowItUpReport": "blow_it_up.report",
                         "ForgeReport": "forge.report"}[kind]
        with database(home) as db:
            saved = db.execute("SELECT body FROM contest_artifacts WHERE artifact_kind=? ORDER BY event_seq DESC LIMIT 1",
                               (artifact_kind,)).fetchone()
        check(saved is not None, "durable MCP report artifact missing")
        compare_public_report(report, json.loads(saved[0]))
        output_proof("report")
        if "unruled" in value["report"]:
            check(type(value["report"]["unruled"]) is bool, "unruled flag is not Boolean")
            output_proof("unruled")
    for field in ("warnings", "entries", "cross_examination", "rankings", "placements", "findings", "runs", "errors", "droppedMembers"):
        if field in value:
            check(isinstance(value[field], list), f"invalid {field} array")
            output_proof(field)
    for finding in value.get("findings", []):
        check(isinstance(finding, dict) and type(finding.get("rank")) is int and finding["rank"] >= 1, "finding rank missing")
        output_proof("rank")
        if "raised_by" in finding:
            check(isinstance(finding["raised_by"], list), "finding attribution missing")
            output_proof("raised_by")
        for field in ("finding", "reason"):
            if field in finding:
                check(isinstance(finding[field], dict), "finding evidence missing")
                output_proof(field)
    for error in value.get("errors", []):
        check(isinstance(error, str) and error, "run error code missing")
    for entry in value.get("entries", []):
        check(isinstance(entry, dict) and isinstance(entry.get("member"), str) and entry["member"], "entry attribution missing")
        check(isinstance(entry.get("answer"), str) and entry["answer"], "accepted entry answer missing")
        output_proof("member")
        output_proof("answer")
    for placement in value.get("placements", []):
        validate_report_type(placement, "TournamentPlacement")
    for appendix in value.get("cross_examination", []):
        validate_report_type(appendix, "GrillAppendixEntry")
    for reply in value.get("replies", []):
        check(isinstance(reply, dict) and isinstance(reply.get("member"), str) and reply["member"], "reply attribution missing")
        check(reply["member"] in value["participants"], "reply attributed to a nonparticipant")
        check(reply["status"] in ("pending_confirmation", "queued", "running", "completed", "failed", "cancelled", "expired"), "invalid member reply status")
        output_proof("member")
        for field in ("reply", "error"):
            check(field in reply, "nullable reply field omitted")
            check(reply[field] is None or isinstance(reply[field], str) and reply[field], "invalid member reply/error")
            output_proof(field)
    if "replies" in value:
        check(isinstance(value["replies"], list), "reply collection is not an array")
        output_proof("replies")
    if "options" in value and value.get("code") != "FREE_QUOTA_EXHAUSTED":
        validate_options(value["options"])
    if isinstance(value.get("recovery"), dict):
        validate_options(value["recovery"]["options"], recovery=True)
        check("details" in value["recovery"], "recovery details field missing")
        output_proof("details", "recoverydecision")
        output_proof("recovery")


def validate_task(value, home):
    allowed = {"taskId", "status", "statusMessage", "createdAt", "lastUpdatedAt", "ttlMs", "pollIntervalMs",
               "resultType", "result", "error", "inputRequests", "_meta"}
    check(not set(value) - allowed, "unlisted task output field")
    inventory = (ROOT / "docs/e2e/features-mcp-data.md").read_text()
    for key in value:
        identifier = "mcp-output-task-" + key.lower().replace("_", "-")
        check(f"| `{identifier}` |" in inventory, "task output field has no inventory row: " + identifier)
    uuid.UUID(value["taskId"])
    output_proof("taskId", "task")
    check(value["status"] in ("working", "input_required", "completed", "cancelled", "failed"), "unknown task status")
    output_proof("status", "task")
    for field in ("createdAt", "lastUpdatedAt"):
        timestamp(value[field])
        output_proof(field, "task")
    check(value["ttlMs"] == 1_800_000 and value.get("pollIntervalMs") == 250, "task timing metadata changed")
    output_proof("ttlMs", "task")
    output_proof("pollIntervalMs", "task")
    if "resultType" in value:
        check(value["resultType"] in ("task", "complete"), "invalid task discriminator")
        output_proof("resultType", "task")
    if value.get("statusMessage") is not None:
        check(isinstance(value["statusMessage"], str) and value["statusMessage"], "empty task status message")
        output_proof("statusMessage", "task")
    if "result" in value:
        check(value["status"] == "completed" and isinstance(value["result"], dict), "task result before completion")
        content = value["result"].get("structuredContent")
        if isinstance(content, dict):
            validate_output(content, home)
        output_proof("result", "task")
    for field in ("error", "inputRequests", "_meta"):
        if field in value:
            check(isinstance(value[field], dict), "invalid task metadata object")
            output_proof(field, "task")


def http(url, value=None, headers=None, wanted=None):
    check(urllib.parse.urlsplit(url).hostname in ("127.0.0.1", "::1", "localhost"),
          "fixture HTTP endpoint must be loopback")
    """Read one RPC response from JSON or SSE without waiting for SSE EOF."""
    data = None if value is None else json.dumps(value).encode()
    request = urllib.request.Request(url, data=data, headers=headers or {})
    # Explicitly bypass user proxy configuration for fixture traffic.
    opener = urllib.request.build_opener(urllib.request.ProxyHandler({}))
    try:
        response = opener.open(request, timeout=90)
    except urllib.error.HTTPError as error:
        return error.code, dict(error.headers), error.read().decode()
    with response:
        if "text/event-stream" in response.headers.get("Content-Type", ""):
            for line in response:
                if line.startswith(b"data:"):
                    if not line[5:].strip():
                        continue
                    message = json.loads(line[5:])
                    if message.get("id") == wanted:
                        return response.status, dict(response.headers), message
            raise AssertionError("SSE closed before RPC response")
        body = response.read()
        return response.status, dict(response.headers), json.loads(body) if body else None


class Provider:
    def __init__(self, scenario="happy", delay=0, members=3):
        self.scenario, self.delay, self.members = scenario, delay, members

    async def __aenter__(self):
        PINS["fixture"].verify()
        self.process = await asyncio.create_subprocess_exec(
            str(FIXTURE), "--scenario", self.scenario, "--delay-ms", str(self.delay),
            "--members", str(self.members), env={"PATH": "/usr/bin:/bin"},
            stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.PIPE)
        line = await asyncio.wait_for(self.process.stdout.readline(), 15)
        match = re.fullmatch(rb"export OPENROUTER_BASE_URL='(http://127\.0\.0\.1:\d+/api/v1/)'\n", line)
        check(match, "fixture did not announce a loopback URL")
        self.base = match[1].decode()
        self.control = self.base.removesuffix("api/v1/") + "fixture/"
        return self

    def env(self, home, **extra):
        case_resources.assert_owner(self, sys.modules[__name__])
        return {"HOME": str(home), "PATH": "/usr/bin:/bin", "SQUAD_PING": "off",
                "SQUAD_CATALOG": "off", "OPENROUTER_BASE_URL": self.base,
                "OPENROUTER_API_KEY": "fixture-key",
                **{f"SQUAD_MODEL_MEMBER{i}": f"fixture/member{i}" for i in range(self.members)},
                "SQUAD_JUDGE_MODEL": "fixture/judge", "SQUAD_ROUNDS": "1",
                "SQUAD_DEBATE_CONFIRM_USD": "100000", "SQUAD_DAILY_MAX_USD": "200",
                **extra}

    async def traffic(self):
        case_resources.assert_owner(self, sys.modules[__name__])
        status, _, body = await asyncio.to_thread(http, self.control + "traffic")
        check(status == 200 and isinstance(body.get("chat"), list), "fixture traffic unavailable")
        return body["chat"]

    async def __aexit__(self, *_):
        self.process.terminate()
        await asyncio.wait_for(self.process.wait(), 10)


class BillingProxy:
    """Loopback fixture adapter with deterministic charges near the daily cap."""
    def __init__(self, provider, charge=.02, hold_catalog=False, context=None, rich_reports=False, pricing_extra=None,
                 reflect_credential=False, reflect_error=False, delivery=None):
        self.provider, self.charge = provider, charge
        self.posts = []
        self.hold_catalog = hold_catalog
        self.context = context
        self.rich_reports = rich_reports
        self.pricing_extra = pricing_extra
        self.reflect_credential = reflect_credential
        self.delivery = delivery
        self.reflect_error = reflect_error
        self.catalog_started, self.catalog_release = threading.Event(), threading.Event()

    def __enter__(self):
        self.original = self.provider.base
        upstream = self.original.removesuffix("api/v1/")
        posts, charge = self.posts, self.charge
        hold_catalog, catalog_started, catalog_release = self.hold_catalog, self.catalog_started, self.catalog_release
        context = self.context
        rich_reports = self.rich_reports
        pricing_extra = self.pricing_extra
        reflect_credential = self.reflect_credential
        delivery = self.delivery
        reflect_error = self.reflect_error

        class Handler(BaseHTTPRequestHandler):
            def log_message(self, *_):
                pass

            def do_GET(self):
                self.forward()

            def do_POST(self):
                self.forward()

            def forward(self):
                if not self.path.startswith("/api/v1/"):
                    self.send_error(404)
                    return
                if hold_catalog and self.path.startswith("/api/v1/models"):
                    catalog_started.set()
                    catalog_release.wait(timeout=10)
                body = self.rfile.read(int(self.headers.get("Content-Length", "0")))
                if self.command == "POST":
                    posts.append(self.path)
                    if delivery:
                        if delivery == "quota":
                            reset = int(time.time() * 1000) + 3600000
                            status = 429
                            data = json.dumps({"error":{"code":429,"message":"free-models-per-day", "metadata":{"limit_source":"openrouter_free_tier_daily","quota_reset_ms":reset}}}).encode()
                            content_type = "application/json"
                        else:
                            status = 200
                            events = [{"id":"gen-delivery","model":"fixture/member0","choices":[{"index":0,"delta":{"content":"Delivery evidence 🔑 " * 10000},"finish_reason":None}]},
                                      {"choices":[{"index":0,"delta":{},"finish_reason":"stop"}]},
                                      {"usage":{"prompt_tokens":10,"completion_tokens":20,"total_tokens":30,"cost":0}}]
                            data = ("".join("data: " + json.dumps(e) + "\n\n" for e in events) + "data: [DONE]\n\n").encode()
                            content_type = "text/event-stream"
                        self.send_response(status)
                        self.send_header("Content-Type",content_type)
                        self.send_header("Content-Length",str(len(data)))
                        self.end_headers()
                        self.wfile.write(data)
                        return

                request = urllib.request.Request(upstream + self.path.lstrip("/"),
                    data=body if self.command == "POST" else None, method=self.command,
                    headers={"Content-Type": "application/json", "Authorization": "Bearer fixture-key"})
                opener = urllib.request.build_opener(urllib.request.ProxyHandler({}))
                with opener.open(request, timeout=10) as response:
                    data = response.read()
                    status = response.status
                    if rich_reports and self.command == "POST" and self.path.endswith("/chat/completions"):
                        data = rich_report_response(body, data)
                    if reflect_credential and self.command == "POST" and self.path.endswith("/chat/completions"):
                        data = reflected_credential_response(data)
                    if reflect_error and self.command == "POST" and self.path.endswith("/chat/completions"):
                        status = 500
                        data = json.dumps({"error": {"message": "Failure prefix fixture-key safe suffix"}}).encode()
                    if (context is not None or pricing_extra is not None) and self.path.startswith("/api/v1/models"):
                        catalog = json.loads(data)
                        for model in catalog["data"]:
                            if context is not None:
                                model["context_length"] = context
                                model["supported_parameters"] = [p for p in model["supported_parameters"] if p != "reasoning"]
                            if pricing_extra is not None:
                                model["pricing"].update(pricing_extra)
                        data = json.dumps(catalog).encode()
                    if delivery == "quota" and self.path.startswith("/api/v1/models"):
                        catalog = json.loads(data)
                        for model in catalog["data"]:
                            model["pricing"] = {"prompt":"0","completion":"0"}
                        data = json.dumps(catalog).encode()
                    # Both streamed usage and the accounting lookup agree.
                    if charge is not None:
                        data = re.sub(rb'("(?:cost|total_cost)"\s*:\s*)(?:0\.000045|4\.5e-5)',
                                      lambda match: match[1] + str(charge).encode(), data)
                    self.send_response(status)
                    self.send_header("Content-Type", "application/json" if reflect_error and self.command == "POST"
                                     else response.headers.get("Content-Type", "application/json"))
                    self.send_header("Content-Length", str(len(data)))
                    self.end_headers()
                    self.wfile.write(data)

        self.server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        self.thread = threading.Thread(target=self.server.serve_forever, daemon=True)
        self.thread.start()
        self.provider.base = f"http://127.0.0.1:{self.server.server_port}/api/v1/"
        return self

    def __exit__(self, *_):
        self.catalog_release.set()
        self.server.shutdown()
        self.server.server_close()
        self.thread.join(timeout=5)
        self.provider.base = self.original


def rich_report_response(request_body, data):
    """Enrich offline response contracts with otherwise empty report branches."""
    request = json.loads(request_body)
    user = request["messages"][-1]["content"]
    if not isinstance(user, str) or "Authorized input: " not in user:
        return data
    material = json.JSONDecoder().raw_decode(user.split("Authorized input: ", 1)[1])[0]
    lines = data.decode().splitlines()
    events, chunks = [], []
    for line in lines:
        if not line.startswith("data:") or line[5:].strip() == "[DONE]":
            events.append((line, None))
            continue
        event = json.loads(line[5:])
        events.append((line, event))
        for choice in event.get("choices", []):
            text = choice.get("delta", {}).get("content")
            if isinstance(text, str) and text:
                chunks.append((choice["delta"], text))
    if not chunks:
        return data
    answer = json.loads("".join(text for _, text in chunks))
    if "notes" in answer:
        for note in answer["notes"]:
            note["fatalFlaw"] = "Vague opening"
    if "handledFlaws" in answer:
        flaw = material["flaws"][0]
        answer["handledFlaws"] = [{"label": flaw["label"], "flaw": flaw["text"], "handling": "State the action first"}]
    if "seamIssues" in answer:
        answer["seamIssues"] = [{"label": material["labels"][0], "issue": "Opening transition needs a bridge"}]
    if "verdicts" in answer:
        first = answer["verdicts"][0]
        first.update(verdict="false_positive", reason="The quoted target contradicts this vector",
                     defeatingQuote=material["target"], duplicateOf=None)
    if "killedNotes" in answer:
        tallies = material["tallies"]["vectors"]
        killed = {v["vectorId"] for v in tallies if v["status"] == "killed"}
        for finding in answer["findings"]:
            finding["sourceVectorIds"] = [s for s in finding["sourceVectorIds"] if s not in killed]
        answer["killedNotes"] = [{"vectorId": v, "note": "Contradicted by the exact target quote"} for v in sorted(killed)]
    chunks[0][0]["content"] = json.dumps(answer)
    for delta, _ in chunks[1:]:
        delta["content"] = ""
    return ("\n".join("data: " + json.dumps(event) if event is not None else line
                      for line, event in events) + "\n\n").encode()


def reflected_credential_response(data):
    """Reflect a known fake credential across distinct provider SSE frames."""
    lines, replaced = [], False
    for line in data.decode().splitlines():
        if line.startswith("data:") and line[5:].strip() != "[DONE]":
            event = json.loads(line[5:])
            choices = event.get("choices", [])
            if choices and choices[0].get("delta", {}).get("content"):
                if not replaced:
                    for part in ("Safe prefix ", "fi", "xt", "ure", "-", "key", " safe suffix"):
                        fragment = json.loads(json.dumps(event))
                        fragment["choices"][0]["delta"]["content"] = part
                        lines.append("data: " + json.dumps(fragment))
                        lines.append("")
                    replaced = True
                event["choices"][0]["delta"]["content"] = ""
                line = "data: " + json.dumps(event)
        lines.append(line)
    check(replaced, "fixture did not supply a text delta to split")
    return ("\n".join(lines) + "\n\n").encode()


class TerminalProcess:
    """Small VT screen reader for file-oriented journeys through the real TUI."""
    def __init__(self, home, env, *args):
        self.home, self.env, self.args = home, env, args
        self.grid = [[" "] * 120 for _ in range(36)]
        self.soft_wraps = [False] * 36
        self.row = self.col = 0
        self.autowrap, self.wrap_pending = True, False
        self.raw, self.pending = bytearray(), ""
        self.decoder = codecs.getincrementaldecoder("utf-8")("replace")

    def linefeed(self, soft=False):
        self.soft_wraps[self.row] = soft
        if self.row == 35:
            self.grid.pop(0)
            self.grid.append([" "] * 120)
            self.soft_wraps.pop(0)
            self.soft_wraps.append(False)
        else:
            self.row += 1

    def consume(self):
        if self.master is None:
            return
        try:
            data = os.read(self.master, 65536)
        except (BlockingIOError, OSError):
            return
        self.raw.extend(data)
        self.pending += self.decoder.decode(data)
        while self.pending:
            if self.pending.startswith("\x1b["):
                match = re.match(r"\x1b\[([0-?]*)([ -/]*)([@-~])", self.pending)
                if not match:
                    return
                params, _, command = match.groups()
                self.pending = self.pending[match.end():]
                values = [int(v) if v.isdigit() else 0 for v in params.split(";")]
                first = values[0] or 1
                if command in "HfGdABCDJK":
                    self.wrap_pending = False
                if params == "?7" and command in "hl":
                    self.autowrap = command == "h"
                    self.wrap_pending = False
                if command in ("H", "f"):
                    self.row = min(35, first - 1)
                    self.col = min(119, (values[1] or 1) - 1 if len(values) > 1 else 0)
                elif command == "G":
                    self.col = min(119, first - 1)
                elif command == "d":
                    self.row = min(35, first - 1)
                elif command in "ABCD":
                    self.row = max(0, min(35, self.row + (first if command == "B" else -first if command == "A" else 0)))
                    self.col = max(0, min(119, self.col + (first if command == "C" else -first if command == "D" else 0)))
                elif command == "J" and values[0] in (2, 3):
                    self.grid = [[" "] * 120 for _ in range(36)]
                    self.soft_wraps = [False] * 36
                elif command == "K":
                    self.soft_wraps[self.row] = False
                    start, end = (0, 120) if values[0] == 2 else (0, self.col + 1) if values[0] == 1 else (self.col, 120)
                    self.grid[self.row][start:end] = [" "] * (end - start)
                continue
            if self.pending.startswith("\x1b]"):
                end = re.search(r"\x07|\x1b\\", self.pending)
                if not end:
                    return
                self.pending = self.pending[end.end():]
                continue
            char = self.pending[0]
            if char == "\x1b":
                if len(self.pending) == 1:
                    return
                self.pending = self.pending[2:]
                continue
            self.pending = self.pending[1:]
            if char == "\r":
                self.col, self.wrap_pending = 0, False
            elif char == "\n":
                self.linefeed()
                self.wrap_pending = False
            elif char == "\b":
                self.col = max(0, self.col - 1)
                self.wrap_pending = False
            elif char >= " " and not unicodedata.combining(char):
                width = 2 if unicodedata.east_asian_width(char) in ("W", "F") else 1
                if self.autowrap and (self.wrap_pending or self.col + width > 120):
                    self.linefeed(soft=True)
                    self.col = 0
                self.grid[self.row][self.col] = char
                self.wrap_pending = self.autowrap and self.col + width >= 120
                self.col = min(119, self.col + width)

    def text(self):
        # A terminal's soft wrap does not insert a newline into copied text.
        return "".join("".join(row) if self.soft_wraps[index] else "".join(row).rstrip() + "\n"
                       for index, row in enumerate(self.grid)).rstrip("\n")

    async def wait(self, text):
        for _ in range(1200):
            if text in self.text():
                return
            check(self.process.returncode is None, f"terminal exited waiting for {text}")
            await asyncio.sleep(.025)
        raise AssertionError(f"terminal did not show {text}: {self.text()[-1000:]}")

    def send(self, data):
        os.write(self.master, data)

    async def __aenter__(self):
        PINS["binary"].verify()
        self.master, slave = os.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", 36, 120, 0, 0))
        os.set_blocking(self.master, False)
        def child_terminal():
            os.setsid()
            fcntl.ioctl(0, termios.TIOCSCTTY, 0)
        try:
            self.process = await asyncio.create_subprocess_exec(str(BINARY), *self.args,
                cwd=self.home, env={**self.env, "TERM": "xterm-256color", "SQUAD_FX": "off"},
                stdin=slave, stdout=slave, stderr=slave, preexec_fn=child_terminal)
        finally:
            os.close(slave)
        asyncio.get_running_loop().add_reader(self.master, self.consume)
        return self

    async def __aexit__(self, *_):
        if self.process.returncode is None:
            self.process.terminate()
            try:
                await asyncio.wait_for(self.process.wait(), 10)
            except asyncio.TimeoutError:
                self.process.kill()
                await self.process.wait()
        asyncio.get_running_loop().remove_reader(self.master)
        os.close(self.master)
        self.master = None


class Server:
    def __init__(self, home, provider, transport="stdio", binary=None,
                 listen="127.0.0.1:0", server_args=(), public_host=None, task_capable=False, oauth=None, allow_path=".", **env):
        self.home, self.provider, self.transport = Path(home), provider, transport
        self.binary, self.env = binary or BINARY, provider.env(home, **env)
        self.listen, self.server_args, self.public_host = listen, server_args, public_host
        self.task_capable = task_capable
        self.oauth = oauth
        self.allow_path = allow_path
        self.seq, self.pending, self.progress = 0, {}, []
        self.notifications = []

    async def __aenter__(self):
        if self.binary == BINARY:
            PINS["binary"].verify()
        args = [str(self.binary), "--env-file", "/dev/null", "--data-dir", "room", "mcp",
                "--allow-self-confirm", "--allow-path", self.allow_path]
        if self.transport == "http":
            token = self.home / "http-token"
            token.write_text("e2e-synthetic-token-0123456789abcdef")
            token.chmod(0o600)
            args += ["--http", self.listen]
            if self.oauth:
                args += ["--oauth-issuer", self.oauth[0], "--oauth-audience", self.oauth[2], "--oauth-subject", self.oauth[3]]
            else:
                args += ["--token-file", str(token)]
        args += self.server_args
        self.error_log = open(self.home / f"{self.transport}-stderr.log", "ab")
        self.process = await asyncio.create_subprocess_exec(
            *args, cwd=self.home, env=self.env, stdin=asyncio.subprocess.PIPE,
            stdout=asyncio.subprocess.PIPE,
            stderr=asyncio.subprocess.PIPE if self.transport == "http" else self.error_log)
        if self.transport == "http":
            while True:
                line = await asyncio.wait_for(self.process.stderr.readline(), 20)
                check(line, "HTTP server exited before binding: " + (self.home / f"{self.transport}-stderr.log").read_text(errors="replace")[-1000:])
                self.error_log.write(line)
                self.error_log.flush()
                if line.startswith(b"Squad MCP HTTP listening on "):
                    self.url = "http://" + line.decode().strip().split(" on ", 1)[1]
                    self.url = self.url.replace("http://0.0.0.0:", "http://127.0.0.1:")
                    check(urllib.parse.urlsplit(self.url).hostname in ("127.0.0.1", "::1", "localhost"),
                          "MCP fixture advertised a non-loopback endpoint")
                    break
            self.drain = asyncio.create_task(self.drain_stderr())
            self.headers = {"Accept": "application/json, text/event-stream",
                            "Content-Type": "application/json",
                            "Authorization": "Bearer " + (self.oauth[1] if self.oauth else "e2e-synthetic-token-0123456789abcdef")}
            if self.public_host:
                self.headers["Host"] = self.public_host
        else:
            self.reader = asyncio.create_task(self.read())
        capabilities = {"extensions": {"io.modelcontextprotocol/tasks": {}}} if self.task_capable else {}
        result = await self.call("initialize", {"protocolVersion": PROTOCOL, "capabilities": capabilities,
                                 "clientInfo": {"name": "mcp-data-e2e", "version": "1"}})
        check(result["serverInfo"]["name"] == "squad", "wrong server")
        await self.notify("notifications/initialized", {})
        return self

    async def drain_stderr(self):
        while line := await self.process.stderr.readline():
            self.error_log.write(line)

    async def read(self):
        try:
            while line := await self.process.stdout.readline():
                message = json.loads(line)
                if "id" in message:
                    self.pending.pop(message["id"]).set_result(message)
                else:
                    self.notifications.append(message)
                    if message.get("method") == "notifications/progress":
                        self.progress.append(message)
            raise RuntimeError("MCP stdout closed before reply")
        except Exception as error:
            for future in self.pending.values():
                if not future.done():
                    future.set_exception(error)

    async def send(self, message):
        case_resources.assert_owner(self, sys.modules[__name__])
        if self.transport == "stdio":
            self.process.stdin.write(json.dumps(message).encode() + b"\n")
            await self.process.stdin.drain()
        else:
            status, headers, body = await asyncio.to_thread(
                http, self.url, message, self.headers, message.get("id"))
            check(status in (200, 202), f"HTTP {status}: {str(body)[:600]}")
            session = next((v for k, v in headers.items() if k.lower() == "mcp-session-id"), None)
            if session:
                self.headers["Mcp-Session-Id"] = session
                self.headers["MCP-Protocol-Version"] = PROTOCOL
            return body

    async def notify(self, method, params):
        await self.send({"jsonrpc": "2.0", "method": method, "params": params})

    async def rpc(self, method, params):
        case_resources.assert_owner(self, sys.modules[__name__])
        self.seq += 1
        number = self.seq
        message = {"jsonrpc": "2.0", "id": number, "method": method, "params": params}
        if self.transport == "stdio":
            future = asyncio.get_running_loop().create_future()
            self.pending[number] = future
            await self.send(message)
            response = await asyncio.wait_for(future, 90)
        else:
            response = await self.send(message)
        check(response["id"] == number, "response id mismatch")
        if isinstance(response.get("result"), dict) and "taskId" in response["result"]:
            validate_task(response["result"], self.home)
        return response

    async def call(self, method, params):
        response = await self.rpc(method, params)
        check("error" not in response, f"RPC error: {response}")
        return response["result"]

    async def tool(self, name, args, error=False):
        result = await self.call("tools/call", {"name": name, "arguments": args,
                                                "_meta": {"progressToken": "e2e"}})
        check(not set(result) - {"content", "structuredContent", "isError", "_meta"}, "unlisted tool-result envelope field")
        diagnostic = result.get("structuredContent", result)
        if isinstance(diagnostic, dict):
            important = {k: v for k, v in diagnostic.items() if k in (
                "code", "message", "status", "summary", "terminal_reason", "errors", "replies")}
            diagnostic = important or diagnostic
        check((result.get("isError") is True) == error, f"{name}: {str(diagnostic)[:1600]}")
        content = result.get("structuredContent")
        if error and content is None:
            check(result.get("content"), "error has no explanation")
            return {"message": result["content"][0].get("text", "")}
        check(isinstance(content, dict), f"missing structured content: {result}")
        blocks = result.get("content")
        check(isinstance(blocks, list) and blocks, "tool text content missing")
        for block in blocks:
            check(block.get("type") == "text" and isinstance(block.get("text"), str), "invalid tool content block")
            check(json.loads(block["text"]) == content, "text and structured results disagree")
            output_proof("text")
        validate_output(content, self.home)
        if name == "squad_result_read" and not error:
            check(content["result_id"] == args["result_id"], "reader ignored result_id")
            check(content["offset"] == args.get("offset",0), "reader ignored offset")
            for field in ("result-id", "offset"):
                OUTPUT_PROOFS.setdefault("mcp-input-readresultargs-"+field,set()).add(ACTIVE_FEATURE.get())
        return content

    async def __aexit__(self, *_):
        if self.transport == "stdio":
            self.process.stdin.close()
        else:
            self.process.terminate()
        try:
            await asyncio.wait_for(self.process.wait(), 12)
        except asyncio.TimeoutError:
            self.process.kill()
            await self.process.wait()
            raise AssertionError("server did not stop within 12 seconds")
        if self.transport == "stdio":
            await self.reader
        else:
            await self.drain
        self.error_log.close()


case_resources.manage(TerminalProcess, sys.modules[__name__])
case_resources.manage(Provider, sys.modules[__name__])
case_resources.manage(Server, sys.modules[__name__])


async def cli(home, provider, *args, binary=None, config_file=None, **env):
    if binary is None or binary == BINARY:
        PINS["binary"].verify()
    process = await asyncio.create_subprocess_exec(
        str(binary or BINARY), "--env-file", str(config_file or "/dev/null"), "--data-dir", "room", *args,
        cwd=home, env=provider.env(home, **env), stdout=asyncio.subprocess.PIPE,
        stderr=asyncio.subprocess.PIPE)
    try:
        out, err = await asyncio.wait_for(process.communicate(), 120)
    except BaseException:
        process.kill()
        await process.wait()
        raise
    return process.returncode, out.decode(), err.decode()


def database(home):
    paths = list((Path(home) / "room").glob("sessions/*/squad.db"))
    if not paths and (Path(home) / "room/squad.db").exists():
        paths = [Path(home) / "room/squad.db"]
    check(len(paths) == 1, f"expected one session, found {len(paths)}")
    return sqlite3.connect(f"file:{paths[0]}?mode=ro", uri=True)


def ledger(home, idle=True, cap=200_000_000):
    with database(home) as db:
        check(db.execute("PRAGMA integrity_check").fetchone() == ("ok",), "database corruption")
        check(not db.execute("PRAGMA foreign_key_check").fetchall(), "foreign key loss")
        for day, spent, reserved, unknown in db.execute("SELECT * FROM spend_daily"):
            check(min(spent, reserved, unknown) >= 0, "negative ledger")
            check(spent + reserved <= cap, f"daily cap exceeded: {spent}+{reserved}>{cap}")
            held = db.execute("SELECT COALESCE(SUM(amount_micros),0) FROM reservations WHERE day=?", (day,)).fetchone()[0]
            check(reserved == held, f"reservation mismatch: {reserved} != {held}")
            actual = db.execute("SELECT COALESCE(SUM(reported_cost_micros),0) FROM attempts WHERE day=?", (day,)).fetchone()[0]
            check(spent == actual, f"spend mismatch / double count: {spent} != {actual}")
            if idle:
                check(reserved == 0, f"leaked reservation: {reserved}")
        return db.execute("SELECT COUNT(*) FROM attempts").fetchone()[0]


def direct_args(name):
    args = {"subject": "Build a database with authentication and rollback.",
            "members": ["member0", "member1", "member2"], "max_usd": 100}
    if name in ("squad_negative_nancy", "squad_grill"):
        args["rounds"] = 1
    return args


async def terminal(server, run):
    for _ in range(600):
        state = await server.tool("squad_contest_status", {"run_id": run})
        if state["status"] not in ("running", "pending_confirmation"):
            return state
        await asyncio.sleep(.05)
    raise AssertionError("run never became terminal")


async def protocol_case(transport, name):
    with tempfile.TemporaryDirectory(prefix="squad-e2e-") as directory:
        home = Path(directory).resolve()
        async with Provider() as provider, Server(
                home, provider, transport,
                SQUAD_DEBATE_CONFIRM_USD="0" if name in (
                    "squad_contest_confirm", "squad_contest_cancel") else "100000") as server:
            tools = (await server.call("tools/list", {}))["tools"]
            schema = next(t["inputSchema"] for t in tools if t["name"] == name)
            count = len(await provider.traffic())
            # Every field gets a wrong JSON type, including optional fields.
            baseline = (direct_args(name) if name in DIRECT else
                        {"prompt": "Plan a database.", "participants": ["member0", "member1", "member2"]}
                        if name in ("squad_ask", "squad_tournament_start") else
                        {"run_id": "019a0000-0000-7000-8000-000000000001", "confirm": True}
                        if name == "squad_contest_confirm" else
                        {"run_id": "019a0000-0000-7000-8000-000000000001"}
                        if name in ("squad_contest_cancel", "squad_contest_status", "squad_contest_result") else
                        {"result_id":"not-a-retained-id", "offset":0} if name == "squad_result_read" else {})
            for field, prop in schema.get("properties", {}).items():
                result = await server.tool(name, {**baseline, field: {"wrong": "type"}}, error=True)
                check("not found" not in result.get("message", "").lower(), f"{name}.{field} bypassed type validation")
            for hostile in ({"unexpected": "../outside"}, {"run_id": "../outside"},
                            {"subject": "x", "path": "/etc/passwd"}):
                await server.tool(name, hostile, error=True)
            check(len(await provider.traffic()) == count, "invalid/hostile input spent money")
            if name == "squad_result_read":
                result = await server.tool(name, {"result_id":"not-a-retained-id", "offset":0}, error=True)
                check(result["code"] == "RESULT_EXPIRED", "reader must refuse unknown IDs without generation")
                check(len(await provider.traffic()) == count, "reader started provider work")
                return
            if name in DIRECT:
                result = await server.tool(name, direct_args(name))
                check(result["status"] == "COMPLETE", f"incomplete direct result: {result}")
                for field in ("summary", "status", "report_path", "findings", "cost", "result_recovery"):
                    check(field in result, f"missing {field}")
                check(result["cost"]["calls"] > 0, "missing call count")
                check(result["cost"]["costUsd"] > 0, "synthetic paid call not counted")
                check(result["cost"]["costUsd"] <= 100, "per-run ceiling exceeded")
                report = Path(home) / result["report_path"]
                check(report.is_relative_to(home), "report escaped isolated home")
                check(report.is_file() and report.read_text(), "report file missing")
                check("fixture-key" not in report.read_text(), "credential leaked into report")
                if transport == "stdio":
                    check(server.progress, "no progress messages")
            elif name == "squad_roster":
                result = await server.tool(name, {})
                check(len(result["participants"]) >= 3, "missing roster")
                check("dailySpend" in result and "models" in result, "missing prices/ledger")
                check(result["dailySpend"]["spentUsd"] == 0 and result["dailySpend"]["reservedUsd"] == 0,
                      "new read-only roster changed spending")
                check(result["dailySpend"]["limitUsd"] == 200, "daily limit display incorrect")
                for model in result["models"]:
                    check(model["pricing"]["prompt"] == "0.000001" and model["pricing"]["completion"] == "0.000002",
                          "displayed model price differs from fixture catalog")
            elif name == "squad_contests_list":
                check((await server.tool(name, {}))["runs"] == [], "new session has runs")
            else:
                start_name = "squad_tournament_start" if name == "squad_tournament_start" else "squad_ask"
                start = await server.tool(start_name, {"prompt": "Plan a database with rollback.",
                                                      "participants": ["member0", "member1", "member2"]})
                run = {"run_id": start["runId"]}
                if name == "squad_contest_cancel":
                    check((await server.tool(name, run))["status"] == "cancelled", "cancel failed")
                elif name == "squad_contest_confirm":
                    await server.tool(name, {**run, "confirm": True})
                    check((await terminal(server, start["runId"]))["status"] in ("complete", "completed"), "confirm failed")
                else:
                    state = await terminal(server, start["runId"])
                    check(state["status"] in ("complete", "completed"), f"run failed: {state}")
                    result = await server.tool("squad_contest_result", run)
                    check(result, "result empty")
            await asyncio.sleep(.1)
        ledger(home)


async def daily_case(transport):
    with tempfile.TemporaryDirectory(prefix="squad-daily-") as directory:
        async with Provider() as provider, Server(directory, provider, transport,
                                                 SQUAD_DAILY_MAX_USD="0.000001") as server:
            for name in DIRECT:
                result = await server.tool(name, direct_args(name), error=True)
                check(result["code"] == "DAILY_MAX_REACHED", f"wrong daily refusal: {result}")
            for name in ("squad_ask", "squad_tournament_start"):
                result = await server.tool(name, {"prompt": "Plan.", "confirm": True}, error=True)
                check(result["code"] == "DAILY_MAX_REACHED", f"wrong daily refusal: {result}")
            check(not await provider.traffic(), "daily refusal sent completion")
        ledger(directory, cap=1)


async def cumulative_daily_case(transport):
    with tempfile.TemporaryDirectory(prefix="squad-cumulative-daily-") as directory:
        async with Provider() as provider:
            with BillingProxy(provider):
                async with Server(directory, provider, transport, SQUAD_DAILY_MAX_USD="0.06") as server:
                    for i in range(2):
                        run = await server.tool("squad_ask", {"prompt": f"Bounded paid question {i}",
                            "participants": ["member0"], "confirm": True})
                        state = await terminal(server, run["runId"])
                        check(state["status"] == "complete" and state["usage"]["costUsd"] == .02,
                              f"billing fixture charge not exercised: {state}")
                        ledger(directory, cap=60_000)
                    before = len(await provider.traffic())
                    error = await server.tool("squad_ask", {"prompt": "Refuse before oversubscribing", "participants": ["member0"],
                                                            "confirm": True}, error=True)
                    check(error["code"] == "DAILY_MAX_REACHED", "cumulative daily cap ignored")
                    check(len(await provider.traffic()) == before, "cumulative refusal dispatched provider work")
                    ledger(directory, cap=60_000)


async def context_recovery_case(transport):
    with tempfile.TemporaryDirectory(prefix="squad-context-recovery-") as directory:
        async with Provider(members=5) as provider:
            with BillingProxy(provider, charge=None, context=131_072) as wire:
                async with Server(directory, provider, transport, SQUAD_DEBATE_CONFIRM_USD="0") as server:
                    args = {"prompt": "x" * 744, "participants": [f"member{i}" for i in range(5)]}
                    error = await server.tool("squad_tournament_start", args, error=True)
                    check(error["code"] == "CONTEXT_TOO_LARGE", "context bounds did not refuse maximum entries")
                    choice = next((o for o in error["recovery"]["options"] if o["label"].startswith("Shorter")
                                   and o.get("entryTokens") is not None), None)
                    check(choice is not None, "computed smaller-entry recovery missing: " +
                          str([(o["label"], o.get("entryTokens")) for o in error["recovery"]["options"]]))
                    run = await server.tool("squad_tournament_start", {**args, "entry_tokens": choice["entryTokens"]})
                    check(run["status"] == "pending_confirmation", "recovery bypassed new admission/approval")
                    await server.tool("squad_contest_confirm", {"run_id": run["runId"], "confirm": False})
                    check(not wire.posts, "context refusal/declined recovery dispatched work")
                ledger(directory)


async def concurrency_case(transport):
    with tempfile.TemporaryDirectory(prefix="squad-concurrent-") as directory:
        async with Provider(delay=100) as provider, Server(directory, provider, transport) as server:
            runs = await asyncio.gather(*(server.tool("squad_ask", {"prompt": f"Question {i}",
                                          "participants": [f"member{i}"]}) for i in range(2)))
            check(runs[0]["runId"] != runs[1]["runId"], "concurrent calls conflated")
            states = await asyncio.gather(*(terminal(server, r["runId"]) for r in runs))
            check(all(s["status"] in ("complete", "completed") for s in states), f"concurrent failure: {states}")
        ledger(directory)


async def cancellation_case(transport):
    with tempfile.TemporaryDirectory(prefix="squad-cancel-") as directory:
        async with Provider(delay=1500) as provider:
            async with Server(directory, provider, transport) as server:
                pending = asyncio.create_task(server.tool(DIRECT[0], direct_args(DIRECT[0])))
                for _ in range(400):
                    if await provider.traffic():
                        break
                    await asyncio.sleep(.02)
                check(await provider.traffic(), "no in-flight provider call to cancel")
                request_id = server.seq
                await server.tool("squad_roster", {})
                await server.notify("notifications/cancelled", {"requestId": request_id, "reason": "e2e"})
                # A cancelled RPC may legitimately produce no response.
                await asyncio.sleep(2)
                count = len(await provider.traffic())
                ledger(directory)
                await asyncio.sleep(2)
                check(len(await provider.traffic()) == count, "provider calls continued after cancellation")
                pending.cancel()
                with contextlib.suppress(asyncio.CancelledError):
                    try:
                        await pending
                    except AssertionError as error:
                        check(str(error) == "SSE closed before RPC response", str(error))
            ledger(directory)


async def export_case():
    with tempfile.TemporaryDirectory(prefix="squad-export-") as directory:
        home = Path(directory)
        async with Provider() as provider:
            async with Server(home, provider) as server:
                run = await server.tool("squad_ask", {"prompt": "E2E_TRANSCRIPT_SENTINEL", "participants": ["member0"]})
                await terminal(server, run["runId"])
            count = len(await provider.traffic())
            before = database(home).execute("SELECT * FROM events ORDER BY seq").fetchall()
            code, stdout, stderr = await cli(home, provider, "export", "room")
            check(code == 0 and len(stdout) > 100, f"human stdout export failed (exit {code}): {stderr}")
            code, machine, stderr = await cli(home, provider, "export", "room", "--json")
            check(code == 0, stderr)
            record = json.loads(machine)
            check(record["schemaVersion"] == 1 and record["command"] == "export", "invalid export machine record")
            stdout = record["text"]
            check("E2E_TRANSCRIPT_SENTINEL" in stdout, "raw transcript lost original message")
            output = home / "transcript.md"
            code, out, err = await cli(home, provider, "export", "room", "-o", str(output))
            check(code == 0 and output.read_text() == stdout, f"file roundtrip failed: {err}")
            check(out.strip() == str(output), "export stdout did not contain destination")
            check(output.stat().st_mode & 0o077 == 0, "export permissions not private")
            output.write_text("old public file with longer stale content")
            output.chmod(0o644)
            code, _, err = await cli(home, provider, "export", "room", "-o", str(output))
            check(code == 0 and output.read_text() == stdout, f"existing export was not replaced exactly: {err}")
            check(output.stat().st_mode & 0o077 == 0, "existing export retained public permissions")
            link = home / "link.md"
            link.symlink_to(output)
            code, _, _ = await cli(home, provider, "export", "room", "-o", str(link))
            check(code != 0 and output.read_text() == stdout, "symlink export clobbered data")
            async with Server(home, provider) as server:
                result = await server.tool("squad_contest_result", {"run_id": run["runId"]})
                check(result["status"] == "complete", "resumed run lost")
            check(database(home).execute("SELECT * FROM events WHERE seq<=? ORDER BY seq", (before[-1][0],)).fetchall() == before,
                  "event replay changed committed events")
            check(len(await provider.traffic()) == count, "export/resume spent money")
            await save_binary_result(home, provider, "message")
            check(len(await provider.traffic()) == count, "saving ordinary reply generated provider calls")


async def money_property_case():
    """Seeded stateful property against actual processes and one durable ledger.

    Each operation reopens the same session. Provider choice injects real failures
    and fail-over without editing application rows or calling the library.
    """
    for seed in range(4):
        rng = random.Random(seed)
        with tempfile.TemporaryDirectory(prefix="squad-ledger-") as directory:
            async with Provider() as happy, Provider("server-500") as failed, Provider("nancy-all-format") as exhausted:
                previous = []
                actions = ["complete", "decline", "cancel", "retry", "fail", "failover", "resume"]
                # Every operation occurs at least once; its order and subsequent
                # choices vary reproducibly. Failed/replaced work survives resume.
                sequence = actions + [rng.choice(actions) for _ in range(14)]
                rng.shuffle(sequence)
                for index, action in enumerate(sequence):
                    provider = exhausted if action == "failover" else failed if action == "fail" else happy
                    async with Server(directory, provider, SQUAD_DEBATE_CONFIRM_USD="0") as server:
                        if action == "resume":
                            count = len(await provider.traffic())
                            await server.tool("squad_roster", {})
                            for run in previous:
                                await server.tool("squad_contest_result", {"run_id": run})
                            check(len(await provider.traffic()) == count, "resume repeated provider work")
                        elif action == "failover":
                            result = await server.tool(DIRECT[0], direct_args(DIRECT[0]))
                            check(result["status"] in ("PARTIAL", "FAILED"), "exhausted author reported success")
                            with database(directory) as db:
                                count = db.execute("SELECT COUNT(*) FROM work WHERE json_type(scheduling_meta,'$.replacedBy')='text'").fetchone()[0]
                                check(count > 0, "property fail-over did not exercise replacement")
                        else:
                            args = {"prompt": f"seed {seed}, step {index}",
                                    "request_id": str(uuid.UUID(int=rng.getrandbits(128))),
                                    "participants": [f"member{rng.randrange(3)}"]}
                            start = await server.tool("squad_ask", args)
                            ledger(directory, idle=False)
                            if action == "retry":
                                attempts_before = ledger(directory, idle=False)
                                again = await server.tool("squad_ask", args)
                                check(start["runId"] == again["runId"], "retry created a second run")
                                check(ledger(directory, idle=False) == attempts_before,
                                      "retry dispatched a provider attempt before confirmation")
                            run = {"run_id": start["runId"]}
                            if action == "cancel":
                                await server.tool("squad_contest_cancel", run)
                            else:
                                await server.tool("squad_contest_confirm", {**run, "confirm": action != "decline"})
                            state = await terminal(server, start["runId"])
                            if action == "fail":
                                check(state["status"] == "failed", "failure injection did not fail the run")
                                await server.tool("squad_roster", {})
                            previous.append(start["runId"])
                        ledger(directory)
                    ledger(directory)


async def released_case():
    old = os.environ.get("SQUAD_E2E_V080")
    check(old and Path(old).is_file(), "v0.8.0 release prerequisite missing: run scripts/e2e/fetch-v080.py CACHE")
    old = Path(old).resolve()
    receipt = json.loads((old.parent / "verified-release.json").read_text())
    check(receipt["version"] == "v0.8.0" and receipt["binary_sha256"] == hashlib.sha256(old.read_bytes()).hexdigest(),
          "release verification receipt does not match executable")
    with tempfile.TemporaryDirectory(prefix="squad-upgrade-") as directory:
        async with Provider() as provider:
            # Real sessions and replies are created exclusively by the release process.
            async with Server(directory, provider, binary=old) as server:
                run = await server.tool("squad_ask", {"prompt": "RELEASED_V080_KEEP_ME", "participants": ["member0"]})
                await terminal(server, run["runId"])
            with database(directory) as db:
                version = db.execute("PRAGMA user_version").fetchone()[0]
                events = db.execute("SELECT * FROM events ORDER BY seq").fetchall()
                history = db.execute("SELECT * FROM history ORDER BY pos").fetchall()
                attempts = db.execute("SELECT * FROM attempts ORDER BY work_id,attempt").fetchall()
            check(events and history and attempts, "release did not create real durable content")
            async with Server(directory, provider) as server:
                result = await server.tool("squad_contest_result", {"run_id": run["runId"]})
                check(result["status"] == "complete", "upgrade lost completed run")
                new = await server.tool("squad_ask", {"prompt": "Continue after upgrade", "participants": ["member1"]})
                await terminal(server, new["runId"])
            with database(directory) as db:
                current_version = db.execute("PRAGMA user_version").fetchone()[0]
                RELEASE_EVIDENCE.update({"releasedVersion": "v0.8.0", "releasedSchema": version,
                                         "currentSchema": current_version, "schemaVersionChanged": current_version != version,
                                         "releaseReceipt": receipt})
                check(current_version >= version, "schema went backwards")
                check(db.execute("SELECT * FROM events WHERE seq<=? ORDER BY seq", (events[-1][0],)).fetchall() == events, "upgrade lost events")
                check(db.execute("SELECT * FROM history WHERE pos<=? ORDER BY pos", (history[-1][0],)).fetchall() == history, "upgrade lost history")
                for row in attempts:
                    check(db.execute("SELECT * FROM attempts WHERE work_id=? AND attempt=?", row[:2]).fetchone() == row, "upgrade lost money")
            ledger(directory)


    await released_index_impact_case()


async def released_index_impact_case():
    """Establish impact with the immutable release, rather than infer it."""
    old = Path(os.environ["SQUAD_E2E_V080"]).resolve()
    receipt = json.loads((old.parent / "verified-release.json").read_text())
    check(receipt["binary_sha256"] == hashlib.sha256(old.read_bytes()).hexdigest(),
          "release verification receipt does not match executable")
    with tempfile.TemporaryDirectory(prefix="squad-released-index-impact-") as directory:
        home = Path(directory)
        (home / "room").mkdir()
        with sqlite3.connect(home / "room/squad.db") as db:
            db.executescript((ROOT / "crates/squad-store/migrations/0001_initial.sql").read_text())
            db.execute("CREATE INDEX released_custom_work_index ON work(target)")
            db.execute("PRAGMA user_version=1")
        async with Provider() as provider, Server(home, provider, binary=old) as server:
            await server.tool("squad_roster", {})
        with database(home) as db:
            preserved = bool(db.execute("SELECT COUNT(*) FROM sqlite_master WHERE name='released_custom_work_index'").fetchone()[0])
            check(db.execute("PRAGMA user_version").fetchone()[0] == 26,
                  "released impact fixture did not migrate to its actual schema")
        check(not preserved, "released index-loss reproduction changed; reassess historical impact")
        RELEASE_EVIDENCE["releasedCustomWorkIndexLoss"] = {"startingSchema": 1, "endingSchema": 26,
                                                          "indexPreserved": preserved,
                                                          "binarySha256": receipt["binary_sha256"]}


def followup_schema(db):
    """Historical v24 layout, independently assembled before binary migration."""
    definition = db.execute("SELECT sql FROM sqlite_schema WHERE name='work'").fetchone()[0]
    definition = definition[definition.index('('):].replace(
        "context_id = target", """context_id = target
        OR (kind='reply' AND contest_id IS NULL AND step_id IS NULL
            AND context_id='followup:' || trigger_event_id || ':' || target)
        OR (kind IN ('reply','debate.turn') AND contest_id IS NOT NULL AND step_id IS NULL
            AND context_id='contest:' || contest_id || ':followup:' || target)""")
    dependents = db.execute("SELECT sql FROM sqlite_schema WHERE tbl_name='work' AND type IN ('index','trigger') AND sql IS NOT NULL").fetchall()
    db.executescript("PRAGMA legacy_alter_table=ON; CREATE TABLE work_followup " + definition +
                     "; INSERT INTO work_followup SELECT * FROM work; DROP TABLE work; ALTER TABLE work_followup RENAME TO work;" +
                     "\n".join(row[0] + ";" for row in dependents) + "PRAGMA legacy_alter_table=OFF;")


SCHEMA_SHAPES = {}


async def migration_case(version, nancy_branch=False):
    custom = "CREATE TABLE e2e_preserve(value TEXT); INSERT INTO e2e_preserve VALUES ('KEEP'); CREATE INDEX e2e_work_custom ON work(target); CREATE TRIGGER e2e_work_trigger AFTER INSERT ON work BEGIN SELECT 1; END; CREATE VIEW e2e_work_view AS SELECT work_id,target FROM work; CREATE TRIGGER e2e_view_trigger INSTEAD OF DELETE ON e2e_work_view BEGIN SELECT 1; END;"
    def master(db):
        return db.execute("SELECT type,name,tbl_name,sql FROM sqlite_master ORDER BY type,name").fetchall()
    with tempfile.TemporaryDirectory(prefix="squad-fresh-schema-") as fresh:
        async with Provider() as provider, Server(fresh, provider) as server:
            await server.tool("squad_roster", {})
        with sqlite3.connect(next((Path(fresh) / "room").glob("sessions/*/squad.db"))) as db:
            db.executescript(custom)
            expected = master(db)
    with tempfile.TemporaryDirectory(prefix="squad-schema-") as directory:
        home = Path(directory)
        (home / "room").mkdir()
        with sqlite3.connect(home / "room/squad.db") as db:
            for migration in sorted((ROOT / "crates/squad-store/migrations").glob("*.sql")):
                number = int(migration.name[:4])
                if number > version:
                    break
                if number == 25:
                    followup_schema(db)
                db.executescript(migration.read_text())
            if version == 24:
                if nancy_branch:
                    db.executescript((ROOT / "crates/squad-store/migrations/0025_negative_nancy.sql").read_text())
                else:
                    followup_schema(db)
            db.execute(f"PRAGMA user_version={version}")
            # Retain real historical schema objects and application-independent
            # sentinel data. The release test separately proves real old events.
            db.executescript(custom)
            objects = db.execute("SELECT type,name,sql FROM sqlite_schema WHERE sql IS NOT NULL ORDER BY type,name").fetchall()
            SCHEMA_SHAPES[f"v{version}" + ("-nancy" if nancy_branch else "")] = objects
        async with Provider() as provider, Server(home, provider) as server:
            await server.tool("squad_roster", {})
            with database(home) as db:
                actual = master(db)
                check(actual == expected, f"v{version} sqlite_master differs from fresh: {set(actual) ^ set(expected)}")
            run = await server.tool("squad_ask", {"prompt": f"After migration v{version}", "participants": ["member0"]})
            state = await terminal(server, run["runId"])
            check(state["status"] == "complete", f"v{version} cannot run after migration")
        with database(home) as db:
            check(db.execute("PRAGMA user_version").fetchone() == (CURRENT_SCHEMA,), "migration did not reach latest schema")
            check(db.execute("SELECT value FROM e2e_preserve").fetchall() == [("KEEP",)], "migration lost sentinel")
            check(db.execute("SELECT COUNT(*) FROM sqlite_schema WHERE name='e2e_work_custom'").fetchone() == (1,), "migration lost custom work index")
        ledger(home)


async def auth_case():
    with tempfile.TemporaryDirectory(prefix="squad-auth-") as directory:
        async with Provider() as provider, Server(directory, provider, "http") as server:
            message = {"jsonrpc": "2.0", "id": 40, "method": "initialize", "params": {
                "protocolVersion": PROTOCOL, "capabilities": {}, "clientInfo": {"name": "hostile", "version": "1"}}}
            for auth in (None, "Bearer wrong", "Basic invalid"):
                headers = {"Accept": "application/json, text/event-stream", "Content-Type": "application/json"}
                if auth:
                    headers["Authorization"] = auth
                status, _, _ = await asyncio.to_thread(http, server.url, message, headers, 40)
                check(status == 401, f"unauthorized client received {status}")
            headers = {**server.headers, "Origin": "https://hostile.example"}
            status, _, _ = await asyncio.to_thread(http, server.url, message, headers, 40)
            check(status == 403, f"untrusted origin received {status}")
            check(not await provider.traffic(), "auth refusal made provider calls")


async def bind_case():
    with tempfile.TemporaryDirectory(prefix="squad-bind-") as directory:
        home = Path(directory)
        token = home / "token"
        token.write_text("synthetic-bearer-token-0123456789abcdef")
        token.chmod(0o600)
        async with Provider() as provider:
            variants = [
                ("--http", "0.0.0.0:0", "--token-file", str(token)),
                ("--http", "0.0.0.0:0", "--allow-remote", "--token-file", str(token)),
                ("--http", "127.0.0.1:0", "--public-url", "http://squad.example/mcp", "--token-file", str(token)),
                ("--token-file", str(token)),
            ]
            for args in variants:
                code, out, err = await cli(home, provider, "mcp", *args)
                check(code != 0, f"unsafe/incomplete bind accepted: {args}")
            token.chmod(0o644)
            code, out, err = await cli(home, provider, "mcp", "--http", "127.0.0.1:0", "--token-file", str(token))
            check(code != 0, "world-readable bearer file accepted")
            async with Server(home, provider, "http", listen="0.0.0.0:0", public_host="squad.example",
                              server_args=("--allow-remote", "--public-url", "https://squad.example/mcp")) as server:
                roster = await server.tool("squad_roster", {})
                check(roster["participants"], "explicit authenticated reverse-proxy configuration failed")
            check(not await provider.traffic(), "bind/auth checks generated completions")


def task_call(args):
    return {"name": DIRECT[0], "arguments": args, "_meta": {
        "io.modelcontextprotocol/clientCapabilities": {"extensions": {"io.modelcontextprotocol/tasks": {}}}}}


async def running_task_limit_case(transport):
    with tempfile.TemporaryDirectory(prefix="squad-task-running-") as directory:
        async with Provider() as provider:
            with BillingProxy(provider, charge=None, hold_catalog=True) as wire:
                async with Server(directory, provider, transport, task_capable=True) as server:
                    tasks = await asyncio.gather(*(server.call("tools/call", task_call(direct_args(DIRECT[0]))) for _ in range(16)))
                    check(all(t["resultType"] == "task" for t in tasks), "tasks not created")
                    check(await asyncio.to_thread(wire.catalog_started.wait, 5), "fixture did not hold room startup")
                    refused = await server.rpc("tools/call", task_call(direct_args(DIRECT[0])))
                    check(refused.get("error", {}).get("code") == -32602 and "16 running tasks" in str(refused),
                          f"seventeenth task was not refused: {refused}")
                    for task in tasks:
                        await server.call("tasks/cancel", {"taskId": task["taskId"]})
                    wire.catalog_release.set()
                    for task in tasks:
                        for _ in range(400):
                            state = await server.call("tasks/get", {"taskId": task["taskId"]})
                            if state["status"] != "working":
                                break
                            await asyncio.sleep(.025)
                        check(state["status"] == "cancelled", "task cancellation did not settle")
                    check(not wire.posts, "cancelled startup tasks dispatched provider work")
                # Cancelling before room construction may legitimately leave no DB.
                if list((Path(directory) / "room").glob("sessions/*/squad.db")):
                    ledger(directory)


async def retained_task_limit_case(transport):
    with tempfile.TemporaryDirectory(prefix="squad-task-retention-") as directory:
        async with Provider() as provider, Server(directory, provider, transport, task_capable=True) as server:
            tasks = []
            for _ in range(64):
                # Valid JSON/types but an insufficient roster: complete with a
                # structured refusal, without paying for 65 real contests.
                args = direct_args(DIRECT[0])
                args["members"] = ["member0"]
                created = await server.call("tools/call", task_call(args))
                check(created["resultType"] == "task" and created["ttlMs"] == 1_800_000
                      and created["pollIntervalMs"] == 250, "task metadata contract changed")
                for _ in range(400):
                    state = await server.call("tasks/get", {"taskId": created["taskId"]})
                    if state["status"] == "failed":
                        break
                    await asyncio.sleep(.01)
                check(state["status"] == "failed" and state["error"]["data"]["result"]["isError"] is True,
                      "refusal task did not complete")
                tasks.append(state)
                await asyncio.sleep(.005)
            refused = await server.rpc("tools/call", task_call(args))
            check(refused.get("error", {}).get("code") == -32602, "full retention store admitted new work")
            first = await server.call("tasks/get", {"taskId": tasks[0]["taskId"]})
            check(first["status"] == "failed", "capacity evicted a retained result early")
            survivor = await server.call("tasks/get", {"taskId": tasks[1]["taskId"]})
            check(survivor["status"] == "failed", "capacity discarded a retained task")
            last = tasks[-1]
            await server.call("tasks/cancel", {"taskId": last["taskId"]})
            await server.call("tasks/update", {"taskId": last["taskId"], "inputResponses": {}})
            after = await server.call("tasks/get", {"taskId": last["taskId"]})
            check(after["lastUpdatedAt"] == last["lastUpdatedAt"], "terminal no-op extended task retention")
            check(not await provider.traffic(), "refusal tasks generated completions")
            started = time.monotonic()
            print(f"mcp-{transport}-task-retention: checking actual 300-second retention", flush=True)
            for _ in range(6):
                await asyncio.sleep(50)
                # Keep the HTTP transport session alive without touching task
                # timestamps. Its own idle eviction is a separate lifetime.
                await server.call("ping", {})
            await asyncio.sleep(1)
            check(time.monotonic() - started >= 300, "retention check did not wait for real elapsed time")
            for method, params in (("tasks/get", {}), ("tasks/cancel", {}), ("tasks/update", {"inputResponses": {}})):
                expired = await server.rpc(method, {"taskId": last["taskId"], **params})
                check(expired.get("error", {}).get("code") == -32602, "expired task remained accessible")


async def idle_http_session_case():
    with tempfile.TemporaryDirectory(prefix="squad-idle-http-") as directory:
        async with Provider() as provider, Server(directory, provider, "http") as server:
            await server.tool("squad_roster", {})
            print("mcp-http-idle-session: checking actual 300-second idle eviction", flush=True)
            await asyncio.sleep(301)
            status, _, body = await asyncio.to_thread(http, server.url,
                {"jsonrpc": "2.0", "id": 900, "method": "ping"}, server.headers, 900)
            check(status == 404 and "Session not found" in str(body), "idle HTTP session did not expire")
            headers = {k: v for k, v in server.headers.items() if k not in ("Mcp-Session-Id", "MCP-Protocol-Version")}
            status, fresh, body = await asyncio.to_thread(http, server.url,
                {"jsonrpc": "2.0", "id": 901, "method": "initialize", "params": {
                    "protocolVersion": PROTOCOL, "capabilities": {}, "clientInfo": {"name": "reconnect", "version": "1"}}}, headers, 901)
            check(status == 200 and "result" in body, "new HTTP session could not initialize after expiry")
            check(not await provider.traffic(), "HTTP idle expiry/reconnect generated completions")


async def newer_schema_case(released=False):
    with tempfile.TemporaryDirectory(prefix="squad-future-schema-") as directory:
        async with Provider() as provider:
            async with Server(directory, provider) as server:
                await server.tool("squad_roster", {})
            db_path = next((Path(directory) / "room").glob("sessions/*/squad.db"))
            # The release and current build may share a schema version. Model
            # a strictly newer schema header to exercise both version guards.
            with sqlite3.connect(db_path) as db:
                db.execute("PRAGMA user_version=999")
            old = Path(os.environ["SQUAD_E2E_V080"]) if released else BINARY
            before = hashlib.sha256(db_path.read_bytes()).hexdigest()
            async with Server(directory, provider, binary=old) as server:
                error = await server.tool("squad_roster", {}, error=True)
            check(hashlib.sha256(db_path.read_bytes()).hexdigest() == before, "newer database changed after refusal")
            message = error.get("message", "").lower()
            check("newer" in message and "upgrade" in message,
                  "E2E-DATA-002: newer schema has no clear upgrade diagnostic: " + message)


async def paths_case(transport):
    with tempfile.TemporaryDirectory(prefix="squad-paths-") as directory:
        home = Path(directory).resolve()
        (home / "plan.md").write_text("Build a database with authentication and rollback.")
        (home / "empty.md").write_text("")
        (home / "binary.md").write_bytes(b"\xff\xfe")
        (home / "oversized.md").write_text("x" * 1048577)
        (home / "folder").mkdir()
        (home / "link.md").symlink_to("/etc/passwd")
        os.mkfifo(home / "pipe.md")
        async with Provider() as provider, Server(home, provider, transport) as server:
            before = len(await provider.traffic())
            for path in ("../outside.md", "/etc/passwd", "link.md", "pipe.md", "folder", "empty.md",
                         "binary.md", "oversized.md", "missing.md", "folder/../plan.md", ".env"):
                try:
                    result = await server.tool(DIRECT[0], {"path": path, "max_usd": 100}, error=True)
                except AssertionError as error:
                    raise AssertionError(f"path {path}: {error}") from error
                check(len(json.dumps(result)) < 16384, "refusal echoed hostile input")
            check(len(await provider.traffic()) == before, "path refusal sent provider traffic")
            result = await server.tool(DIRECT[0], {"path": "plan.md", "focus": "rollback",
                "members": ["member0", "member1", "member2"], "rounds": 1, "max_usd": 100})
            check(result["status"] == "COMPLETE", "allowed UTF-8 file rejected")
            # Returned report_path is a supported chaining input.
            chained = await server.tool("squad_grill", {"path": result["report_path"], "rounds": 1,
                "members": ["member0", "member1"], "max_usd": 100})
            check(chained["status"] == "COMPLETE", "saved report could not be re-read")
        ledger(home)


async def removed_model_case():
    with tempfile.TemporaryDirectory(prefix="squad-delisted-") as directory:
        async with Provider() as provider:
            async with Server(directory, provider) as server:
                roster = await server.tool("squad_roster", {})
                check(any(m.get("model", m.get("resolvedSlug")) == "fixture/member0" for m in roster["models"]),
                      f"initial model missing: {roster['models']}")
            status, _, _ = await asyncio.to_thread(http, provider.control + "remove-model", "fixture/member0")
            check(status == 200, "fixture removal failed")
            async with Server(directory, provider) as server:
                error = await server.tool("squad_roster", {}, error=True)
                check("fixture/member0" in error.get("message", ""), "missing model error has no model ID")
            check(not await provider.traffic(), "delisted model sent a completion")
            ledger(directory)


async def catalog_case():
    with tempfile.TemporaryDirectory(prefix="squad-catalog-") as directory:
        async with Provider("mcp-free") as provider:
            env = {"SQUAD_CATALOG": "on", "SQUAD_TEST_CATALOG_MODELS_URL": provider.base + "models",
                   "SQUAD_TEST_CATALOG_HINTS_URL": provider.control + "catalog-hints"}
            code, builtin, err = await cli(directory, provider, "catalog", SQUAD_CATALOG="off")
            check(code == 0 and "proven" in builtin.lower(), f"builtin catalog failed: {err}")
            hints = json.loads((ROOT / "crates/squad-agents/src/catalog/builtin-catalog.json").read_text())["models"]
            listed = {line.split()[0] for line in builtin.splitlines() if "  FREE" in line}
            for identifier, hint in hints.items():
                if hint.get("hidden"):
                    check(identifier not in listed, f"retired/hidden model resurrected: {identifier}")
            for line in builtin.splitlines():
                if "  FREE" not in line:
                    continue
                identifier = line.split()[0]
                proof = hints.get(identifier, {}).get("proven", {})
                complete = all(proof.get(key) is True for key in ("ballot", "attack", "ruling", "revise"))
                check(("[proven]" in line) == complete, f"proven flag misclassified: {identifier}")
            check(not (Path(directory) / "room/sessions.db").exists(), "catalog created session")
            code, refreshed, err = await cli(directory, provider, "catalog", "--refresh", **env)
            check(code == 0 and "Downloaded the latest model list" in refreshed, f"catalog refresh failed: {err} {refreshed[:600]}")
            code, cached, err = await cli(directory, provider, "catalog", **env)
            check(code == 0 and "Model list is up to date." in cached, f"cache not used: {err} {cached[:600]}")
            check(not await provider.traffic(), "catalog generated completions")


async def proven_model_case():
    with tempfile.TemporaryDirectory(prefix="squad-proof-") as directory:
        async with Provider("proof-cheap") as provider:
            with BillingProxy(provider, charge=None) as wire:
                code, out, err = await cli(directory, provider, "catalog", "prove", "fixture/member0")
                check(code != 0 and not wire.posts, "paid proof ran without authorization")
                code, out, err = await cli(directory, provider, "catalog", "prove", "fixture/member0", "--max-usd", "0.05", "--json")
                check(code == 0, f"model proof failed: {err}")
                text = json.loads(out)["text"]
                patch_text = text.split("RFC 7396 JSON merge patch for catalog.json:\n", 1)[1]
                patch, _ = json.JSONDecoder().raw_decode(patch_text)
                proof = patch["models"]["fixture/member0"]["proven"]
                check(all(proof.get(key) is True for key in ("ballot", "attack", "ruling", "revise")),
                      "fixture proof did not validate every contract")
                check(proof["checked"] and proof["squad_version"], "proof provenance missing")
                check(len(wire.posts) == 4, "proof did not issue exactly four checks")
                check(not (Path(directory) / "catalog.json").exists(), "proof silently applied its patch")
                check(ledger(directory) == 4, "proof attempts not durably reconciled")


async def free_paid_case(transport):
    for scenario, free in (("mcp-free", True), ("happy", False)):
        with tempfile.TemporaryDirectory(prefix="squad-pricing-") as directory:
            async with Provider(scenario) as provider, Server(directory, provider, transport) as server:
                roster = await server.tool("squad_roster", {})
                check(all(model["free"] is free for model in roster["models"]), "roster free classification wrong")
                check(bool(roster["freeModelsNotice"]) is free, "free-model notice did not match prices")
                args = direct_args("squad_grill")
                del args["max_usd"]
                result = await server.tool("squad_grill", args, error=not free)
                if free:
                    check(result["status"] == "COMPLETE" and result["cost"]["costUsd"] == 0, "free run charged")
                else:
                    check(not await provider.traffic(), "paid run bypassed authorization")
                if free:
                    ledger(directory, cap=0)


async def alias_pin_case(transport):
    with tempfile.TemporaryDirectory(prefix="squad-alias-pin-") as directory:
        async with Provider() as provider:
            with BillingProxy(provider, charge=None) as wire:
                async with Server(directory, provider, transport,
                        SQUAD_MODEL_MEMBER0="~openai/gpt-sol-latest") as server:
                    result = await server.tool("squad_roster", {}, error=True)
                    check(result["code"] == "CONFIG_INVALID" and "pin" in result["message"].lower(), "unpriced alias was not refused")
                    check(any("steps" in option for option in result["options"]), "alias recovery lacks operator steps")
                    check(not wire.posts, "unpriced alias resolution dispatched a generation or readiness probe")


async def startup_no_probes_case(transport):
    with tempfile.TemporaryDirectory(prefix="squad-startup-no-probes-") as directory:
        async with Provider("ping-member-failed") as provider:
            with BillingProxy(provider, charge=None) as wire:
                async with Server(directory, provider, transport, SQUAD_PING="on") as server:
                    run = await server.tool("squad_ask", {"prompt": "Answer using the available model", "participants": ["member1"]})
                    check(all(m["ok"] for m in run["modelChecks"]["models"]), "MCP unexpectedly ran configured startup probes")
                    check(not run["droppedMembers"], "disabled probes incorrectly dropped a model")
                    check((await terminal(server, run["runId"]))["status"] == "complete", "ordinary MCP answer failed")
                    roster = await server.tool("squad_roster", {})
                    check(all("errorCode" not in member for member in roster["participants"]), "disabled probes created offline errors")
                    check(len(wire.posts) == 1, "MCP ran hidden generation or readiness probes")
            check(ledger(directory) == 1, "read-only metadata or startup checks changed the ledger")


async def redaction_case(transport):
    with tempfile.TemporaryDirectory(prefix="squad-redaction-") as directory:
        async with Provider() as provider:
            # The known synthetic credential appears as a provider-owned map
            # key. Neither this check nor the fixture reads credential files.
            with BillingProxy(provider, charge=None, pricing_extra={"fixture-key": "0"}) as wire:
                async with Server(directory, provider, transport) as server:
                    roster = await server.tool("squad_roster", {})
                    check("fixture-key" not in json.dumps(roster), "credential survived in a structured property name")
                    check(all(model["pricing"].get("[REDACTED]") == "0" for model in roster["models"]),
                          "property-name redaction lost the associated safe value")
                check(not wire.posts, "redaction inspection generated provider work")
    with tempfile.TemporaryDirectory(prefix="squad-redaction-closed-") as directory:
        async with Provider() as provider:
            with BillingProxy(provider, charge=None) as wire:
                async with Server(directory, provider, transport, OPENROUTER_API_KEY="text") as server:
                    # Reject before catalog loading: a matching provider schema
                    # key would be scrubbed earlier by the transport as well.
                    # Scrubbing this refusal invalidates the MCP discriminator.
                    refusal = await server.tool(DIRECT[0], {**direct_args(DIRECT[0]), "rounds": {}}, error=True)
                    check("Cannot encode redacted result" in refusal["message"], "invalid scrubbed protocol did not fail closed")
                    check("Invalid review arguments" not in refusal["message"], "unsafe original result was returned as fallback")
                check(not wire.posts, "redaction fallback generated provider work")


async def reflected_credential_case(transport):
    with tempfile.TemporaryDirectory(prefix="squad-reflected-credential-") as directory:
        async with Provider() as provider:
            with BillingProxy(provider, charge=None, reflect_credential=True) as wire:
                async with Server(directory, provider, transport) as server:
                    run = await server.tool("squad_ask", {"prompt": "Demonstrate safe provider output", "participants": ["member0"]})
                    state = await terminal(server, run["runId"])
                    check(state["status"] == "complete", "reflected-credential run failed")
                    result = await server.tool("squad_contest_result", {"run_id": run["runId"]})
                    check(result["replies"][0]["reply"] == "Safe prefix [REDACTED] safe suffix",
                          "split provider credential was leaked or surrounding text was lost")
                check(len(wire.posts) == 1, "reflection check unexpectedly repeated the provider request")
            with database(directory) as db:
                for table, field in (("events", "payload"), ("history", "content")):
                    check(all("fixture-key" not in row[0] for row in db.execute(f"SELECT {field} FROM {table}")),
                          "reflected credential reached durable event/history storage")
            check(ledger(directory) == 1, "reflection redaction changed billing or execution identity")
    with tempfile.TemporaryDirectory(prefix="squad-reflected-error-") as directory:
        async with Provider() as provider:
            with BillingProxy(provider, charge=None, reflect_error=True) as wire:
                async with Server(directory, provider, transport) as server:
                    run = await server.tool("squad_ask", {"prompt": "Retain a safe provider failure", "participants": ["member0"]})
                    state = await terminal(server, run["runId"])
                    check(state["status"] == "failed", "reflected provider failures were not surfaced")
                    check("fixture-key" not in json.dumps(state), "provider error leaked the credential through MCP")
                check(wire.posts, "failure reflection did not exercise the provider")
            with database(directory) as db:
                payloads = [row[0] for row in db.execute("SELECT payload FROM events")]
                check(all("fixture-key" not in value for value in payloads), "provider error credential reached durable storage")
                check(any("Failure prefix [REDACTED] safe suffix" in value for value in payloads),
                      "provider failure reason was dropped instead of safely retained")
            ledger(directory)


async def attack_recovery_case(transport):
    for scenario in ("attack-degraded", "attack-fallback", "attack-unruled"):
        with tempfile.TemporaryDirectory(prefix="squad-attack-recovery-") as directory:
            async with Provider(scenario, members=5) as provider, Server(directory, provider, transport) as server:
                args = direct_args("squad_blow_it_up")
                args["members"] = [f"member{i}" for i in range(5)]
                result = await server.tool("squad_blow_it_up", args)
                check(result["status"] in ("COMPLETE", "PARTIAL"), "attack recovery lost usable evidence")
                report = result["report"]
                if scenario == "attack-degraded":
                    check(report["skipped"], "degraded attack hid forfeits")
                elif scenario == "attack-fallback":
                    check(report.get("participantJudge") in args["members"], "judge fallback did not identify participant judge")
                else:
                    check(result["status"] == "PARTIAL" and report["unruled"] is True, "unruled report claimed a completed verdict")
                    check("PROVISIONAL" in (server.home / result["report_path"]).read_text(), "partial saved report omitted its warning")
            ledger(directory)


async def rich_report_case(transport):
    for tool in ("squad_forge", "squad_blow_it_up"):
        with tempfile.TemporaryDirectory(prefix="squad-rich-report-") as directory:
            async with Provider() as provider:
                with BillingProxy(provider, charge=None, rich_reports=True):
                    async with Server(directory, provider, transport) as server:
                        args = direct_args(tool)
                        args["subject"] = "All requests are accepted without authentication."
                        result = await server.tool(tool, args)
                        check(result["status"] in ("COMPLETE", "PARTIAL"), "rich report did not finish")
                        if tool == "squad_forge":
                            check(result["report"]["handledFlaws"] and result["report"]["verdict"]["seamIssues"],
                                  "rich Forge fixture did not exercise flaw and seam evidence")
                        else:
                            check(result["report"]["killed"], "contradicted vector did not appear in killed evidence")
                ledger(directory)


async def ceiling_case(transport):
    with tempfile.TemporaryDirectory(prefix="squad-ceiling-") as directory:
        async with Provider() as provider, Server(directory, provider, transport) as server:
            for name in DIRECT:
                for value in (0, .000001, -1):
                    args = direct_args(name)
                    args["max_usd"] = value
                    await server.tool(name, args, error=True)
            check(not await provider.traffic(), "run ceiling refusal dispatched work")
        ledger(directory)


async def failover_case():
    for seed in range(3):
        with tempfile.TemporaryDirectory(prefix="squad-exhaustion-") as directory:
            async with Provider("nancy-all-format") as provider:
                members = ["member0", "member1", "member2"]
                random.Random(seed).shuffle(members)
                async with Server(directory, provider) as server:
                    args = direct_args(DIRECT[0])
                    args["members"] = members
                    result = await server.tool(DIRECT[0], args)
                    check(result["status"] in ("FAILED", "PARTIAL"), "exhausted authors reported success")
                    check(result.get("terminal_reason"), "exhaustion has no terminal reason")
                    check(result["terminal_reason"] in result["summary"], "summary omitted final reason")
                with database(directory) as db:
                    rows = db.execute("SELECT json_extract(scheduling_meta,'$.binding.model'), json_extract(scheduling_meta,'$.failedModels'), status FROM work WHERE kind='negative_nancy.revision' ORDER BY rowid").fetchall()
                    expected = [members[0]] + [m for m in ("member0", "member1", "member2") if m != members[0]]
                    check([r[0] for r in rows] == [f"fixture/{m}" for m in expected], f"wrong fail-over order/exhaustion: {rows}")
                    check(all(r[2] == "failed" for r in rows), "exhausted author not marked failed")
                ledger(directory)
                count = len(await provider.traffic())
                async with Server(directory, provider) as server:
                    await server.tool("squad_contests_list", {})
                check(len(await provider.traffic()) == count, "resume retried exhausted author")
                ledger(directory)


async def judge_fallback_case():
    with tempfile.TemporaryDirectory(prefix="squad-judge-fallback-") as directory:
        async with Provider("judge-429") as provider:
            async with Server(directory, provider) as server:
                run = await server.tool("squad_tournament_start", {"prompt": "Plan a service with rollback.",
                    "participants": ["member0", "member1", "member2"]})
                state = await terminal(server, run["runId"])
                check(state["status"] in ("complete", "completed"), f"judge fallback run failed: {state}")
            with database(directory) as db:
                replacements = db.execute("SELECT COUNT(*) FROM work WHERE target='judge' AND json_type(scheduling_meta,'$.replacedBy')='text'").fetchone()[0]
                check(replacements > 0, "judge did not fail over")
                models = db.execute("SELECT DISTINCT model FROM attempts WHERE target='judge' AND outcome='completed'").fetchall()
                check(models and all(m[0] != "fixture/judge" for m in models), "fallback did not change judge")
            ledger(directory)


async def existing_mcp_case():
    """Reuse the retained wire-level regression matrix against the supplied binary."""
    PINS["binary"].verify()
    PINS["companion"].verify()
    required = {"http_snapshots_are_private_to_the_creating_session",
                "final_wire_sdk_errors_and_rpc_ids_are_scrubbed_and_bounded_on_both_transports",
                "stdio_quota_barrier_exposes_reset_and_never_substitutes_paid_work",
                "stdio_large_history_is_bounded_and_readable_without_new_generation",
                "conformance_stdio_every_direct_tool_schema_validity_and_refusals"}
    check(required <= set(COMPANION_TEST_NAMES), "companion omits delivery/quota/recovery regressions")
    executable = COMPANION
    with tempfile.TemporaryDirectory(prefix="squad-existing-mcp-") as directory:
        process = await asyncio.create_subprocess_exec(
            str(executable), "--test-threads=1", env={"HOME": directory, "PATH": "/usr/bin:/bin",
                                                     "SQUAD_E2E_BINARY": str(BINARY)},
            stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.STDOUT)
        try:
            output, _ = await asyncio.wait_for(process.communicate(), 600)
        except BaseException:
            process.kill()
            await process.wait()
            raise
        text = output.decode()
        log = Path(os.environ.get("SQUAD_E2E_RESULT", ROOT / "mcp-data-results.json")).with_suffix(".mcp-tests.log")
        log.write_text(text)
        check(process.returncode == 0, f"existing binary MCP suite failed; log {log}: {text[-2000:]}")
        artifact_identity.verify_companion_result(text, COMPANION_TEST_NAMES)


async def billing_notices_case(transport):
    with tempfile.TemporaryDirectory(prefix="squad-billing-notices-") as directory:
        home=Path(directory)
        async with Provider() as provider:
            async with Server(home,provider,transport) as server:
                await server.tool("squad_roster",{})
            with database(home) as reader:
                filename=reader.execute("PRAGMA database_list").fetchone()[2]
            with sqlite3.connect(filename) as db:
                epoch,seq=db.execute("SELECT epoch,next_event_seq FROM room_meta").fetchone()
                for code in ("BILLING_CONSERVATIVE_FINALIZATION","BILLING_CORRECTION_OVER_LIMIT","BILLING_COST_CORRECTED"):
                    event=str(uuid.UUID(int=(int(time.time()*1000)<<80) | (7<<76) | (0b10<<62) | random.getrandbits(62)));now=datetime.now().astimezone().isoformat()
                    payload=json.dumps({"code":code,"text":"Retained billing fixture: review the receipt or stop."})
                    db.execute("INSERT INTO events(seq,id,room_id,epoch,version,kind,correlation_id,causation_id,sender,recipients,payload,created_at,accepted_at,commit_start_seq,commit_index,commit_size) VALUES (?,?,'main',?,1,'system.notice',?,NULL,'system','[\"me\"]',?,?,?,?,0,1)",(seq,event,epoch,event,payload,now,now,seq))
                    seq+=1
                db.execute("UPDATE room_meta SET next_event_seq=?",(seq,))
            async with Server(home,provider,transport) as server:
                for name,args,error in (("squad_roster",{},False),("squad_contest_status",{"run_id":"invalid"},True),(DIRECT[0],{"subject":"plan","path":"also-a-path"},True),(DIRECT[0],{"unexpected":True},True)):
                    value=await server.tool(name,args,error=error)
                    notices=value["billingNotices"]
                    check({notice["code"] for notice in notices}=={"BILLING_CONSERVATIVE_FINALIZATION","BILLING_CORRECTION_OVER_LIMIT","BILLING_COST_CORRECTED"},"saved billing notices were not retained on "+name+": "+str(notices))
                    check(all("Retained billing fixture" in notice["text"] for notice in notices),"billing text changed")
                check(not await provider.traffic(),"billing inspection started provider generation")


async def fields_case(transport):
    with tempfile.TemporaryDirectory(prefix="squad-fields-") as directory:
        async with Provider() as provider, Server(directory, provider, transport,
                                                 SQUAD_DEBATE_CONFIRM_USD="0") as server:
            for tokens, jury in ((256, "judge"), (8192, "peers")):
                args = {"prompt": "Plan a database with rollback.", "participants": ["member0", "member1", "member2"],
                        "entry_tokens": tokens, "jury": jury, "request_id": str(uuid.uuid4()), "confirm": False}
                start = await server.tool("squad_tournament_start", args)
                check(start["status"] == "pending_confirmation", "unconfirmed field variant dispatched")
                check(start.get("jury", "judge") == jury, "jury field ignored")
                repeated = await server.tool("squad_tournament_start", args)
                check(repeated["runId"] == start["runId"], "request_id field ignored")
                await server.tool("squad_contest_cancel", {"run_id": start["runId"]})
            for tool in ("squad_ask", "squad_tournament_start"):
                baseline = {"prompt": "Plan a database.", "participants": ["member0", "member1", "member2"]}
                invalid = [{"prompt": ""}, {"participants": ["member0", "member0"]},
                           {"participants": ["missing"]}, {"request_id": "../not-a-uuid"}]
                if tool == "squad_tournament_start":
                    invalid += [{"entry_tokens": n} for n in (0, 255, 8193)] + [{"jury": "unknown"}]
                for replacement in invalid:
                    await server.tool(tool, {**baseline, **replacement}, error=True)
            check(not await provider.traffic(), "invalid fields or pending previews sent completions")
            args = {"prompt": "Each member answers this literal question.", "request_id": str(uuid.uuid4()), "confirm": True}
            run = await server.tool("squad_ask", args)
            state = await terminal(server, run["runId"])
            check(state["status"] == "complete" and len(state["replies"]) == 3, "default participant field behavior wrong")
            before = len(await provider.traffic())
            repeated = await server.tool("squad_ask", args)
            check(repeated["runId"] == run["runId"] and len(await provider.traffic()) == before,
                  "completed request_id retry spent twice")
            preview = await server.tool("squad_tournament_start", {
                "prompt": "Plan a database with rollback.", "participants": ["member0", "member1", "member2"],
                "entry_tokens": 256, "jury": "peers"})
            await server.tool("squad_contest_confirm", {"run_id": preview["runId"], "confirm": True})
            completed = await terminal(server, preview["runId"])
            check(completed["status"] == "complete", "peer-jury tournament did not complete")
            result = await server.tool("squad_contest_result", {"run_id": preview["runId"]})
            check(result["jury"] == "peers" and result["juryRule"], "peer jury result lost its decision rule")
            args = direct_args("squad_grill")
            args["entrants"] = args.pop("members")
            args["focus"] = "authentication and rollback"
            result = await server.tool("squad_grill", args)
            check(result["status"] == "COMPLETE", "members alias/focus fields rejected")
            suggestion = result["options"][0]["call"]["arguments"]
            check(suggestion["focus"] == args["focus"], "focus field not preserved")
        ledger(directory)


async def logs_case():
    for bodies in (False, True):
        with tempfile.TemporaryDirectory(prefix="squad-logs-") as directory:
            home = Path(directory)
            path = home / "bus.jsonl"
            async with Provider() as provider:
                args = ["--bus-log", str(path)]
                if bodies:
                    args += ["--bus-log-bodies"]
                args += ["send", "@member0 E2E_LOG_BODY_SENTINEL", "--json"]
                code, out, err = await cli(home, provider, *args, SQUAD_LOG="debug")
                check(code == 0, f"logged run failed: {err} {out[-500:]}")
                text = path.read_text()
                rows = [json.loads(line) for line in text.splitlines()]
                kinds = {r.get("kind") for r in rows}
                check({"request", "commit", "mailbox"}.issubset(kinds), f"diagnostic events missing: {kinds}")
                check(("E2E_LOG_BODY_SENTINEL" in text) == bodies, "bus-log body policy violated")
                check("fixture-key" not in text, "synthetic credential leaked in bus log")
                check(path.stat().st_mode & 0o077 == 0, "bus log permissions not private")
                logs = list((home / "room").rglob("logs/squad.jsonl"))
                check(logs, "ordinary JSON log missing")
                for log in logs:
                    log_text = log.read_text()
                    check("fixture-key" not in log_text and "E2E_LOG_BODY_SENTINEL" not in log_text,
                          "ordinary log leaked credential or prompt")
                    check(log.stat().st_mode & 0o077 == 0, "ordinary log permissions not private")
                    for line in log_text.splitlines():
                        check("level" in json.loads(line), "invalid structured log record")
                    log.chmod(0o644)
                args = ["--bus-log", str(path), "-r", "send", "@member0 Second log event", "--json"]
                code, _, err = await cli(home, provider, *args, SQUAD_LOG="debug")
                check(code == 0, f"reopening existing logs failed: {err}")
                check(all(log.stat().st_mode & 0o077 == 0 for log in logs), "existing ordinary log remained public")
            ledger(home)


async def sessions_case():
    with tempfile.TemporaryDirectory(prefix="squad-sessions-") as directory:
        home = Path(directory)
        async with Provider() as provider:
            async with Server(home, provider) as server:
                run = await server.tool("squad_ask", {"prompt": "KEEP_SESSION_HISTORY", "participants": ["member0"]})
                await terminal(server, run["runId"])
            code, out, err = await cli(home, provider, "sessions", "--json")
            check(code == 0, f"session list failed: {err}")
            rows = json.loads(out)["sessions"]
            check(len(rows) == 1, "created session missing from list")
            identifier = rows[0]["id"]
            with database(home) as db:
                old_events = db.execute("SELECT * FROM events ORDER BY seq").fetchall()
            # The index is a cache; destroying only the generated cache must not
            # erase the authoritative session store or hide it from discovery.
            for suffix in ("", "-wal", "-shm"):
                (home / ("room/sessions.db" + suffix)).unlink(missing_ok=True)
            code, out, err = await cli(home, provider, "sessions", "--json")
            check(code == 0 and [r["id"] for r in json.loads(out)["sessions"]] == [identifier],
                  f"index rebuild lost session: {err}")
            code, out, err = await cli(home, provider, "-r", identifier[:8], "send", "@member1 Continue saved session", "--json")
            check(code == 0, f"unique-prefix resume failed: {err} {out[-500:]}")
            with database(home) as db:
                check(db.execute("SELECT * FROM events WHERE seq<=? ORDER BY seq", (old_events[-1][0],)).fetchall() == old_events,
                      "index rebuild/resume lost committed events")
            ledger(home)


async def missing_session_lifecycle_case(action):
    with tempfile.TemporaryDirectory(prefix="squad-session-lifecycle-") as directory:
        async with Provider() as provider:
            async with Server(directory, provider) as server:
                run = await server.tool("squad_ask", {"prompt": "Keep session data", "participants": ["member0"]})
                await terminal(server, run["runId"])
            code, text, error = await cli(directory, provider, "sessions", "--json")
            check(code == 0, error)
            identifier = json.loads(text)["sessions"][0]["id"]
            args = ("sessions", action, identifier) + (("Renamed offline session",) if action == "rename" else ())
            if action == 'delete':args += ('--yes',)
            code, _, _ = await cli(directory, provider, *args)
            defect = "E2E-DATA-003" if action == "rename" else "E2E-DATA-004"
            check(code == 0, f"{defect}: session {action} workflow is not implemented")
            code, text, error = await cli(directory, provider, "sessions", "--json")
            check(code == 0, error)
            sessions = json.loads(text)["sessions"]
            if action == "delete":
                check(not sessions, "deleted session remained discoverable")
                check(not list((Path(directory) / "room/sessions").glob("*/squad.db")), "deleted session retained its database")
            else:
                check(identifier in {s["id"] for s in sessions}, "renaming changed session identity")
                check(any("Renamed offline session" in json.dumps(s) for s in sessions), "new session name missing")
                ledger(directory)


async def configuration_case():
    with tempfile.TemporaryDirectory(prefix="squad-config-") as directory:
        home = Path(directory)
        file = home / "settings.cfg"
        file.write_text("SQUAD_DAILY_MAX_USD=7\nSQUAD_ROUNDS=2\n")
        async with Provider() as provider:
            code, out, err = await cli(home, provider, "doctor", "--env", config_file=file,
                                       SQUAD_DAILY_MAX_USD="5", SQUAD_ROUNDS="3")
            check(code == 0, f"configuration doctor failed: {err} {out[-500:]}")
            check(str(file) in out and "effective 5; source process environment" in out,
                  "explicit config path/process precedence not disclosed")
            check("fixture-key" not in out + err, "doctor leaked synthetic credential")
            check(not (home / "room/sessions.db").exists(), "doctor created session")
            code, out, err = await cli(home, provider, "doctor", SQUAD_DAILY_MAX_USD="-1")
            check(code != 0 and "nonnegative finite" in out + err, "invalid budget accepted")
            check(not await provider.traffic(), "offline configuration check generated completions")


async def credential_storage_case(edit=False):
    with tempfile.TemporaryDirectory(prefix="squad-credential-fixture-") as directory:
        home = Path(directory)
        destination = home / "settings.cfg"
        async with Provider("wizard-free", members=6) as provider:
            env = provider.env(home)
            for key in list(env):
                if key == "OPENROUTER_API_KEY" or key.startswith("SQUAD_MODEL_") or key == "SQUAD_JUDGE_MODEL":
                    del env[key]
            async with TerminalProcess(home, env, "--env-file", str(destination), "--data-dir", "room", "setup") as terminal:
                await terminal.wait("Creating a key is free")
                terminal.send(b"bad-fixture-key\r")
                await terminal.wait("Key rejected")
                check(not destination.exists(), "rejected credential persisted")
                terminal.send(b"\x1b[200~fixture-key\x1b[201~\r")
                await terminal.wait("Choose models")
                await terminal.wait("3 ticked")
                check(not destination.exists(), "credential persisted before final confirmation")
                selection = re.search(r"(\d+) ticked", terminal.text())
                check(selection is not None, "setup selection count missing")
                expected_members = int(selection[1])
                if edit:
                    check(expected_members == 3, "default free roster size changed without a test update")
                    terminal.send(b" ")
                    expected_members -= 1
                    await terminal.wait(f"{expected_members} ticked")
                terminal.send(b"\r")
                for _ in range(1200):
                    if destination.is_file() and destination.stat().st_size:
                        break
                    await asyncio.sleep(.025)
                check(destination.is_file(), "setup never persisted the confirmed configuration")
                check(destination.stat().st_mode & 0o077 == 0, "stored credentials not private")
                check(b"fixture-key" not in terminal.raw, "credential echoed to terminal")
            # Verify storage by having the real binary load it without a key or
            # roster in its environment. Do not read or print the credential file.
            process = await asyncio.create_subprocess_exec(str(BINARY), "--env-file", str(destination),
                "--data-dir", "room", "doctor", "--env", cwd=home, env=env,
                stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.PIPE)
            out, err = await asyncio.wait_for(process.communicate(), 30)
            check(process.returncode == 0 and b"Credential presence: PASS - present (value hidden)" in out,
                  "stored credential could not be reloaded by the real binary")
            check(b"fixture-key" not in out + err, "stored credential leaked in diagnostics")
            check(b":free" in out, "setup did not persist the selected free roster")
            saved_members = re.findall(rb"^  [a-z][a-z0-9_]*: [^\s]+:free$", out, re.M)
            check(len(saved_members) == expected_members, "edited/default roster did not survive process restart")
            ledger(home)


async def default_roster_case():
    with tempfile.TemporaryDirectory(prefix="squad-default-roster-") as directory:
        async with Provider() as provider:
            env = provider.env(directory)
            for key in list(env):
                if key.startswith("SQUAD_MODEL_") or key == "SQUAD_JUDGE_MODEL":
                    del env[key]
            process = await asyncio.create_subprocess_exec(str(BINARY), "--env-file", "/dev/null",
                "--data-dir", "room", "doctor", "--env", cwd=directory, env=env,
                stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.PIPE)
            out, err = await asyncio.wait_for(process.communicate(), 30)
            check(process.returncode == 0, "default roster failed configuration validation")
            expected = [b"claude", b"fable", b"openai", b"gemini", b"grok", b"muse", b"perplexity"]
            members = re.findall(rb"^  ([a-z][a-z0-9_]*): ([^\s]+)$", out, re.M)
            check([nick for nick, _ in members] == expected, "default paid roster names/order changed without a test update")
            definition = re.search(r"pub const DEFAULT_MODELS:.*?= \[(.*?)\];", (ROOT / "crates/squad-protocol/src/config.rs").read_text(), re.S)
            check(definition is not None, "shipped roster definition could not be read")
            shipped = [(nick.lower().encode(), model.encode()) for nick, model in re.findall(r'\("([^\"]+)", "([^\"]+)"\)', definition[1])]
            check(shipped and members == shipped, "default roster model IDs/order differ from the shipped source")
            judge = re.search(r'pub const DEFAULT_FREE_JUDGE: &str = "([^\"]+)";', (ROOT / "crates/squad-protocol/src/roster.rs").read_text())
            check(judge is not None and re.findall(rb"judge model: (\S+)", out) == [judge[1].encode()], "default judge differs from the shipped free judge")
            check(not await provider.traffic(), "offline default roster check generated completions")


async def writer_marker_case():
    with tempfile.TemporaryDirectory(prefix="squad-writer-marker-") as directory:
        home = Path(directory)
        async with Provider() as provider:
            code, _, error = await cli(home, provider, "send", "@member0 Write versioned data", "--json")
            check(code == 0, error)
            marker = home / "room/writer-version.json"
            check(json.loads(marker.read_text())["version"], "writer marker missing version")
            check(marker.stat().st_mode & 0o077 == 0, "writer marker not private")
            marker.write_text(json.dumps({"version": "9.0.0"}))
            before = marker.read_bytes()
            for args in (("sessions", "--json"), ("-r", "send", "@member0 Continue safely", "--json")):
                code, out, err = await cli(home, provider, *args)
                check(code == 0 and "written by Squad 9.0.0" in out + err, "newer writer was not clearly disclosed")
                check(marker.read_bytes() == before, "downgrade overwrote highest writer version")
            code, out, err = await cli(home, provider, "sessions", "--json")
            check(code == 0, err)
            identifier = json.loads(out)["sessions"][0]["id"]
            for args in (("sessions", "rename", identifier, "Versioned lifecycle"),
                         ("sessions", "delete", identifier, "--yes")):
                marker.unlink()
                code, _, err = await cli(home, provider, *args)
                check(code == 0, err)
                check(marker.is_file() and json.loads(marker.read_text())["version"],
                      "session lifecycle write omitted writer marker")


async def version_step_case():
    check(RELEASE_EVIDENCE.get("schemaVersionChanged") is True,
          "actual released/current binary pair did not exercise a schema-changing upgrade")


def assert_delete_refusal(code,out,err):
    check(code != 0 and "--yes" in out + err, "unconfirmed deletion was not explicitly refused")


async def confirmed_delete_case():
    # Keep every original lifecycle assertion; only the invocation now supplies
    # the documented scripted confirmation flag.
    await missing_session_lifecycle_case('delete')
    with tempfile.TemporaryDirectory(prefix="squad-confirmed-delete-") as directory:
        home = Path(directory)
        async with Provider() as provider:
            async with Server(home, provider) as server:
                run = await server.tool("squad_ask", {"prompt": "Keep financial records", "participants": ["member0"]})
                await terminal(server, run["runId"])
            code, out, err = await cli(home, provider, "sessions", "--json")
            check(code == 0, err)
            identifier = json.loads(out)["sessions"][0]["id"]
            with database(home) as db:
                before = db.execute("SELECT * FROM spend_daily ORDER BY day").fetchall()
            with database(home) as db:
                before_decline = db.execute("SELECT * FROM events ORDER BY seq").fetchall()
            declined, message, diagnostic = await cli(home, provider, "sessions", "delete", identifier)
            assert_delete_refusal(declined,message,diagnostic)
            with database(home) as db:
                check(db.execute("SELECT * FROM events ORDER BY seq").fetchall() == before_decline,
                      "unconfirmed deletion changed stored conversation")
            code, _, err = await cli(home, provider, "sessions", "delete", identifier, "--yes")
            check(code == 0, err)
            code, out, err = await cli(home, provider, "sessions", "--json")
            check(code == 0 and not json.loads(out)["sessions"], "confirmed deleted session is still discoverable")
            retired = home / "room/deleted-sessions" / identifier / "ledger.db"
            check(retired.is_file(), "retired spending archive missing")
            with sqlite3.connect(f"file:{retired}?mode=ro", uri=True) as db:
                check(db.execute("SELECT deleted FROM session_lifecycle").fetchone() == (1,), "retirement tombstone missing")
                check(db.execute("SELECT COUNT(*) FROM events").fetchone() == (0,), "conversation events survived confirmed deletion")
                check(db.execute("SELECT * FROM spend_daily ORDER BY day").fetchall() == before, "deletion lost spending history")


async def save_binary_result(home, provider, scope):
    """Exercise only the real /save entry point; assertions concern saved data."""
    master, slave = os.openpty()
    fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", 36, 120, 0, 0))
    screen = TerminalProcess(home, provider.env(home))
    screen.master = master
    transcript = screen.raw
    loop = asyncio.get_running_loop()
    os.set_blocking(master, False)

    def read_terminal():
        screen.consume()
        if len(transcript) > 500_000:
            del transcript[:-250_000]

    def acknowledged(path):
        return any("Saved " in line and path.name in line for line in screen.text().splitlines())

    def child_terminal():
        os.setsid()
        fcntl.ioctl(0, termios.TIOCSCTTY, 0)

    loop.add_reader(master, read_terminal)
    process = None
    try:
        process = await asyncio.create_subprocess_exec(
            str(BINARY), "--env-file", "/dev/null", "--data-dir", "room", "-r", "--expert",
            cwd=home, env=provider.env(home, TERM="xterm-256color", SQUAD_FX="off"),
            stdin=slave, stdout=slave, stderr=slave, preexec_fn=child_terminal)
        os.close(slave)
        slave = None
        for _ in range(400):
            if b"\x1b[?2004h" in transcript:
                break
            check(process.returncode is None, f"TUI exited during /save startup: {transcript[-1000:]!r}")
            await asyncio.sleep(.025)
        check(b"\x1b[?2004h" in transcript, "TUI did not enable its input reader")
        # Input initialization precedes the initial render by a short event-loop
        # turn; wait for actual screen output before entering a command.
        for _ in range(200):
            if len(transcript) > 500:
                break
            await asyncio.sleep(.025)
        os.write(master, b"\x1b")
        await asyncio.sleep(.2)
        destination = Path(home) / ("saved-" + scope + ".md")
        command = ("/save " + destination.name).encode()
        os.write(master, b"\x1b[200~" + command + b"\x1b[201~\r")
        for _ in range(400):
            if destination.is_file() and destination.stat().st_size and acknowledged(destination):
                break
            await asyncio.sleep(.025)
        check(destination.is_file() and acknowledged(destination), f"{scope} /save did not acknowledge completed artifact: {transcript[-1500:]!r}")
        text = destination.read_text()
        check(len(text) > (0 if scope == "message" else 100), f"{scope} /save produced empty result")
        check("fixture-key" not in text and "/sessions/" not in text, "saved result leaked private material")
        check(destination.stat().st_mode & 0o077 == 0, "saved result file not private")
        before = destination.read_bytes()
        await asyncio.sleep(.2)
        numbered = []
        for _ in range(2):
            existing = set(Path(home).glob("*.md"))
            os.write(master, b"\x1b")
            await asyncio.sleep(.1)
            os.write(master, b"\x1b[200~/save\x1b[201~\r")
            for _ in range(400):
                created = set(Path(home).glob("*.md")) - existing
                if len(created) == 1 and acknowledged(next(iter(created))):
                    break
                await asyncio.sleep(.025)
            check(len(created) == 1, f"default /save did not create exactly one artifact: {created}; {transcript[-600:]!r}")
            artifact = created.pop()
            named = re.fullmatch(r"([a-z0-9][a-z0-9-]*)-(\d+)\.md", artifact.name)
            check(named is not None, f"invalid default /save filename: {artifact.name}")
            prior = [int(match[1]) for path in existing
                     if (match := re.fullmatch(re.escape(named[1]) + r"-(\d+)\.md", path.name))]
            check(int(named[2]) == max(prior, default=0) + 1, "default /save did not increment highest existing number")
            check(artifact.read_bytes() == before, "numbered /save changed the saved result")
            check(artifact.stat().st_mode & 0o077 == 0, "numbered result not private")
            numbered.append(artifact)
            await asyncio.sleep(.2)
        check(numbered[0].stem.rsplit("-", 1)[0] == numbered[1].stem.rsplit("-", 1)[0],
              "default prompt slug changed between saves")
        os.write(master, b"\x1b")
        await asyncio.sleep(.1)
        os.write(master, b"\x1b[200~" + command + b"\x1b[201~\r")
        for _ in range(400):
            if "already exists" in screen.text():
                break
            await asyncio.sleep(.025)
        check("already exists" in screen.text(), "explicit /save did not acknowledge overwrite refusal")
        check(destination.read_bytes() == before, "explicit /save overwrote an existing file")
        process.terminate()
        try:
            await asyncio.wait_for(process.wait(), 12)
        except asyncio.TimeoutError as error:
            raise AssertionError("owned TUI process did not stop after /save") from error
    finally:
        if process is not None and process.returncode is None:
            process.kill()
            await process.wait()
        loop.remove_reader(master)
        os.close(master)
        if slave is not None:
            os.close(slave)


ALIASES = {
    'data-session-delete':['data-session-delete-confirmed','data-session-delete-confirmation','data-session-delete-file-policy'],
    'data-session-delete-no-refund':['data-session-delete-confirmed','data-session-delete-file-policy'],
    'data-session-deleted-selection':['data-session-delete-file-policy'],
    "mcp-option-mcp-oauth-subject": ["mcp-http-oauth"],
    "mcp-option-mcp-oauth-audience": ["mcp-http-oauth"],
    "mcp-option-mcp-oauth-issuer": ["mcp-http-oauth"],
    "data-session-create": ["mcp-stdio-ask"],
    "data-session-resume": ["data-export-room-roundtrip"],
    "data-event-replay": ["data-export-room-roundtrip"],
    "data-export-room": ["data-export-room-roundtrip"],
    "data-money-admission": ["mcp-stdio-daily-limit", "mcp-http-daily-limit", "data-money-stateful-property"],
    "data-money-reconcile": ["data-money-stateful-property"],
    "data-money-failure-refund": ["data-money-stateful-property"],
    "data-money-cancel-refund": ["mcp-stdio-cancel-spend", "mcp-http-cancel-spend"],
    "data-money-per-run-ceiling": ["mcp-stdio-ceiling", "mcp-http-ceiling", "mcp-existing-binary-suite"],
    "data-money-free-paid": ["mcp-stdio-free-paid", "mcp-http-free-paid"],
    "data-budget-daily-max-usd": ["mcp-stdio-daily-limit", "mcp-http-daily-limit"],
    "data-budget-debate-confirm-usd": ["mcp-existing-binary-suite"],
    "mcp-path-rules": ["mcp-stdio-path-rules", "mcp-http-path-rules"],
    "mcp-progress": ["mcp-existing-binary-suite"],
    "mcp-tasks": ["mcp-existing-binary-suite"],
    "mcp-limits": ["mcp-existing-binary-suite", "mcp-stdio-running-task-limit", "mcp-http-running-task-limit",
                   "mcp-stdio-retained-task-limit", "mcp-http-retained-task-limit"],
    "mcp-http-bind-defaults": ["mcp-http-bind-policy", "mcp-existing-binary-suite"],
    "data-money-price-display": ["mcp-stdio-roster", "mcp-http-roster"],
    "data-money-failover-property": ["data-money-stateful-property"],
    "data-save-room": ["data-export-room-roundtrip"],
    "data-model-deprecated": ["data-model-catalog-load", "data-model-catalog-removed"],
    "mcp-option-mcp-allow-self-confirm": ["mcp-existing-binary-suite"],
    "mcp-option-mcp-http": ["mcp-http-bind-policy", "mcp-http-roster"],
    "mcp-option-mcp-allow-remote": ["mcp-http-bind-policy"],
    "mcp-option-mcp-allow-path": ["mcp-stdio-path-rules", "mcp-http-path-rules"],
    "mcp-option-mcp-token-file": ["mcp-http-auth", "mcp-http-bind-policy"],
    "mcp-option-mcp-public-url": ["mcp-http-bind-policy"],
    "data-option-export-scope": ["data-export-room-roundtrip", "data-export-debate", "data-export-tournament"],
    "data-option-export-id": ["data-export-debate", "data-export-tournament"],
    "data-option-export-output": ["data-export-room-roundtrip"],
    "data-export-existing-permissions": ["data-export-room-roundtrip"],
    "data-logs-existing-permissions": ["data-logs"],
    "data-credential-reflection-storage": ["mcp-stdio-reflected-credential", "mcp-http-reflected-credential"],
    "data-credential-reflection-error": ["mcp-stdio-reflected-credential", "mcp-http-reflected-credential"],
}



# Source-contract rows reuse the original evidence IDs, which remain stable.
ALIASES.update({contract: [original] for original, contract in LATER_DUPLICATE_IDS.items()})

# Delivery rows require direct field observations on both transports. There is
# deliberately no fallback to a companion suite, alias, or prose proof column.
DELIVERY_CONTRACT_ROWS = {
    "mcp-output-" + field for field in (
        "data", "done", "durable-mcp", "encoding", "expires-in-seconds", "instructions",
        "next-call", "next-offset", "offset", "result-id", "result-recovery", "task-retention-seconds",
        "total-bytes", "truncated", "at", "freequota", "paid-continuation", "reset-at", "run-id", "text", "tool",
        "freequota-code", "freequota-reset-at")
} | {"mcp-input-readresultargs-result-id", "mcp-input-readresultargs-offset"}

def inventory_results():
    """Include uncovered feature rows in the machine-readable release result."""
    rows = inventory_rows((ROOT / "docs/e2e/features-mcp-data.md").read_text())
    for identifier, _, proof in rows:
        if identifier in RESULTS:
            continue
        if proof.strip().startswith("NOT APPLICABLE"):
            RESULTS[identifier] = {"status": "NOT_APPLICABLE", "detail": proof.strip()}
            continue
        dependencies = ALIASES.get(identifier)
        observed = OUTPUT_PROOFS.get(identifier, set())
        passing_observations = sorted(case for case in observed if RESULTS.get(case, {}).get("status") == "PASS")
        if identifier in DELIVERY_CONTRACT_ROWS or identifier.startswith("mcp-output-") and observed:
            transport_evidence = {transport: sorted(case for case in observed
                if case.startswith("mcp-"+transport+"-") and RESULTS.get(case,{}).get("status")=="PASS")
                for transport in ("stdio","http")}
            status = transport_gate({key:"PASS" if value else "FAIL" for key,value in transport_evidence.items()})
            RESULTS[identifier] = {"status":status,"transports":transport_evidence,
                                  "evidence":passing_observations}
            continue

        if passing_observations:
            dependencies = passing_observations
        if identifier.startswith("mcp-input-") and not identifier.startswith("mcp-input-readresultargs-"):
            dependencies = ["mcp-stdio-fields", "mcp-http-fields", "mcp-existing-binary-suite"]
        if identifier.startswith("data-save-") and identifier != "data-save-room":
            dependencies = [identifier.replace("data-save-", "data-export-", 1)]
        if dependencies and all(d in RESULTS for d in dependencies):
            statuses = [RESULTS[d]["status"] for d in dependencies]
            status = "PASS" if all(s == "PASS" for s in statuses) else "FAIL"
            RESULTS[identifier] = {"status": status, "evidence": dependencies}
        else:
            RESULTS[identifier] = {"status": "GAP", "detail": proof.strip()}
        print(f"{identifier:65} {RESULTS[identifier]['status']}", flush=True)


EXPORT_COMMANDS = {
    "debate": "@member0 @member1 $debate Compare designs @judge",
    "tournament": "@all $tournament Propose a service",
    "grill": "@all $grill Build a database service",
    "census": "@all $census Build a database service",
    "crosscheck": "@all $crosscheck Maintain service.\n--\nKeep the service available; no extra staff.",
    "survey": "@all $survey Why test software?",
    "probe": "@all $probe Intermittent noise, fan ruled out, inspect indicator only",
    "forge": "@all $forge Write a concise announcement -- Keep it direct",
    "forecast": "@all $forecast Will the project launch by 2027-12-31?",
    "decide": "@all $decide Choose a database",
    "negotiate": "@all $negotiate Reliable delivery -- Supplier needs cash",
    "blow_it_up": "@all $blow_it_up ```All requests are accepted without authentication.``` -- access abuse",
    "negative_nancy": "@all $negative_nancy --rounds 1 All requests are accepted without authentication.",
    "readback": "@all $readback The service retains records. The operator deletes backups. The client retries requests.",
    "debug": "@all $debug DNS resolution fails",
    "bass_ackwards_prd": "@all $bass_ackwards_prd a self-hosted status page for a small SaaS, live with alerts",
    "trace": "@all $trace Retention\n--\nRecords are retained for thirty days.",
    "rank": "@all $rank prioritize by user impact\n--\nRepair data loss\nImprove search\nRefresh icons",
    "tune": "$TUNE_GENERATIONS=1 @all $tune PROMPT answer clearly\n--\nprovide helpful concise answers",
}


async def export_scope_case(scope):
    with tempfile.TemporaryDirectory(prefix="squad-export-scope-") as directory:
        home = Path(directory)
        async with Provider(members=6) as provider:
            if scope in ("negative_nancy", "blow_it_up", "forge", "grill", "tournament"):
                async with Server(home, provider) as server:
                    result = await server.tool("squad_" + scope, direct_args("squad_" + scope))
                    check(result["status"] == "COMPLETE", f"{scope} direct contest failed")
                code, out, err = 0, "", ""
            else:
                code, out, err = await cli(home, provider, "send", EXPORT_COMMANDS[scope], "--yes", "--json")
            records = [json.loads(line) for line in out.splitlines() if line.strip()]
            paused = code == 1 and any(r.get("type") == "contest.awaiting_human" for r in records)
            check(code == 0 or paused, f"{scope} run failed (exit {code}): {err[-800:]} {out[-1200:]}")
            with database(home) as db:
                row = db.execute("SELECT contest_id,active,state_json FROM contests ORDER BY rowid DESC LIMIT 1").fetchone()
            check(row, "no saved contest")
            # Real human gates are answered through the binary; never patch rows.
            for _ in range(12):
                if not row[1]:
                    break
                state = json.loads(row[2])
                phase = state.get("state", state.get("status", ""))
                if scope == "census" and phase == "WAITING_FOR_PLAN":
                    with database(home) as db:
                        check(db.execute("SELECT COUNT(*) FROM events WHERE kind='census.report'").fetchone()[0] > 0,
                              "Census paused without a completed report")
                    answer = "/stop"
                elif "PICK" in phase or "COLLECT" in phase or phase == "WAITING_FOR_PARTICIPANTS":
                    answer = "@member0 @member1" if scope == "debate" else "@member0"
                elif scope == "debug":
                    answer = "/answer O1 resolver returned no address"
                elif scope == "readback":
                    answer = "/continue"
                else:
                    answer = "/answer Keep authentication and a rollback drill."
                code, out, err = await cli(home, provider, "send", answer, "--yes", "--json")
                records = [json.loads(line) for line in out.splitlines() if line.strip()]
                paused = code == 1 and any(r.get("type") == "contest.awaiting_human" for r in records)
                stopped = scope == "census" and answer == "/stop" and any(
                    r.get("event", {}).get("payload", {}).get("status") == "STOPPED" for r in records)
                check(code == 0 or paused or stopped, f"{scope} continuation failed; state={row[2]}: {err[-500:]} {out[-1000:]}")
                with database(home) as db:
                    row = db.execute("SELECT contest_id,active,state_json FROM contests ORDER BY rowid DESC LIMIT 1").fetchone()
            check(not row[1], f"{scope} never completed: {row[2]}")
            count = len(await provider.traffic())
            code, machine, err = await cli(home, provider, "export", scope, row[0], "--json")
            check(code == 0, f"{scope} stdout export failed: {err}")
            record = json.loads(machine)
            check(record["schemaVersion"] == 1 and record["command"] == "export", "invalid export machine record")
            stdout = record["text"]
            check(len(stdout) > 100, f"{scope} stdout export was incomplete")
            output = home / (scope + ".md")
            code, out, err = await cli(home, provider, "export", scope, row[0], "-o", str(output))
            check(code == 0 and output.read_text() == stdout, f"{scope} file export mismatch: {err}")
            check(len(await provider.traffic()) == count, "export made provider calls")
            await save_binary_result(home, provider, scope)
            check(len(await provider.traffic()) == count, "saving resumed result generated provider calls")
        ledger(home)


async def case(feature, function, *args, mandatory=False):
    if not mandatory and os.environ.get("SQUAD_E2E_FILTER") and not re.search(os.environ["SQUAD_E2E_FILTER"], feature):
        return
    start = time.monotonic()
    context = ACTIVE_FEATURE.set(feature)
    scope = str(uuid.uuid4())
    scope_token = case_resources.SCOPE.set(scope)
    try:
        await function(*args)
        result = {"status": "PASS"}
    except NeedsDevBuild as error:
        result = {"status": "NEEDS_DEV_BUILD", "detail": str(error)}
    except Exception as error:
        trace = error.__traceback__
        while trace and trace.tb_next:
            trace = trace.tb_next
        location = f" ({Path(trace.tb_frame.f_code.co_filename).name}:{trace.tb_lineno})" if trace else ""
        result = {"status": "FAIL", "detail": f"{type(error).__name__}: {error}{location}"}
        expected = EXPECTED_FAILURES.get(feature)
        if expected and expected in str(error):
            result["status"] = "XFAIL"
    finally:
        try:
            await case_resources.finish(scope)
        except Exception as cleanup_error:
            result = {"status":"FAIL", "detail":str(cleanup_error)}
        case_resources.SCOPE.reset(scope_token)
        ACTIVE_FEATURE.reset(context)
    result["seconds"] = round(time.monotonic() - start, 3)
    RESULTS[feature] = result
    transport_match = re.match(r"mcp-(stdio|http)-(.+)", feature)
    if transport_match:
        TRANSPORT_RESULTS.setdefault("mcp-"+transport_match[2], {})[transport_match[1]] = {"status":result["status"]}
        result["claimedTransports"] = [transport_match[1]]
    elif feature in TRANSPORT_RESULTS:
        result["claimedTransports"] = ["stdio", "http"]
    print(f"{feature:65} {result['status']} {result.get('detail', '')}", flush=True)


async def prerequisites_case():
    global BINARY, FIXTURE, COMPANION, SNAPSHOT, ARTIFACT_HEADER, COMPANION_TEST_NAMES
    SNAPSHOT = tempfile.TemporaryDirectory(prefix="squad-e2e-binary-")
    companion = Path(os.environ.get("SQUAD_E2E_MCP_TESTS", FIXTURE.parent.parent / "squad-mcp-companion"))
    receipt_path = Path(os.environ.get("SQUAD_E2E_TOOLS_MANIFEST", FIXTURE.parent.parent / "squad-e2e-tools.json"))
    receipt = json.loads(receipt_path.read_text())
    check(receipt["sourceFingerprint"] == artifact_identity.source_fingerprint(ROOT),
          "helper sources changed: run scripts/e2e/prepare-mcp-data.py")

    for role, source, name in (("binary",BINARY,"squad"),("fixture",FIXTURE,"mock_openrouter"),("companion",companion,"mcp-companion")):
        if role != "binary":
            check(artifact_identity.digest(source) == receipt["artifacts"][role]["sha256"],
                  "helper SHA-256 mismatch before use: " + role)
        pin = await artifact_identity.freeze(source, Path(SNAPSHOT.name)/name, role)
        if role == "binary":
            for field, setting in (("version","SQUAD_E2E_EXPECT_BINARY_VERSION"),("sourceCommit","SQUAD_E2E_EXPECT_BINARY_SOURCE_COMMIT")):
                if os.environ.get(setting):
                    check(pin.record[field] == os.environ[setting], "binary " + field + " pin mismatch")
        if role != "binary":
            check(pin.record["sourceCommit"] == receipt["sourceCommit"], "helper source commit mismatch")
            pin.record["sourceFingerprint"] = receipt["sourceFingerprint"]
        PINS[role]=pin
        ARTIFACT_HEADER[role]=pin.record
        print("Artifact: "+json.dumps(pin.record,sort_keys=True),flush=True)
    BINARY,FIXTURE,COMPANION=(PINS[k].path for k in ("binary","fixture","companion"))
    COMPANION_TEST_NAMES=await artifact_identity.companion_tests(COMPANION)
    check(BINARY.is_file() and os.access(BINARY, os.X_OK), "squad binary missing or not executable")
    check(FIXTURE.is_file() and os.access(FIXTURE, os.X_OK),
          "offline fixture missing: build squad-cli --example mock_openrouter or set SQUAD_E2E_FIXTURE")


def print_feature_table():
    print(f"{'Feature ID':65} {'Status':17} {'stdio':17} http")
    for identifier, result in sorted(RESULTS.items()):
        transport = TRANSPORT_RESULTS.get(identifier, {})
        columns = {}
        for name in ('stdio', 'http'):
            if name in result.get('claimedTransports', []) and name not in transport:
                columns[name] = result['status']
            elif name in transport:
                columns[name] = transport[name]['status']
            elif name in result.get('transports', {}):
                columns[name] = 'PASS' if result['transports'][name] else 'FAIL'
            else:
                columns[name] = '-'
        print(f"{identifier:65} {result['status']:17} {columns['stdio']:17} {columns['http']}")


def write_report():
    for pin in PINS.values():
        try:
            pin.verify()
        except AssertionError as error:
            RESULTS["data-e2e-prerequisites"] = {"status":"FAIL", "detail":"final artifact identity mismatch: "+str(error)}
    if 'fixture' in PINS:
        try:
            check(artifact_identity.source_fingerprint(ROOT) == PINS['fixture'].record['sourceFingerprint'],
                  'source tree changed after artifact bootstrap')
        except AssertionError as error:
            RESULTS['data-e2e-prerequisites'] = {'status':'FAIL','detail':str(error)}
    destination = Path(os.environ.get("SQUAD_E2E_RESULT", ROOT / "mcp-data-results.json"))
    destination.write_text(json.dumps({"schemaVersion": 1, "artifacts": ARTIFACT_HEADER, "negativeChecks": NEGATIVE_CHECKS, "deleteSafetyEvidence": DELETE_SAFETY_EVIDENCE, "transports": TRANSPORT_RESULTS, "binary": str(SOURCE_BINARY or BINARY),
                                      "executionSnapshot": SNAPSHOT is not None,
                                      "completeInventory": not bool(os.environ.get("SQUAD_E2E_FILTER") or os.environ.get("SQUAD_E2E_NEGATIVE")),
                                      "diagnosticFilter": os.environ.get("SQUAD_E2E_FILTER"),
                                      "seededFault": os.environ.get("SQUAD_E2E_NEGATIVE"),
                                      "inputMode": "SQUAD_BIN" if os.environ.get("SQUAD_BIN") else "positional",
                                      "needsDevBuildCount": sum(r["status"] == "NEEDS_DEV_BUILD" for r in RESULTS.values()),
                                      "binarySha256": hashlib.sha256(BINARY.read_bytes()).hexdigest() if BINARY.is_file() else None,
                                      "features": RESULTS, "historicalSchemaShapes": SCHEMA_SHAPES,
                                      "releasedUpgrade": RELEASE_EVIDENCE,
                                      "outputFieldEvidence": {field: sorted(case for case in cases if RESULTS.get(case, {}).get("status") == "PASS")
                                                              for field, cases in OUTPUT_PROOFS.items()}}, indent=2) + "\n")
    print_feature_table()
    print(f"JSON: {destination}")
    counts = {status: sum(r["status"] == status for r in RESULTS.values()) for status in ("PASS", "FAIL", "XFAIL", "GAP", "NOT_APPLICABLE", "NEEDS_DEV_BUILD")}
    print("Feature counts: " + json.dumps(counts, sort_keys=True))
    return int(any(r["status"] not in ("PASS", "NOT_APPLICABLE") for r in RESULTS.values()))


async def main():
    global BINARY, FIXTURE, SOURCE_BINARY, SNAPSHOT
    case_resources.install_factory(asyncio.get_running_loop())
    check(len(sys.argv) == 2, "usage: mcp_data.py BINARY")
    BINARY = Path(sys.argv[1]).resolve()
    SOURCE_BINARY = BINARY
    if os.environ.get("SQUAD_E2E_FIXTURE"):
        FIXTURE = Path(os.environ["SQUAD_E2E_FIXTURE"]).resolve()
    else:
        targets = [BINARY.parent / "examples/mock_openrouter",
                   ROOT / "target/debug/examples/mock_openrouter",
                   Path.home() / "squad-targets/e2e-data/debug/examples/mock_openrouter"]
        if os.environ.get("CARGO_TARGET_DIR"):
            targets.insert(0, Path(os.environ["CARGO_TARGET_DIR"]) / "debug/examples/mock_openrouter")
        FIXTURE = next((path.resolve() for path in targets if path.is_file()), targets[0].resolve())
    await case("data-e2e-prerequisites", prerequisites_case, mandatory=True)
    if RESULTS.get("data-e2e-prerequisites", {}).get("status") == "FAIL":
        return write_report()
    if os.environ.get("SQUAD_E2E_NEGATIVE"):
        from harness_checks import seeded_fault
        await case("_seeded_fault", seeded_fault, sys.modules[__name__], os.environ["SQUAD_E2E_NEGATIVE"], mandatory=True)
        return write_report()
    from harness_checks import negative_checks
    await case("data-harness-negative-proofs", negative_checks, sys.modules[__name__])
    for transport in ("stdio", "http"):
        for name in DIRECT + LEGACY:
            suffix = name.removeprefix('squad_').replace('_', '-')
            if name == "squad_result_read": suffix += "-arguments"
            await case(f"mcp-{transport}-{suffix}", protocol_case, transport, name)
        await case(f"mcp-{transport}-daily-limit", daily_case, transport)
        await case(f"mcp-{transport}-cumulative-daily", cumulative_daily_case, transport)
        await case(f"mcp-{transport}-context-recovery", context_recovery_case, transport)
        await case(f"mcp-{transport}-concurrent", concurrency_case, transport)
        await case(f"mcp-{transport}-cancel-spend", cancellation_case, transport)
    await case("data-export-room-roundtrip", export_case)
    await case("data-money-stateful-property", money_property_case)
    await case("data-released-v080-upgrade", released_case)
    await case("data-released-v080-version-step", version_step_case)
    await case("data-newer-schema-diagnostic", newer_schema_case)
    # Immutable v0.8.0 cannot acquire a better diagnostic retroactively.
    for version in range(1, CURRENT_SCHEMA + 1):
        await case(f"data-migration-{version:02}", migration_case, version)
    await case("data-migration-24-nancy-branch", migration_case, 24, True)
    from dev_proofs import clock_case, race_case
    await case("mcp-output-task-error", clock_case, sys.modules[__name__])
    await case("mcp-material-directory-swap", race_case, sys.modules[__name__])
    from oauth_fixture import oauth_case
    await case("mcp-http-oauth", oauth_case, sys.modules[__name__])
    await case("mcp-http-auth", auth_case)
    await case("mcp-http-bind-policy", bind_case)
    await case("data-model-catalog-removed", removed_model_case)
    await case("data-model-catalog-load", catalog_case)
    await case("data-model-proven", proven_model_case)
    await case("data-model-failover-exhaustion", failover_case)
    await case("data-model-judge-fallback", judge_fallback_case)
    for transport in ("stdio", "http"):
        await case(f"mcp-{transport}-path-rules", paths_case, transport)
        await case(f"mcp-{transport}-free-paid", free_paid_case, transport)
        await case(f"mcp-{transport}-alias-pin-refusal", alias_pin_case, transport)
        await case(f"mcp-{transport}-startup-no-probes", startup_no_probes_case, transport)
        await case(f"mcp-{transport}-redaction", redaction_case, transport)
        await case(f"mcp-{transport}-reflected-credential", reflected_credential_case, transport)
        await case(f"mcp-{transport}-attack-recovery", attack_recovery_case, transport)
        await case(f"mcp-{transport}-rich-report", rich_report_case, transport)
        await case(f"mcp-{transport}-ceiling", ceiling_case, transport)
        await case(f"mcp-{transport}-billing-notices", billing_notices_case, transport)
        await case(f"mcp-{transport}-fields", fields_case, transport)
        await case(f"mcp-{transport}-result-read", delivery_case, transport)
        await case(f"mcp-{transport}-delivery-quota", delivery_case, transport, True)
    await case("data-logs", logs_case)
    await case("data-session-list", sessions_case)
    await case("data-session-delete-confirmed", confirmed_delete_case)
    await case("data-session-rename", missing_session_lifecycle_case, "rename")
    from delete_proofs import (confirmation_case, file_policy_case, rename_history_case,
                              writer_metadata_case, path_refusal_case, clean_confirmation_case,
                              receipt_exclusive_case)
    module=sys.modules[__name__]
    await case('data-session-rename-history',rename_history_case,module)
    await case('data-session-delete-confirmation',confirmation_case,module)
    await case('data-session-delete-file-policy',file_policy_case,module)
    await case('data-session-writer-metadata',writer_metadata_case,module)
    for identifier in ('directory','database','hardlink'):
        feature='data-session-delete-'+identifier+'-refusal'
        EXPECTED_FAILURES[feature]='E2E-DATA-005'
        await case(feature,path_refusal_case,module,identifier)
    for feature,function in (('data-session-delete-receipt-exclusive',receipt_exclusive_case),
                             ('data-session-delete-confirmation-clean',clean_confirmation_case)):
        if feature != 'data-session-delete-receipt-exclusive':
            EXPECTED_FAILURES[feature]='E2E-DATA-005'
        await case(feature,function,module)
    await case("data-config-storage", configuration_case)
    await case("data-credential-storage", credential_storage_case)
    await case("data-model-roster-edit", credential_storage_case, True)
    await case("data-model-default-roster", default_roster_case)
    await case("data-writer-version-marker", writer_marker_case)
    for scope in EXPORT_COMMANDS:
        await case("data-export-" + scope.replace("_", "-"), export_scope_case, scope)
    await case("mcp-existing-binary-suite", existing_mcp_case)
    await asyncio.gather(*(case(f"mcp-{transport}-running-task-limit", running_task_limit_case, transport)
                           for transport in ("stdio", "http")))
    await asyncio.gather(*(case(f"mcp-{transport}-retained-task-limit", retained_task_limit_case, transport)
                           for transport in ("stdio", "http")),
                         case("mcp-http-idle-session", idle_http_session_case))
    if not os.environ.get("SQUAD_E2E_FILTER"):
        inventory_results()
    check(bool(RESULTS), "test filter matched no cases")
    return write_report()


if __name__ == "__main__":
    try:
        sys.exit(asyncio.run(main()))
    finally:
        if SNAPSHOT is not None:
            SNAPSHOT.cleanup()
