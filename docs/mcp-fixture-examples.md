# Worked MCP calls from the offline fixture

Captured on 2026-12-02 using the official Python SDK against the built server.
All replies, prices and costs below are synthetic; no real provider was contacted.
Each output is an excerpt of `structuredContent`, preserving the actual values.
Temporary report roots are replaced with `/workspace` for readability. Report
filenames and public run IDs come from the captured output; use the values from
your own live calls rather than these expired fixture locations. Full result objects
also contain mode-specific evidence, warnings and recovery options.

Run the [client harness](../scripts/mcp-conformance/README.md) to reproduce them.
Set up the fixture roster `member0`, `member1`, `member2` and `fixture/judge`
with the happy scenario. `max_usd: 100` below authorizes synthetic fixture work;
choose your own authorized ceiling for real paid providers.
The legacy examples use a zero confirmation threshold and decline a pending
preview, so their recorded cost is zero.

For each example, pass the request object to MCP `tools/call`. Start with roster
discovery, run a direct contest, then pass its returned `report_path` as `path`
to a fresh review. A complete model-generated plan remains a proposal; findings
and a successful contest do not demonstrate that the proposal was implemented.

## squad_negative_nancy

Request:

```json
{
  "name": "squad_negative_nancy",
  "arguments": {
    "subject": "Build a database service with authenticated requests, staged rollout and rollback.",
    "members": [
      "member0",
      "member1",
      "member2"
    ],
    "max_usd": 100,
    "rounds": 1
  }
}
```

Fixture result excerpt (first finding only):

```json
{
  "summary": "1 failure reason remains. Review the findings before using the revised plan.",
  "status": "COMPLETE",
  "report_path": "/workspace/squad-mcp-reports/01a23890-eead-73a7-8f7a-1fb617ce6365.md",
  "findings": [
    {
      "raised_by": [
        {
          "afterRevision": false,
          "evidence": "The supplied plan does not bound demand or prove its release checks under load.",
          "member": "member2",
          "round": 1
        },
        {
          "afterRevision": false,
          "evidence": "The supplied plan does not bound demand or prove its release checks under load.",
          "member": "member1",
          "round": 1
        },
        {
          "afterRevision": false,
          "evidence": "The supplied plan does not bound demand or prove its release checks under load.",
          "member": "member0",
          "round": 1
        }
      ],
      "rank": 1,
      "reason": {
        "alreadyRaised": 2,
        "memberCount": 3,
        "occurrences": [
          {
            "afterRevision": false,
            "evidence": "The supplied plan does not bound demand or prove its release checks under load.",
            "member": "member2",
            "round": 1
          },
          {
            "afterRevision": false,
            "evidence": "The supplied plan does not bound demand or prove its release checks under load.",
            "member": "member1",
            "round": 1
          },
          {
            "afterRevision": false,
            "evidence": "The supplied plan does not bound demand or prove its release checks under load.",
            "member": "member0",
            "round": 1
          }
        ],
        "reasonId": "R1",
        "severity": "high",
        "status": "fixed_by_revision",
        "title": "Unauthenticated requests expose records"
      },
      "status": "fixed_by_revision"
    }
  ],
  "revised_plan": "Require authenticated requests, staged rollout, capacity checks and a named operator before release.",
  "champion_answer": null,
  "placements": [],
  "cost": {
    "calls": 7,
    "costUsd": 0.000315,
    "inputTokens": 77,
    "outputTokens": 119,
    "unknownCalls": 0
  }
}
```

## squad_blow_it_up

Request:

```json
{
  "name": "squad_blow_it_up",
  "arguments": {
    "subject": "Build a database service with authenticated requests, staged rollout and rollback.",
    "members": [
      "member0",
      "member1",
      "member2"
    ],
    "max_usd": 100
  }
}
```

Fixture result excerpt (first finding only):

```json
{
  "summary": "Attack and challenge complete. Review the ranked surviving findings and saved report.",
  "status": "COMPLETE",
  "report_path": "/workspace/squad-mcp-reports/01a23890-f025-7453-93d8-55a0454bac61.md",
  "findings": [
    {
      "finding": {
        "addition": false,
        "finderCount": 3,
        "finding": {
          "blastRadius": "All stored data",
          "challengeRejection": null,
          "exploit": "Any outsider submits requests.",
          "findingId": "f1",
          "likelihood": "likely",
          "mitigation": "Authenticate and authorize each request.",
          "rebuttalStatus": "survived",
          "residual": "Credentials may still be abused.",
          "severity": "high",
          "sourceVectorIds": [
            "source-1",
            "source-2",
            "source-3",
            "source-4",
            "source-5",
            "source-6"
          ],
          "title": "Unauthenticated arbitrary requests"
        },
        "lone": false,
        "score": 9
      },
      "raised_by": [
        "member0",
        "member1",
        "member2"
      ],
      "rank": 1,
      "status": "survived"
    }
  ],
  "revised_plan": null,
  "champion_answer": null,
  "placements": [],
  "cost": {
    "calls": 7,
    "costUsd": 0.000315,
    "inputTokens": 77,
    "outputTokens": 119,
    "unknownCalls": 0
  }
}
```

## squad_tournament

Request:

```json
{
  "name": "squad_tournament",
  "arguments": {
    "subject": "Build a database service with authenticated requests, staged rollout and rollback.",
    "members": [
      "member0",
      "member1",
      "member2"
    ],
    "max_usd": 100
  }
}
```

Fixture result excerpt:

```json
{
  "summary": "Peer tournament complete. Review the champion plan, placements and saved report.",
  "status": "COMPLETE",
  "report_path": "/workspace/squad-mcp-reports/01a23890-f22f-730c-af42-282703517b8f.md",
  "findings": [],
  "revised_plan": null,
  "champion_answer": "SOURCE_fixture/member0",
  "placements": [
    {
      "nick": "member0",
      "placement": 1
    },
    {
      "nick": "member1",
      "placement": 2
    },
    {
      "nick": "member2",
      "placement": 3
    }
  ],
  "cost": {
    "calls": 13,
    "costUsd": 0.000585,
    "inputTokens": 143,
    "outputTokens": 221,
    "unknownCalls": 0
  }
}
```

## squad_grill

Request:

```json
{
  "name": "squad_grill",
  "arguments": {
    "subject": "Build a database service with authenticated requests, staged rollout and rollback.",
    "members": [
      "member0",
      "member1",
      "member2"
    ],
    "max_usd": 100,
    "rounds": 1
  }
}
```

Fixture result excerpt:

```json
{
  "summary": "Cross-examination complete. Review the revised plan, questions and saved report.",
  "status": "COMPLETE",
  "report_path": "/workspace/squad-mcp-reports/01a23890-f683-70a0-939b-9f88c5446798.md",
  "findings": [],
  "revised_plan": "A complete revised plan with bounded queues and backpressure.",
  "champion_answer": null,
  "placements": [],
  "cost": {
    "calls": 5,
    "costUsd": 0.000225,
    "inputTokens": 55,
    "outputTokens": 85,
    "unknownCalls": 0
  }
}
```

## squad_forge

Request:

```json
{
  "name": "squad_forge",
  "arguments": {
    "subject": "Build a database service with authenticated requests, staged rollout and rollback.",
    "members": [
      "member0",
      "member1",
      "member2"
    ],
    "max_usd": 100
  }
}
```

Fixture result excerpt:

```json
{
  "summary": "Drafting, critique and fusion complete. Review the champion plan and saved report.",
  "status": "COMPLETE",
  "report_path": "/workspace/squad-mcp-reports/01a23890-f937-71f4-a49a-cfb466be93d8.md",
  "findings": [],
  "revised_plan": null,
  "champion_answer": "Fused deliverable with the best opening.",
  "placements": [],
  "cost": {
    "calls": 9,
    "costUsd": 0.000405,
    "inputTokens": 99,
    "outputTokens": 153,
    "unknownCalls": 0
  }
}
```

## squad_roster

Request:

```json
{
  "name": "squad_roster",
  "arguments": {}
}
```

Fixture result excerpt:

```json
{
  "participants": [
    {
      "nick": "member0",
      "observedAt": "2026-12-02T21:02:35.805394Z",
      "queueDepth": 0,
      "status": "idle"
    },
    {
      "nick": "member1",
      "observedAt": "2026-12-02T21:02:35.805568Z",
      "queueDepth": 0,
      "status": "idle"
    },
    {
      "nick": "member2",
      "observedAt": "2026-12-02T21:02:35.805697Z",
      "queueDepth": 0,
      "status": "idle"
    }
  ],
  "models": [
    {
      "contextLength": 1000000,
      "free": false,
      "nick": "member0",
      "pricing": {
        "completion": "0.000002",
        "prompt": "0.000001"
      },
      "requestedSlug": "fixture/member0",
      "resolvedAt": "2026-12-02T21:02:32.098345Z",
      "resolvedSlug": "fixture/member0",
      "rosterOrder": 0
    }
  ],
  "dailySpend": {
    "day": "2026-12-02",
    "hasUnreconciledCharges": false,
    "limitUsd": 200.0,
    "reservedUsd": 0.0,
    "spentUsd": 0.001845,
    "unknownCalls": 0
  }
}
```

## squad_contests_list

Request:

```json
{
  "name": "squad_contests_list",
  "arguments": {}
}
```

Fixture result excerpt:

```json
{
  "runs": [
    {
      "contestId": "01a23890-f22f-730c-af42-282703517b8f",
      "errors": [],
      "estimatedUsd": 0.258051,
      "expiresAt": "2026-12-02T21:12:32.986009Z",
      "jury": "peers",
      "modelCalls": 13,
      "participants": [
        "member0",
        "member1",
        "member2"
      ],
      "phase": "COMPLETE",
      "replay": 0,
      "reservationPolicy": "Expected cost is a forecast. Reservations grow before bounded calls; the tournament can stop at the daily cap. Room history is frozen when you submit the brief.",
      "reservedUsd": 0.387077,
      "round": 2,
      "runId": "01a23890-f219-757f-9635-293fe8f2051a",
      "status": "complete",
      "usage": {
        "calls": 13,
        "costUsd": 0.000585,
        "inputTokens": 143,
        "outputTokens": 221,
        "unknownCalls": 0
      },
      "votingCalls": 6,
      "work": {
        "cancelled": 0,
        "completed": 13,
        "failed": 0,
        "queued": 0,
        "running": 0
      },
      "worstCaseUsd": 4.212612
    }
  ]
}
```

## squad_ask

Request:

```json
{
  "name": "squad_ask",
  "arguments": {
    "prompt": "Build a database service with authenticated requests, staged rollout and rollback.",
    "participants": [
      "member0",
      "member1",
      "member2"
    ]
  }
}
```

Fixture result excerpt:

```json
{
  "runId": "01a23890-fda6-70e0-9637-652a7eed6727",
  "kind": "question",
  "status": "pending_confirmation",
  "participants": [
    "member0",
    "member1",
    "member2"
  ],
  "estimatedUsd": 0.009573,
  "reservedUsd": 0.0,
  "worstCaseUsd": 0.180138,
  "usage": {
    "calls": 0,
    "costUsd": 0.0,
    "unknownCalls": 0
  },
  "work": {
    "cancelled": 0,
    "completed": 0,
    "failed": 0,
    "queued": 0,
    "running": 0
  },
  "replies": [
    {
      "error": null,
      "member": "member0",
      "reply": null,
      "status": "pending_confirmation"
    },
    {
      "error": null,
      "member": "member1",
      "reply": null,
      "status": "pending_confirmation"
    },
    {
      "error": null,
      "member": "member2",
      "reply": null,
      "status": "pending_confirmation"
    }
  ],
  "errors": []
}
```

## squad_tournament_start

Request:

```json
{
  "name": "squad_tournament_start",
  "arguments": {
    "prompt": "Build a database service with authenticated requests, staged rollout and rollback.",
    "participants": [
      "member0",
      "member1",
      "member2"
    ]
  }
}
```

Fixture result excerpt:

```json
{
  "runId": "01a23890-fe2c-70fd-bf99-34600fed7542",
  "status": "pending_confirmation",
  "participants": [
    "member0",
    "member1",
    "member2"
  ],
  "estimatedUsd": 0.11026733333333331,
  "reservedUsd": 0.165401,
  "worstCaseUsd": 4.46604,
  "usage": {
    "calls": 0,
    "costUsd": 0.0,
    "inputTokens": 0,
    "outputTokens": 0,
    "unknownCalls": 0
  },
  "work": {
    "cancelled": 0,
    "completed": 0,
    "failed": 0,
    "queued": 0,
    "running": 0
  },
  "errors": []
}
```

## squad_contest_confirm

Request:

```json
{
  "name": "squad_contest_confirm",
  "arguments": {
    "run_id": "01a23890-fda6-70e0-9637-652a7eed6727",
    "confirm": false
  }
}
```

Fixture result excerpt:

```json
{
  "runId": "01a23890-fda6-70e0-9637-652a7eed6727",
  "kind": "question",
  "status": "cancelled",
  "participants": [
    "member0",
    "member1",
    "member2"
  ],
  "estimatedUsd": 0.009573,
  "reservedUsd": 0.0,
  "worstCaseUsd": 0.180138,
  "usage": {
    "calls": 0,
    "costUsd": 0.0,
    "unknownCalls": 0
  },
  "work": {
    "cancelled": 0,
    "completed": 0,
    "failed": 0,
    "queued": 0,
    "running": 0
  },
  "replies": [
    {
      "error": null,
      "member": "member0",
      "reply": null,
      "status": "cancelled"
    },
    {
      "error": null,
      "member": "member1",
      "reply": null,
      "status": "cancelled"
    },
    {
      "error": null,
      "member": "member2",
      "reply": null,
      "status": "cancelled"
    }
  ],
  "errors": []
}
```

## squad_contest_status

Request:

```json
{
  "name": "squad_contest_status",
  "arguments": {
    "run_id": "01a23890-fda6-70e0-9637-652a7eed6727"
  }
}
```

Fixture result excerpt:

```json
{
  "runId": "01a23890-fda6-70e0-9637-652a7eed6727",
  "kind": "question",
  "status": "cancelled",
  "participants": [
    "member0",
    "member1",
    "member2"
  ],
  "estimatedUsd": 0.009573,
  "reservedUsd": 0.0,
  "worstCaseUsd": 0.180138,
  "usage": {
    "calls": 0,
    "costUsd": 0.0,
    "unknownCalls": 0
  },
  "work": {
    "cancelled": 0,
    "completed": 0,
    "failed": 0,
    "queued": 0,
    "running": 0
  },
  "replies": [
    {
      "error": null,
      "member": "member0",
      "reply": null,
      "status": "cancelled"
    },
    {
      "error": null,
      "member": "member1",
      "reply": null,
      "status": "cancelled"
    },
    {
      "error": null,
      "member": "member2",
      "reply": null,
      "status": "cancelled"
    }
  ],
  "errors": []
}
```

## squad_contest_cancel

Request:

```json
{
  "name": "squad_contest_cancel",
  "arguments": {
    "run_id": "01a23890-fda6-70e0-9637-652a7eed6727"
  }
}
```

Fixture result excerpt:

```json
{
  "runId": "01a23890-fda6-70e0-9637-652a7eed6727",
  "kind": "question",
  "status": "cancelled",
  "participants": [
    "member0",
    "member1",
    "member2"
  ],
  "estimatedUsd": 0.009573,
  "reservedUsd": 0.0,
  "worstCaseUsd": 0.180138,
  "usage": {
    "calls": 0,
    "costUsd": 0.0,
    "unknownCalls": 0
  },
  "work": {
    "cancelled": 0,
    "completed": 0,
    "failed": 0,
    "queued": 0,
    "running": 0
  },
  "replies": [
    {
      "error": null,
      "member": "member0",
      "reply": null,
      "status": "cancelled"
    },
    {
      "error": null,
      "member": "member1",
      "reply": null,
      "status": "cancelled"
    },
    {
      "error": null,
      "member": "member2",
      "reply": null,
      "status": "cancelled"
    }
  ],
  "errors": []
}
```

## squad_contest_result

Request:

```json
{
  "name": "squad_contest_result",
  "arguments": {
    "run_id": "01a23890-fda6-70e0-9637-652a7eed6727"
  }
}
```

Fixture result excerpt:

```json
{
  "runId": "01a23890-fda6-70e0-9637-652a7eed6727",
  "kind": "question",
  "status": "cancelled",
  "participants": [
    "member0",
    "member1",
    "member2"
  ],
  "estimatedUsd": 0.009573,
  "reservedUsd": 0.0,
  "worstCaseUsd": 0.180138,
  "usage": {
    "calls": 0,
    "costUsd": 0.0,
    "unknownCalls": 0
  },
  "work": {
    "cancelled": 0,
    "completed": 0,
    "failed": 0,
    "queued": 0,
    "running": 0
  },
  "replies": [
    {
      "error": null,
      "member": "member0",
      "reply": null,
      "status": "cancelled"
    },
    {
      "error": null,
      "member": "member1",
      "reply": null,
      "status": "cancelled"
    },
    {
      "error": null,
      "member": "member2",
      "reply": null,
      "status": "cancelled"
    }
  ],
  "errors": []
}
```
