# 🧪 Worked MCP calls from the offline fixture

These historical requests and result excerpts come from [the retained fixture dataset](reports/mcp-conformance/examples.json). The final server recheck used build `1deb329f54450b464bc9ee9cbc6432bde241930f`, recorded in [postmerge.json](reports/mcp-conformance/postmerge.json), with the official Python SDK and the `happy` loopback fixture. All replies, prices
and costs are synthetic. No real provider was contacted. Full envelopes include
additional evidence, warnings and recovery options.

🛠️ Run the [client harness](../scripts/mcp-conformance/README.md) to reproduce them.
The harness configures `member0`, `member1`, `member2` and `fixture/judge`, a zero
confirmation threshold and synthetic credentials. `max_usd: 100` authorizes only
these fixture examples; select a separately authorized ceiling for paid providers.

IDs, timestamps, entry order and report locations below belong to a disposable
run. Report roots are normalized to `/workspace/squad-mcp-reports/`. Read IDs and
paths from your own response rather than reusing these values. The legacy calls
prepare and decline pending estimates and incur no synthetic provider charge.

```mermaid
flowchart LR
    A[Discover roster] --> B[Submit direct review]
    B --> C[Read structured result and report_path]
    C --> D[Pass report_path as another review path]
    E[Legacy ask or tournament start] --> F[Inspect pending estimate]
    F --> G[Decline and inspect durable result]
```

| Workflow | Input | Result to keep |
| --- | --- | --- |
| Direct review | Exactly one of `subject` or `path`, selected members and authorization | `report_path` and full plan/evidence |
| Roster discovery | `{}` | Configured nicknames and price/accounting context |
| Durable legacy run | Prompt, participants and optional request UUID | Returned `runId` for status, confirmation, cancellation and result |

## 🧰 `squad_negative_nancy`

Request to `tools/call`:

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

<details>
<summary>📤 Fixture structuredContent excerpt</summary>

```json
{
  "summary": "1 failure reason remains. Review the findings before using the revised plan.",
  "status": "COMPLETE",
  "report_path": "/workspace/squad-mcp-reports/01a23e63-cd91-7421-98e5-2d95341ad606.md",
  "findings": [
    {
      "raised_by": [
        {
          "afterRevision": false,
          "evidence": "The supplied plan does not bound demand or prove its release checks under load.",
          "member": "member0",
          "round": 1
        },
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
            "member": "member0",
            "round": 1
          },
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

</details>

## 🧰 `squad_blow_it_up`

Request to `tools/call`:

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

<details>
<summary>📤 Fixture structuredContent excerpt</summary>

```json
{
  "summary": "Attack and challenge complete. Review the ranked surviving findings and saved report.",
  "status": "COMPLETE",
  "report_path": "/workspace/squad-mcp-reports/01a23e63-cec7-7596-90a2-016fe8cc1528.md",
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

</details>

## 🧰 `squad_tournament`

Request to `tools/call`:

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

<details>
<summary>📤 Fixture structuredContent excerpt</summary>

```json
{
  "summary": "Peer tournament complete. Review the champion plan, placements and saved report.",
  "status": "COMPLETE",
  "report_path": "/workspace/squad-mcp-reports/01a23e63-d060-7297-9769-289ce95c51d8.md",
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

</details>

## 🧰 `squad_grill`

Request to `tools/call`:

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

<details>
<summary>📤 Fixture structuredContent excerpt</summary>

```json
{
  "summary": "Cross-examination complete. Review the revised plan, questions and saved report.",
  "status": "COMPLETE",
  "report_path": "/workspace/squad-mcp-reports/01a23e63-d347-70a2-b14b-afb664c9a2c9.md",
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

</details>

## 🧰 `squad_forge`

Request to `tools/call`:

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

<details>
<summary>📤 Fixture structuredContent excerpt</summary>

```json
{
  "summary": "Drafting, critique and fusion complete. Review the champion plan and saved report.",
  "status": "COMPLETE",
  "report_path": "/workspace/squad-mcp-reports/01a23e63-d4e7-774b-ba59-de9d8cf1e234.md",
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

</details>

## 🧰 `squad_roster`

Request to `tools/call`:

```json
{
  "name": "squad_roster",
  "arguments": {}
}
```

<details>
<summary>📤 Fixture structuredContent excerpt</summary>

```json
{
  "participants": [
    {
      "nick": "member0",
      "observedAt": "2026-12-04T00:11:00.192271Z",
      "queueDepth": 0,
      "status": "idle"
    },
    {
      "nick": "member1",
      "observedAt": "2026-12-04T00:11:00.192465Z",
      "queueDepth": 0,
      "status": "idle"
    },
    {
      "nick": "member2",
      "observedAt": "2026-12-04T00:11:00.192289Z",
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
      "resolvedAt": "2026-12-04T00:10:57.800370Z",
      "resolvedSlug": "fixture/member0",
      "rosterOrder": 0
    }
  ],
  "dailySpend": {
    "day": "2026-12-03",
    "hasUnreconciledCharges": false,
    "limitUsd": 200.0,
    "reservedUsd": 0.0,
    "spentUsd": 0.001845,
    "unknownCalls": 0
  }
}
```

</details>

## 🧰 `squad_contests_list`

Request to `tools/call`:

```json
{
  "name": "squad_contests_list",
  "arguments": {}
}
```

<details>
<summary>📤 Fixture structuredContent excerpt</summary>

```json
{
  "runs": [
    {
      "contestId": "01a23e63-d060-7297-9769-289ce95c51d8",
      "errors": [],
      "estimatedUsd": 0.258051,
      "expiresAt": "2026-12-04T00:20:58.517001Z",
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
      "runId": "01a23e63-d054-740f-88da-8ac9d088958f",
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

</details>

## 🧰 `squad_ask`

Request to `tools/call`:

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

<details>
<summary>📤 Fixture structuredContent excerpt</summary>

```json
{
  "droppedMembers": [],
  "errors": [],
  "estimatedUsd": 0.009573,
  "expiresAt": "2026-12-04T00:21:00.358223+00:00",
  "kind": "question",
  "modelChecks": {
    "models": [
      {
        "cachedAgeSeconds": null,
        "detail": "check skipped",
        "free": false,
        "latencyMs": 0,
        "model": "fixture/member0",
        "nick": "member0",
        "ok": true,
        "priceKnown": true,
        "readiness": null,
        "response": null
      },
      {
        "cachedAgeSeconds": null,
        "detail": "check skipped",
        "free": false,
        "latencyMs": 0,
        "model": "fixture/member1",
        "nick": "member1",
        "ok": true,
        "priceKnown": true,
        "readiness": null,
        "response": null
      },
      {
        "cachedAgeSeconds": null,
        "detail": "check skipped",
        "free": false,
        "latencyMs": 0,
        "model": "fixture/member2",
        "nick": "member2",
        "ok": true,
        "priceKnown": true,
        "readiness": null,
        "response": null
      },
      {
        "cachedAgeSeconds": null,
        "detail": "check skipped",
        "free": false,
        "latencyMs": 0,
        "model": "fixture/judge",
        "nick": "judge",
        "ok": true,
        "priceKnown": true,
        "readiness": null,
        "response": null
      }
    ],
    "notice": null
  },
  "participants": [
    "member0",
    "member1",
    "member2"
  ],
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
  "reservationPolicy": "Each provider attempt reserves its full bounded cost before it starts; the run can stop at the daily cap.",
  "reservedUsd": 0.0,
  "runId": "01a23e63-d760-71a8-b915-b23fdb9b9a31",
  "status": "pending_confirmation",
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
  "worstCaseUsd": 0.180138
}
```

</details>

## 🧰 `squad_tournament_start`

Request to `tools/call`:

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

<details>
<summary>📤 Fixture structuredContent excerpt</summary>

```json
{
  "contestId": "01a23e63-d7ef-7621-b45c-84d3b691a07f",
  "droppedMembers": [],
  "errors": [],
  "estimatedUsd": 0.11026733333333331,
  "expiresAt": "2026-12-04T00:21:00.435821Z",
  "modelChecks": {
    "models": [
      {
        "cachedAgeSeconds": null,
        "detail": "check skipped",
        "free": false,
        "latencyMs": 0,
        "model": "fixture/member0",
        "nick": "member0",
        "ok": true,
        "priceKnown": true,
        "readiness": null,
        "response": null
      },
      {
        "cachedAgeSeconds": null,
        "detail": "check skipped",
        "free": false,
        "latencyMs": 0,
        "model": "fixture/member1",
        "nick": "member1",
        "ok": true,
        "priceKnown": true,
        "readiness": null,
        "response": null
      },
      {
        "cachedAgeSeconds": null,
        "detail": "check skipped",
        "free": false,
        "latencyMs": 0,
        "model": "fixture/member2",
        "nick": "member2",
        "ok": true,
        "priceKnown": true,
        "readiness": null,
        "response": null
      },
      {
        "cachedAgeSeconds": null,
        "detail": "check skipped",
        "free": false,
        "latencyMs": 0,
        "model": "fixture/judge",
        "nick": "judge",
        "ok": true,
        "priceKnown": true,
        "readiness": null,
        "response": null
      }
    ],
    "notice": null
  },
  "participants": [
    "member0",
    "member1",
    "member2"
  ],
  "phase": "PREFLIGHT",
  "replay": 0,
  "reservationPolicy": "Expected cost is a forecast. Reservations grow before bounded calls; the tournament can stop at the daily cap. Room history is frozen when you submit the brief.",
  "reservedUsd": 0.165401,
  "round": 1,
  "runId": "01a23e63-d7af-77ab-8fc4-19d236ca83d4",
  "status": "pending_confirmation",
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
  "worstCaseUsd": 4.46604
}
```

</details>

## 🧰 `squad_contest_confirm`

Request to `tools/call`:

```json
{
  "name": "squad_contest_confirm",
  "arguments": {
    "run_id": "01a23e63-d760-71a8-b915-b23fdb9b9a31",
    "confirm": false
  }
}
```

<details>
<summary>📤 Fixture structuredContent excerpt</summary>

```json
{
  "droppedMembers": [],
  "errors": [],
  "estimatedUsd": 0.009573,
  "expiresAt": "2026-12-04T00:21:00.358223+00:00",
  "kind": "question",
  "modelChecks": {
    "models": [
      {
        "cachedAgeSeconds": null,
        "detail": "check skipped",
        "free": false,
        "latencyMs": 0,
        "model": "fixture/member0",
        "nick": "member0",
        "ok": true,
        "priceKnown": true,
        "readiness": null,
        "response": null
      },
      {
        "cachedAgeSeconds": null,
        "detail": "check skipped",
        "free": false,
        "latencyMs": 0,
        "model": "fixture/member1",
        "nick": "member1",
        "ok": true,
        "priceKnown": true,
        "readiness": null,
        "response": null
      },
      {
        "cachedAgeSeconds": null,
        "detail": "check skipped",
        "free": false,
        "latencyMs": 0,
        "model": "fixture/member2",
        "nick": "member2",
        "ok": true,
        "priceKnown": true,
        "readiness": null,
        "response": null
      },
      {
        "cachedAgeSeconds": null,
        "detail": "check skipped",
        "free": false,
        "latencyMs": 0,
        "model": "fixture/judge",
        "nick": "judge",
        "ok": true,
        "priceKnown": true,
        "readiness": null,
        "response": null
      }
    ],
    "notice": null
  },
  "participants": [
    "member0",
    "member1",
    "member2"
  ],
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
  "reservationPolicy": "Each provider attempt reserves its full bounded cost before it starts; the run can stop at the daily cap.",
  "reservedUsd": 0.0,
  "runId": "01a23e63-d760-71a8-b915-b23fdb9b9a31",
  "status": "cancelled",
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
  "worstCaseUsd": 0.180138
}
```

</details>

## 🧰 `squad_contest_status`

Request to `tools/call`:

```json
{
  "name": "squad_contest_status",
  "arguments": {
    "run_id": "01a23e63-d760-71a8-b915-b23fdb9b9a31"
  }
}
```

<details>
<summary>📤 Fixture structuredContent excerpt</summary>

```json
{
  "droppedMembers": [],
  "errors": [],
  "estimatedUsd": 0.009573,
  "expiresAt": "2026-12-04T00:21:00.358223+00:00",
  "kind": "question",
  "modelChecks": {
    "models": [
      {
        "cachedAgeSeconds": null,
        "detail": "check skipped",
        "free": false,
        "latencyMs": 0,
        "model": "fixture/member0",
        "nick": "member0",
        "ok": true,
        "priceKnown": true,
        "readiness": null,
        "response": null
      },
      {
        "cachedAgeSeconds": null,
        "detail": "check skipped",
        "free": false,
        "latencyMs": 0,
        "model": "fixture/member1",
        "nick": "member1",
        "ok": true,
        "priceKnown": true,
        "readiness": null,
        "response": null
      },
      {
        "cachedAgeSeconds": null,
        "detail": "check skipped",
        "free": false,
        "latencyMs": 0,
        "model": "fixture/member2",
        "nick": "member2",
        "ok": true,
        "priceKnown": true,
        "readiness": null,
        "response": null
      },
      {
        "cachedAgeSeconds": null,
        "detail": "check skipped",
        "free": false,
        "latencyMs": 0,
        "model": "fixture/judge",
        "nick": "judge",
        "ok": true,
        "priceKnown": true,
        "readiness": null,
        "response": null
      }
    ],
    "notice": null
  },
  "participants": [
    "member0",
    "member1",
    "member2"
  ],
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
  "reservationPolicy": "Each provider attempt reserves its full bounded cost before it starts; the run can stop at the daily cap.",
  "reservedUsd": 0.0,
  "runId": "01a23e63-d760-71a8-b915-b23fdb9b9a31",
  "status": "cancelled",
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
  "worstCaseUsd": 0.180138
}
```

</details>

## 🧰 `squad_contest_cancel`

Request to `tools/call`:

```json
{
  "name": "squad_contest_cancel",
  "arguments": {
    "run_id": "01a23e63-d760-71a8-b915-b23fdb9b9a31"
  }
}
```

<details>
<summary>📤 Fixture structuredContent excerpt</summary>

```json
{
  "droppedMembers": [],
  "errors": [],
  "estimatedUsd": 0.009573,
  "expiresAt": "2026-12-04T00:21:00.358223+00:00",
  "kind": "question",
  "modelChecks": {
    "models": [
      {
        "cachedAgeSeconds": null,
        "detail": "check skipped",
        "free": false,
        "latencyMs": 0,
        "model": "fixture/member0",
        "nick": "member0",
        "ok": true,
        "priceKnown": true,
        "readiness": null,
        "response": null
      },
      {
        "cachedAgeSeconds": null,
        "detail": "check skipped",
        "free": false,
        "latencyMs": 0,
        "model": "fixture/member1",
        "nick": "member1",
        "ok": true,
        "priceKnown": true,
        "readiness": null,
        "response": null
      },
      {
        "cachedAgeSeconds": null,
        "detail": "check skipped",
        "free": false,
        "latencyMs": 0,
        "model": "fixture/member2",
        "nick": "member2",
        "ok": true,
        "priceKnown": true,
        "readiness": null,
        "response": null
      },
      {
        "cachedAgeSeconds": null,
        "detail": "check skipped",
        "free": false,
        "latencyMs": 0,
        "model": "fixture/judge",
        "nick": "judge",
        "ok": true,
        "priceKnown": true,
        "readiness": null,
        "response": null
      }
    ],
    "notice": null
  },
  "participants": [
    "member0",
    "member1",
    "member2"
  ],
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
  "reservationPolicy": "Each provider attempt reserves its full bounded cost before it starts; the run can stop at the daily cap.",
  "reservedUsd": 0.0,
  "runId": "01a23e63-d760-71a8-b915-b23fdb9b9a31",
  "status": "cancelled",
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
  "worstCaseUsd": 0.180138
}
```

</details>

## 🧰 `squad_contest_result`

Request to `tools/call`:

```json
{
  "name": "squad_contest_result",
  "arguments": {
    "run_id": "01a23e63-d760-71a8-b915-b23fdb9b9a31"
  }
}
```

<details>
<summary>📤 Fixture structuredContent excerpt</summary>

```json
{
  "droppedMembers": [],
  "errors": [],
  "estimatedUsd": 0.009573,
  "expiresAt": "2026-12-04T00:21:00.358223+00:00",
  "kind": "question",
  "modelChecks": {
    "models": [
      {
        "cachedAgeSeconds": null,
        "detail": "check skipped",
        "free": false,
        "latencyMs": 0,
        "model": "fixture/member0",
        "nick": "member0",
        "ok": true,
        "priceKnown": true,
        "readiness": null,
        "response": null
      },
      {
        "cachedAgeSeconds": null,
        "detail": "check skipped",
        "free": false,
        "latencyMs": 0,
        "model": "fixture/member1",
        "nick": "member1",
        "ok": true,
        "priceKnown": true,
        "readiness": null,
        "response": null
      },
      {
        "cachedAgeSeconds": null,
        "detail": "check skipped",
        "free": false,
        "latencyMs": 0,
        "model": "fixture/member2",
        "nick": "member2",
        "ok": true,
        "priceKnown": true,
        "readiness": null,
        "response": null
      },
      {
        "cachedAgeSeconds": null,
        "detail": "check skipped",
        "free": false,
        "latencyMs": 0,
        "model": "fixture/judge",
        "nick": "judge",
        "ok": true,
        "priceKnown": true,
        "readiness": null,
        "response": null
      }
    ],
    "notice": null
  },
  "participants": [
    "member0",
    "member1",
    "member2"
  ],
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
  "reservationPolicy": "Each provider attempt reserves its full bounded cost before it starts; the run can stop at the daily cap.",
  "reservedUsd": 0.0,
  "runId": "01a23e63-d760-71a8-b915-b23fdb9b9a31",
  "status": "cancelled",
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
  "worstCaseUsd": 0.180138
}
```

</details>
