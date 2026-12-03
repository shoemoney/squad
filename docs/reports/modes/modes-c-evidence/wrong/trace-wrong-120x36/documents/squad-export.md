<!-- Squad /export · complete transcript and evidence. For the shareable result, run /save. -->
# TRACE

How long are records retained?

Result: complete

## BRIEF

### Source findings

Records are retained for thirty days. [C1]


## Disputed claims

## Evidence gaps

## Claim-to-source ledger

### [C1] Records are retained for thirty days.

Status: supported; independent sources: 1; contributing members: 2

- Quote S1 bytes 0..37: > Records are retained for thirty days.
- @member2: supported, ok: Exact scope retained
- @perplexity: supported, ok: Exact scope retained

## Flagged claims (separate from the brief)

## Quotes not found

## Skipped members

## Numbered source packet

### S1

Records are retained for thirty days.


## Extraction and verification evidence

### Extractions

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
  }
}
```

### Reader provenance

```json
{
  "Reader 1": "member1",
  "Reader 2": "member0",
  "Reader 3": "member2",
  "Reader 4": "perplexity"
}
```

### Quote checks and UTF-8 byte spans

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
  }
]
```

### Canonical claims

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

### Verifier assignments

```json
{
  "member0": [],
  "member1": [],
  "member2": [
    "C1"
  ],
  "perplexity": [
    "C1"
  ]
}
```

### Every verdict

```json
{
  "member0": {
    "verdicts": []
  },
  "member1": {
    "verdicts": []
  },
  "member2": {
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
  "perplexity": {
    "verdicts": [
      {
        "claimId": "C1",
        "entailment": "supported",
        "note": "Exact scope retained",
        "qualifierQuote": null,
        "scope": "ok"
      }
    ]
  }
}
```
