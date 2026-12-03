<!-- Squad /export · complete transcript and evidence. For the shareable result, run /save. -->
# FORGE

Fusion by @member2 beat the best draft.

Fused deliverable with the best opening.

## Borda

| Author | Mean score | First places | Flaw voters |
|---|---:|---:|---:|
| @member1 | 1.000000 | 2 | 0 |
| @member2 | 0.500000 | 1 | 0 |
| @perplexity | 0.000000 | 0 | 0 |

## Provenance

| Element | Source draft | Author |
|---|---|---|
| Opening | D1 | @perplexity |

## Steals and fatal flaws

- D3: Clear opening
- D1: Clear opening
- D2: Clear opening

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
    "D1": "member2",
    "D2": "perplexity"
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

## forge.draft · member1

```json
{
  "body": "Deliverable 1 with a careful useful sentence and a final recommendation."
}
```

## forge.labels · system

```json
{
  "labels": {
    "D1": "member2",
    "D2": "perplexity"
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
    "member2"
  ],
  "maxWords": 11,
  "scores": [
    {
      "author": "member1",
      "firstPlaces": 2,
      "flawVoters": 0,
      "score": 1.0,
      "tieKey": "21a68218-03d9-4265-92a1-d19e90c5a5b2"
    },
    {
      "author": "member2",
      "firstPlaces": 1,
      "flawVoters": 0,
      "score": 0.5,
      "tieKey": "a7f8b99b-f444-4bca-b97c-1c7956b82cb2"
    },
    {
      "author": "perplexity",
      "firstPlaces": 0,
      "flawVoters": 0,
      "score": 0.0,
      "tieKey": "18fbb315-7226-45ae-ab74-962f45d26f3c"
    }
  ]
}
```

## forge.labels · system

```json
{
  "labels": {
    "D1": "perplexity",
    "D2": "member2",
    "D3": "member1"
  },
  "scope": "fusionLabels"
}
```

## forge.fuse · member2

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

## forge.labels · system

```json
{
  "labels": {
    "C1": "member2",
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
