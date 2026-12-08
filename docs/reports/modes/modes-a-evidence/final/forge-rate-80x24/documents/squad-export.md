<!-- Squad /export · complete transcript and evidence. For the shareable result, run /save. -->
# FORGE

Fusion by @perplexity beat the best draft.

Fused deliverable with the best opening.

## Borda

| Author | Mean score | First places | Flaw voters |
|---|---:|---:|---:|
| @perplexity | 1.000000 | 2 | 0 |
| @member1 | 0.500000 | 1 | 0 |
| @member2 | 0.000000 | 0 | 0 |

## Provenance

| Element | Source draft | Author |
|---|---|---|
| Opening | D1 | @perplexity |

## Steals and fatal flaws

- D1: Clear opening
- D3: Clear opening
- D2: Clear opening

## Handled flaws


## Judge reasons and seams

- C2: Coherent and direct
- C1: Coherent and direct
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
    "D1": "perplexity",
    "D2": "member1"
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


## forge.draft · member2

```json
{
  "body": "Deliverable 2 with a careful useful sentence and a final recommendation."
}
```

## forge.draft · perplexity

```json
{
  "body": "Deliverable 3 with a careful useful sentence and a final recommendation."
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
    "D1": "perplexity",
    "D2": "member1"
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
  "bestOriginal": "perplexity",
  "fusers": [
    "perplexity",
    "member1"
  ],
  "maxWords": 11,
  "scores": [
    {
      "author": "perplexity",
      "firstPlaces": 2,
      "flawVoters": 0,
      "score": 1.0,
      "tieKey": "312d2cc3-d4cb-47cb-832d-8e1e8c12ac7b"
    },
    {
      "author": "member1",
      "firstPlaces": 1,
      "flawVoters": 0,
      "score": 0.5,
      "tieKey": "6e9e94ba-73ba-4bd0-afbd-7843dd0bbe36"
    },
    {
      "author": "member2",
      "firstPlaces": 0,
      "flawVoters": 0,
      "score": 0.0,
      "tieKey": "545aba79-0085-4368-abf8-b0b464755f01"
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
    "C2": "perplexity",
    "C3": "member1"
  },
  "scope": "candidates"
}
```

## forge.judge · judge

```json
{
  "ranking": [
    "C2",
    "C1",
    "C3"
  ],
  "reasons": [
    {
      "label": "C2",
      "reason": "Coherent and direct"
    },
    {
      "label": "C1",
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
