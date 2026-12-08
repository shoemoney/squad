# trace

Trace complete: 1 claim checked against the source packet. Records are
retained for thirty days. [Claim 1]

## Complete record

# TRACE

Retention

Result: complete

## BRIEF

### Source findings

Records are retained for thirty days. [Claim 1]


## Disputed claims

## Evidence gaps

## Claim-to-source ledger

### [Claim 1] Records are retained for thirty days.

Status: supported; independent sources: 1; contributing members: 2

- Quote Source 1 bytes 0..37: > Records are retained for thirty days.
- @member3: supported, ok: Exact scope retained
- @member4: supported, ok: Exact scope retained

## Flagged claims (separate from the brief)

## Quotes not found

## Numbered source packet

### Source 1

Records are retained for thirty days.



## Run details

> Squad /export · complete transcript and evidence. For the shareable result, run /save.
### Skipped members

### Extraction and verification evidence

#### Extractions

```json
{
  "Reader 1": {
    "claims": [
      {
        "claim": "Records are retained for thirty days.",
        "counterQuotes": [],
        "localId": "L1",
        "quotes": [
          {
            "quote": "Records are retained for thirty days.",
            "sourceId": "S1"
          }
        ],
        "scopeNote": "Retention only"
      }
    ]
  },
  "Reader 2": {
    "claims": [
      {
        "claim": "Records are retained for thirty days.",
        "counterQuotes": [],
        "localId": "L1",
        "quotes": [
          {
            "quote": "Records are retained for thirty days.",
            "sourceId": "S1"
          }
        ],
        "scopeNote": "Retention only"
      }
    ]
  },
  "Reader 3": {
    "claims": [
      {
        "claim": "Records are retained for thirty days.",
        "counterQuotes": [],
        "localId": "L1",
        "quotes": [
          {
            "quote": "Records are retained for thirty days.",
            "sourceId": "S1"
          }
        ],
        "scopeNote": "Retention only"
      }
    ]
  },
  "Reader 4": {
    "claims": [
      {
        "claim": "Records are retained for thirty days.",
        "counterQuotes": [],
        "localId": "L1",
        "quotes": [
          {
            "quote": "Records are retained for thirty days.",
            "sourceId": "S1"
          }
        ],
        "scopeNote": "Retention only"
      }
    ]
  },
  "Reader 5": {
    "claims": [
      {
        "claim": "Records are retained for thirty days.",
        "counterQuotes": [],
        "localId": "L1",
        "quotes": [
          {
            "quote": "Records are retained for thirty days.",
            "sourceId": "S1"
          }
        ],
        "scopeNote": "Retention only"
      }
    ]
  },
  "Reader 6": {
    "claims": [
      {
        "claim": "Records are retained for thirty days.",
        "counterQuotes": [],
        "localId": "L1",
        "quotes": [
          {
            "quote": "Records are retained for thirty days.",
            "sourceId": "S1"
          }
        ],
        "scopeNote": "Retention only"
      }
    ]
  }
}
```

#### Reader provenance

```json
{
  "Reader 1": "member2",
  "Reader 2": "member5",
  "Reader 3": "member0",
  "Reader 4": "member3",
  "Reader 5": "member1",
  "Reader 6": "member4"
}
```

#### Quote checks and UTF-8 byte spans

```json
[
  {
    "counter": false,
    "localId": "L1",
    "memberLabel": "Reader 1",
    "quote": {
      "quote": "Records are retained for thirty days.",
      "sourceId": "S1"
    },
    "span": {
      "end": 37,
      "start": 0
    },
    "status": "verified"
  },
  {
    "counter": false,
    "localId": "L1",
    "memberLabel": "Reader 2",
    "quote": {
      "quote": "Records are retained for thirty days.",
      "sourceId": "S1"
    },
    "span": {
      "end": 37,
      "start": 0
    },
    "status": "verified"
  },
  {
    "counter": false,
    "localId": "L1",
    "memberLabel": "Reader 3",
    "quote": {
      "quote": "Records are retained for thirty days.",
      "sourceId": "S1"
    },
    "span": {
      "end": 37,
      "start": 0
    },
    "status": "verified"
  },
  {
    "counter": false,
    "localId": "L1",
    "memberLabel": "Reader 4",
    "quote": {
      "quote": "Records are retained for thirty days.",
      "sourceId": "S1"
    },
    "span": {
      "end": 37,
      "start": 0
    },
    "status": "verified"
  },
  {
    "counter": false,
    "localId": "L1",
    "memberLabel": "Reader 5",
    "quote": {
      "quote": "Records are retained for thirty days.",
      "sourceId": "S1"
    },
    "span": {
      "end": 37,
      "start": 0
    },
    "status": "verified"
  },
  {
    "counter": false,
    "localId": "L1",
    "memberLabel": "Reader 6",
    "quote": {
      "quote": "Records are retained for thirty days.",
      "sourceId": "S1"
    },
    "span": {
      "end": 37,
      "start": 0
    },
    "status": "verified"
  }
]
```

#### Canonical claims

```json
{
  "claims": [
    {
      "claimId": "C1",
      "sharedOrigin": [],
      "sources": [
        {
          "localId": "L1",
          "memberLabel": "Reader 1"
        },
        {
          "localId": "L1",
          "memberLabel": "Reader 2"
        }
      ],
      "text": "Records are retained for thirty days."
    }
  ]
}
```

#### Verifier assignments

```json
{
  "member0": [],
  "member1": [],
  "member2": [],
  "member3": [
    "C1"
  ],
  "member4": [
    "C1"
  ],
  "member5": []
}
```

#### Every verdict

```json
{
  "member0": {
    "verdicts": []
  },
  "member1": {
    "verdicts": []
  },
  "member2": {
    "verdicts": []
  },
  "member3": {
    "verdicts": [
      {
        "claimId": "C1",
        "entailment": "supported",
        "note": "Exact scope retained",
        "qualifierQuote": null,
        "scope": "ok"
      }
    ]
  },
  "member4": {
    "verdicts": [
      {
        "claimId": "C1",
        "entailment": "supported",
        "note": "Exact scope retained",
        "qualifierQuote": null,
        "scope": "ok"
      }
    ]
  },
  "member5": {
    "verdicts": []
  }
}
```

### Audit reason

Result: complete
