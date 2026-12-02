<!-- Squad /export · complete transcript and evidence. For the shareable result, run /save. -->
Reasons this will fail

2 failure reasons remain. Review the findings before using the revised plan.

### high · R1 · Failover may replay accepted work · 3 members · survived
Already raised: 11

- @openai, before revision round 1: No drill proves that failover is safe.
- @claude, before revision round 1: No drill proves that failover is safe.
- @gemini, before revision round 1: No drill proves that failover is safe.
- @openai, before revision round 2: No drill proves that failover is safe.
- @claude, before revision round 2: No drill proves that failover is safe.
- @gemini, before revision round 2: No drill proves that failover is safe.
- @openai, after revision round 1: No drill proves that failover is safe.
- @gemini, after revision round 1: No drill proves that failover is safe.
- @claude, after revision round 1: No drill proves that failover is safe.
- @claude, after revision round 2: No drill proves that failover is safe.
- @gemini, after revision round 2: No drill proves that failover is safe.
- @openai, after revision round 2: No drill proves that failover is safe.
### high · R2 · Side effects need idempotency · 3 members · survived
Already raised: 11

- @openai, before revision round 1: A retry may repeat an external write.
- @claude, before revision round 1: A retry may repeat an external write.
- @gemini, before revision round 1: A retry may repeat an external write.
- @openai, before revision round 2: A retry may repeat an external write.
- @claude, before revision round 2: A retry may repeat an external write.
- @gemini, before revision round 2: A retry may repeat an external write.
- @openai, after revision round 1: A retry may repeat an external write.
- @gemini, after revision round 1: A retry may repeat an external write.
- @claude, after revision round 1: A retry may repeat an external write.
- @claude, after revision round 2: A retry may repeat an external write.
- @gemini, after revision round 2: A retry may repeat an external write.
- @openai, after revision round 2: A retry may repeat an external write.

REVISED PLAN

Crash-safe job queue
Save jobs. Fence writes. Bound retries.
Test failover before release.

What the revision fixed
- R1 · addressed: Fencing and retry caps are explicit.
- R2 · addressed: Fencing and retry caps are explicit.

2 failure reasons remain. Review the findings before using the revised plan.
Saved report: /data/cache/targets/recordings/tmp.60H7T2atzY/mcp/sessions/01a23662-f7d1-77c5-b71e-26bd719cf703/results/01a23662-f848-735c-a269-1400db1ce111-nancy.md
Next: > /save keep result · /export negative_nancy full evidence · /quit leave
Status: complete · 2 failure reasons remain. Review the findings before using the revised plan.

## Target snapshot

Review material:
Design a job queue that survives a crash

Scope: 

## Review setup


## negative_nancy.attack · openai

```json
{
  "offTask": null,
  "reasons": [
    {
      "duplicateOf": null,
      "evidence": "No drill proves that failover is safe.",
      "severity": "high",
      "title": "Failover may replay accepted work"
    },
    {
      "duplicateOf": null,
      "evidence": "A retry may repeat an external write.",
      "severity": "high",
      "title": "Side effects need idempotency"
    }
  ]
}
```


## negative_nancy.attack · claude

```json
{
  "offTask": null,
  "reasons": [
    {
      "duplicateOf": null,
      "evidence": "No drill proves that failover is safe.",
      "severity": "high",
      "title": "Failover may replay accepted work"
    },
    {
      "duplicateOf": null,
      "evidence": "A retry may repeat an external write.",
      "severity": "high",
      "title": "Side effects need idempotency"
    }
  ]
}
```


## negative_nancy.attack · gemini

```json
{
  "offTask": null,
  "reasons": [
    {
      "duplicateOf": null,
      "evidence": "No drill proves that failover is safe.",
      "severity": "high",
      "title": "Failover may replay accepted work"
    },
    {
      "duplicateOf": null,
      "evidence": "A retry may repeat an external write.",
      "severity": "high",
      "title": "Side effects need idempotency"
    }
  ]
}
```


## negative_nancy.attack · openai

```json
{
  "offTask": null,
  "reasons": [
    {
      "duplicateOf": null,
      "evidence": "No drill proves that failover is safe.",
      "severity": "high",
      "title": "Failover may replay accepted work"
    },
    {
      "duplicateOf": null,
      "evidence": "A retry may repeat an external write.",
      "severity": "high",
      "title": "Side effects need idempotency"
    }
  ]
}
```


## negative_nancy.attack · claude

```json
{
  "offTask": null,
  "reasons": [
    {
      "duplicateOf": null,
      "evidence": "No drill proves that failover is safe.",
      "severity": "high",
      "title": "Failover may replay accepted work"
    },
    {
      "duplicateOf": null,
      "evidence": "A retry may repeat an external write.",
      "severity": "high",
      "title": "Side effects need idempotency"
    }
  ]
}
```


## negative_nancy.attack · gemini

```json
{
  "offTask": null,
  "reasons": [
    {
      "duplicateOf": null,
      "evidence": "No drill proves that failover is safe.",
      "severity": "high",
      "title": "Failover may replay accepted work"
    },
    {
      "duplicateOf": null,
      "evidence": "A retry may repeat an external write.",
      "severity": "high",
      "title": "Side effects need idempotency"
    }
  ]
}
```


## negative_nancy.revision · claude

```json
{
  "dispositions": [
    {
      "addressed": true,
      "reasonId": "R1",
      "why": "Fencing and retry caps are explicit."
    },
    {
      "addressed": true,
      "reasonId": "R2",
      "why": "Fencing and retry caps are explicit."
    }
  ],
  "plan": "Crash-safe job queue\nSave jobs. Fence writes. Bound retries.\nTest failover before release."
}
```


## negative_nancy.attack · openai

```json
{
  "offTask": null,
  "reasons": [
    {
      "duplicateOf": null,
      "evidence": "No drill proves that failover is safe.",
      "severity": "high",
      "title": "Failover may replay accepted work"
    },
    {
      "duplicateOf": null,
      "evidence": "A retry may repeat an external write.",
      "severity": "high",
      "title": "Side effects need idempotency"
    }
  ]
}
```


## negative_nancy.attack · gemini

```json
{
  "offTask": null,
  "reasons": [
    {
      "duplicateOf": null,
      "evidence": "No drill proves that failover is safe.",
      "severity": "high",
      "title": "Failover may replay accepted work"
    },
    {
      "duplicateOf": null,
      "evidence": "A retry may repeat an external write.",
      "severity": "high",
      "title": "Side effects need idempotency"
    }
  ]
}
```


## negative_nancy.attack · claude

```json
{
  "offTask": null,
  "reasons": [
    {
      "duplicateOf": null,
      "evidence": "No drill proves that failover is safe.",
      "severity": "high",
      "title": "Failover may replay accepted work"
    },
    {
      "duplicateOf": null,
      "evidence": "A retry may repeat an external write.",
      "severity": "high",
      "title": "Side effects need idempotency"
    }
  ]
}
```


## negative_nancy.attack · claude

```json
{
  "offTask": null,
  "reasons": [
    {
      "duplicateOf": null,
      "evidence": "No drill proves that failover is safe.",
      "severity": "high",
      "title": "Failover may replay accepted work"
    },
    {
      "duplicateOf": null,
      "evidence": "A retry may repeat an external write.",
      "severity": "high",
      "title": "Side effects need idempotency"
    }
  ]
}
```


## negative_nancy.attack · gemini

```json
{
  "offTask": null,
  "reasons": [
    {
      "duplicateOf": null,
      "evidence": "No drill proves that failover is safe.",
      "severity": "high",
      "title": "Failover may replay accepted work"
    },
    {
      "duplicateOf": null,
      "evidence": "A retry may repeat an external write.",
      "severity": "high",
      "title": "Side effects need idempotency"
    }
  ]
}
```


## negative_nancy.attack · openai

```json
{
  "offTask": null,
  "reasons": [
    {
      "duplicateOf": null,
      "evidence": "No drill proves that failover is safe.",
      "severity": "high",
      "title": "Failover may replay accepted work"
    },
    {
      "duplicateOf": null,
      "evidence": "A retry may repeat an external write.",
      "severity": "high",
      "title": "Side effects need idempotency"
    }
  ]
}
```

