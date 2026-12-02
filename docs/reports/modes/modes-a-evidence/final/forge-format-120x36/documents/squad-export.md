<!-- Squad /export · complete transcript and evidence. For the shareable result, run /save. -->
# FORGE

Fusion by @perplexity beat the best draft.

Fused deliverable with the best opening.

## Borda

| Author | Mean score | First places | Flaw voters |
|---|---:|---:|---:|
| @member1 | 1.000000 | 2 | 0 |
| @perplexity | 0.500000 | 1 | 0 |
| @member2 | 0.000000 | 0 | 0 |

## Provenance

| Element | Source draft | Author |
|---|---|---|
| Opening | D1 | @perplexity |

## Steals and fatal flaws

- D2: Clear opening
- D1: Clear opening
- D3: Clear opening

## Handled flaws


## Judge reasons and seams

- C1: Coherent and direct
- C2: Coherent and direct
- C3: Coherent and direct

## Skipped

member0: step 1

## Ballot label maps

```json
{
  "member1": {
    "D1": "perplexity",
    "D2": "member2"
  },
  "member2": {
    "D1": "member1",
    "D2": "perplexity"
  },
  "perplexity": {
    "D1": "member1",
    "D2": "member2"
  }
}
```

## Brief

Write a launch plan for a public status page with outage alerts.




State: complete (fusion_won)


## forge.draft · member1

```json
{
  "body": "Deliverable 1 with a careful useful sentence and a final recommendation."
}
```

## forge.draft · perplexity

```json
{
  "body": "Deliverable 3 with a careful useful sentence and a final recommendation."
}
```

## forge.draft · member2

```json
{
  "body": "Deliverable 2 with a careful useful sentence and a final recommendation."
}
```

## forge.labels · system

```json
{
  "labels": {
    "D1": "perplexity",
    "D2": "member2"
  },
  "scope": "ballot:member1"
}
```

## forge.labels · system

```json
{
  "labels": {
    "D1": "member1",
    "D2": "perplexity"
  },
  "scope": "ballot:member2"
}
```

## forge.labels · system

```json
{
  "labels": {
    "D1": "member1",
    "D2": "member2"
  },
  "scope": "ballot:perplexity"
}
```

## forge.rank · member2

```json
{
  "notes": [
    {
      "fatalFlaw": null,
      "label": "D1",
      "steal": "Clear opening"
    },
    {
      "fatalFlaw": null,
      "label": "D2",
      "steal": "Clear opening"
    }
  ],
  "ranking": [
    "D1",
    "D2"
  ]
}
```

## forge.rank · member1

```json
{
  "notes": [
    {
      "fatalFlaw": null,
      "label": "D1",
      "steal": "Clear opening"
    },
    {
      "fatalFlaw": null,
      "label": "D2",
      "steal": "Clear opening"
    }
  ],
  "ranking": [
    "D1",
    "D2"
  ]
}
```

## forge.rank · perplexity

```json
{
  "notes": [
    {
      "fatalFlaw": null,
      "label": "D1",
      "steal": "Clear opening"
    },
    {
      "fatalFlaw": null,
      "label": "D2",
      "steal": "Clear opening"
    }
  ],
  "ranking": [
    "D1",
    "D2"
  ]
}
```

## forge.tally · system

```json
{
  "bestOriginal": "member1",
  "fusers": [
    "member1",
    "perplexity"
  ],
  "maxWords": 11,
  "scores": [
    {
      "author": "member1",
      "firstPlaces": 2,
      "flawVoters": 0,
      "score": 1.0,
      "tieKey": "0acc1b71-5d05-4a7b-9bcd-0ec83ba3d04c"
    },
    {
      "author": "perplexity",
      "firstPlaces": 1,
      "flawVoters": 0,
      "score": 0.5,
      "tieKey": "8b166d61-2de5-462d-9588-e93820ca44b6"
    },
    {
      "author": "member2",
      "firstPlaces": 0,
      "flawVoters": 0,
      "score": 0.0,
      "tieKey": "fe735939-12f6-42ae-8a1e-5dc40e79006d"
    }
  ]
}
```

## forge.labels · system

```json
{
  "labels": {
    "D1": "perplexity",
    "D2": "member1",
    "D3": "member2"
  },
  "scope": "fusionLabels"
}
```

## forge.fuse · member1

```json
{
  "body": "Fused deliverable with the best opening.",
  "handledFlaws": [],
  "provenance": [
    {
      "element": "Opening",
      "sourceLabels": [
        "D1"
      ]
    }
  ]
}
```

## forge.fuse · perplexity

```json
{
  "body": "Fused deliverable with the best opening.",
  "handledFlaws": [],
  "provenance": [
    {
      "element": "Opening",
      "sourceLabels": [
        "D1"
      ]
    }
  ]
}
```

## forge.labels · system

```json
{
  "labels": {
    "C1": "perplexity",
    "C2": "member1",
    "C3": "member1"
  },
  "scope": "candidates"
}
```

## forge.judge · judge

```json
{
  "ranking": [
    "C1",
    "C2",
    "C3"
  ],
  "reasons": [
    {
      "label": "C1",
      "reason": "Coherent and direct"
    },
    {
      "label": "C2",
      "reason": "Coherent and direct"
    },
    {
      "label": "C3",
      "reason": "Coherent and direct"
    }
  ],
  "seamIssues": []
}
```
