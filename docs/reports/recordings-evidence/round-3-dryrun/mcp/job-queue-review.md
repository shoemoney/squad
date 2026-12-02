<!-- Squad /export · complete transcript and evidence. For the shareable result, run /save. -->
Reasons this will fail

2 failure reasons remain. Review the findings before using the revised plan.

### high · R1 · Failover can replay acknowledged work · 3 members · survived
Already raised: 11

- @openai, before revision round 1: No failover drill proves the recovery-point objective.
- @gemini, before revision round 1: No failover drill proves the recovery-point objective.
- @claude, before revision round 1: No failover drill proves the recovery-point objective.
- @gemini, before revision round 2: No failover drill proves the recovery-point objective.
- @openai, before revision round 2: No failover drill proves the recovery-point objective.
- @claude, before revision round 2: No failover drill proves the recovery-point objective.
- @gemini, after revision round 1: No failover drill proves the recovery-point objective.
- @openai, after revision round 1: No failover drill proves the recovery-point objective.
- @claude, after revision round 1: No failover drill proves the recovery-point objective.
- @openai, after revision round 2: No failover drill proves the recovery-point objective.
- @gemini, after revision round 2: No failover drill proves the recovery-point objective.
- @claude, after revision round 2: No failover drill proves the recovery-point objective.
### high · R2 · Side effects need idempotency · 3 members · survived
Already raised: 11

- @openai, before revision round 1: A crashed handler can be retried after its external write.
- @gemini, before revision round 1: A crashed handler can be retried after its external write.
- @claude, before revision round 1: A crashed handler can be retried after its external write.
- @gemini, before revision round 2: A crashed handler can be retried after its external write.
- @openai, before revision round 2: A crashed handler can be retried after its external write.
- @claude, before revision round 2: A crashed handler can be retried after its external write.
- @gemini, after revision round 1: A crashed handler can be retried after its external write.
- @openai, after revision round 1: A crashed handler can be retried after its external write.
- @claude, after revision round 1: A crashed handler can be retried after its external write.
- @openai, after revision round 2: A crashed handler can be retried after its external write.
- @gemini, after revision round 2: A crashed handler can be retried after its external write.
- @claude, after revision round 2: A crashed handler can be retried after its external write.

REVISED PLAN

## Crash-safe job queue
Use durable Postgres jobs, fenced leases, idempotency keys and bounded retries.
Test failover before production; one database remains a shared risk.

What the revision fixed
- R1 · addressed: Fencing, retry caps and a release failover test are explicit.
- R2 · addressed: Fencing, retry caps and a release failover test are explicit.

2 failure reasons remain. Review the findings before using the revised plan.
Saved report: /data/cache/targets/recordings/tmp.LymnMadCYp/mcp/sessions/01a235d5-303b-740f-8c67-e53b2c827eb7/results/01a235d5-30ac-7770-bc55-137b60d0e2ef-nancy.md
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
      "evidence": "No failover drill proves the recovery-point objective.",
      "severity": "high",
      "title": "Failover can replay acknowledged work"
    },
    {
      "duplicateOf": null,
      "evidence": "A crashed handler can be retried after its external write.",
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
      "evidence": "No failover drill proves the recovery-point objective.",
      "severity": "high",
      "title": "Failover can replay acknowledged work"
    },
    {
      "duplicateOf": null,
      "evidence": "A crashed handler can be retried after its external write.",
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
      "evidence": "No failover drill proves the recovery-point objective.",
      "severity": "high",
      "title": "Failover can replay acknowledged work"
    },
    {
      "duplicateOf": null,
      "evidence": "A crashed handler can be retried after its external write.",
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
      "evidence": "No failover drill proves the recovery-point objective.",
      "severity": "high",
      "title": "Failover can replay acknowledged work"
    },
    {
      "duplicateOf": null,
      "evidence": "A crashed handler can be retried after its external write.",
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
      "evidence": "No failover drill proves the recovery-point objective.",
      "severity": "high",
      "title": "Failover can replay acknowledged work"
    },
    {
      "duplicateOf": null,
      "evidence": "A crashed handler can be retried after its external write.",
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
      "evidence": "No failover drill proves the recovery-point objective.",
      "severity": "high",
      "title": "Failover can replay acknowledged work"
    },
    {
      "duplicateOf": null,
      "evidence": "A crashed handler can be retried after its external write.",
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
      "why": "Fencing, retry caps and a release failover test are explicit."
    },
    {
      "addressed": true,
      "reasonId": "R2",
      "why": "Fencing, retry caps and a release failover test are explicit."
    }
  ],
  "plan": "## Crash-safe job queue\nUse durable Postgres jobs, fenced leases, idempotency keys and bounded retries.\nTest failover before production; one database remains a shared risk."
}
```


## negative_nancy.attack · gemini

```json
{
  "offTask": null,
  "reasons": [
    {
      "duplicateOf": null,
      "evidence": "No failover drill proves the recovery-point objective.",
      "severity": "high",
      "title": "Failover can replay acknowledged work"
    },
    {
      "duplicateOf": null,
      "evidence": "A crashed handler can be retried after its external write.",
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
      "evidence": "No failover drill proves the recovery-point objective.",
      "severity": "high",
      "title": "Failover can replay acknowledged work"
    },
    {
      "duplicateOf": null,
      "evidence": "A crashed handler can be retried after its external write.",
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
      "evidence": "No failover drill proves the recovery-point objective.",
      "severity": "high",
      "title": "Failover can replay acknowledged work"
    },
    {
      "duplicateOf": null,
      "evidence": "A crashed handler can be retried after its external write.",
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
      "evidence": "No failover drill proves the recovery-point objective.",
      "severity": "high",
      "title": "Failover can replay acknowledged work"
    },
    {
      "duplicateOf": null,
      "evidence": "A crashed handler can be retried after its external write.",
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
      "evidence": "No failover drill proves the recovery-point objective.",
      "severity": "high",
      "title": "Failover can replay acknowledged work"
    },
    {
      "duplicateOf": null,
      "evidence": "A crashed handler can be retried after its external write.",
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
      "evidence": "No failover drill proves the recovery-point objective.",
      "severity": "high",
      "title": "Failover can replay acknowledged work"
    },
    {
      "duplicateOf": null,
      "evidence": "A crashed handler can be retried after its external write.",
      "severity": "high",
      "title": "Side effects need idempotency"
    }
  ]
}
```

