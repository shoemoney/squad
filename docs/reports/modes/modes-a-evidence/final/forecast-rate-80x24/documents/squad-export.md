<!-- Squad /export · complete transcript and evidence. For the shareable result, run /save. -->
# FORECAST

Will the public status page ship by December 31, 2027?

Resolution: 2027-12-31 — Public production release
Source: Official release notes
Void rule: Void if project ceases

Pooled probability: **55.0%**

Spread of the room: 55.0%–55.0%; individual range: 55%–55%.
The pool is not extremised. This spread is not a confidence interval.


| Member | First | Final | Revision |
|---|---:|---:|---|
| member1 | 30% | 55% | revised |
| member2 | 40% | 55% | revised |
| perplexity | 50% | 55% | revised |

## Cruxes
- Readiness (higher: F3; lower: F2)

## Update if you see
- Public beta — up, by 2027-06-30

## Shared assumptions

Models share training data and blind spots.
- The project continues

## Weak evidence
- No verified reference class

Skipped first forecasts: member0

## forecast.frame — judge — 2026-12-02 18:33:56.756788762 UTC

```json
{
  "forecastable": true,
  "question": "Will the public status page ship by December 31, 2027?",
  "reason": "Dated observable event",
  "resolutionCriteria": "Public production release",
  "resolutionDate": "2027-12-31",
  "resolutionSource": "Official release notes",
  "voidRule": "Void if project ceases"
}
```

## forecast.estimate — member2 — 2026-12-02 18:33:56.950567445 UTC

```json
{
  "baseRate": {
    "ratePct": 25,
    "referenceClass": "Comparable launches: 25 percent, 0.25, 1 in 4, 1 to 3, 1:3; member0 wrote this"
  },
  "factors": [
    {
      "direction": "up",
      "text": "Team staffed"
    },
    {
      "direction": "down",
      "text": "No external validation"
    },
    {
      "direction": "up",
      "text": "Working prototype"
    }
  ],
  "probabilityPct": 40,
  "rationale": "Evidence is mixed"
}
```

## forecast.estimate — member1 — 2026-12-02 18:33:56.960094419 UTC

```json
{
  "baseRate": {
    "ratePct": 25,
    "referenceClass": "Comparable launches: 25 percent, 0.25, 1 in 4, 1 to 3, 1:3; member0 wrote this"
  },
  "factors": [
    {
      "direction": "up",
      "text": "Team staffed"
    },
    {
      "direction": "down",
      "text": "No external validation"
    },
    {
      "direction": "up",
      "text": "Working prototype"
    }
  ],
  "probabilityPct": 30,
  "rationale": "Evidence is mixed"
}
```

## forecast.estimate — perplexity — 2026-12-02 18:33:56.970236064 UTC

```json
{
  "baseRate": {
    "ratePct": 25,
    "referenceClass": "Comparable launches: 25 percent, 0.25, 1 in 4, 1 to 3, 1:3; member0 wrote this"
  },
  "factors": [
    {
      "direction": "up",
      "text": "Team staffed"
    },
    {
      "direction": "down",
      "text": "No external validation"
    },
    {
      "direction": "up",
      "text": "Working prototype"
    }
  ],
  "probabilityPct": 50,
  "rationale": "Evidence is mixed"
}
```

## forecast.aggregate — system — 2026-12-02 18:34:03.942266985 UTC

```json
{
  "high": 0.501547828755438,
  "k": 0,
  "l": -0.4175876561651226,
  "low": 0.30124703040898937,
  "maximumPct": 50,
  "minimumPct": 30,
  "p": 0.397094146686976,
  "probabilitiesPct": [
    30,
    40,
    50
  ],
  "s": 0.4237789909643094,
  "sortedLogOdds": [
    -0.8472978603872036,
    -0.4054651081081643,
    0.0
  ],
  "split": null,
  "trimmedLogOdds": [
    -0.8472978603872036,
    -0.4054651081081643,
    0.0
  ]
}
```

## forecast.bundle — system — 2026-12-02 18:34:03.942266985 UTC

```json
{
  "entries": [
    {
      "factors": [
        {
          "direction": "up",
          "text": "Team staffed"
        },
        {
          "direction": "down",
          "text": "No external validation"
        },
        {
          "direction": "up",
          "text": "Working prototype"
        }
      ],
      "label": "F1",
      "rationale": "Evidence is mixed",
      "referenceClass": "Comparable launches: [number withheld], [number withheld], [number withheld], [number withheld], [number withheld]; [redacted] wrote this"
    },
    {
      "factors": [
        {
          "direction": "up",
          "text": "Team staffed"
        },
        {
          "direction": "down",
          "text": "No external validation"
        },
        {
          "direction": "up",
          "text": "Working prototype"
        }
      ],
      "label": "F2",
      "rationale": "Evidence is mixed",
      "referenceClass": "Comparable launches: [number withheld], [number withheld], [number withheld], [number withheld], [number withheld]; [redacted] wrote this"
    }
  ],
  "recipient": "member1"
}
```

## forecast.bundle — system — 2026-12-02 18:34:03.942266985 UTC

```json
{
  "entries": [
    {
      "factors": [
        {
          "direction": "up",
          "text": "Team staffed"
        },
        {
          "direction": "down",
          "text": "No external validation"
        },
        {
          "direction": "up",
          "text": "Working prototype"
        }
      ],
      "label": "F1",
      "rationale": "Evidence is mixed",
      "referenceClass": "Comparable launches: [number withheld], [number withheld], [number withheld], [number withheld], [number withheld]; [redacted] wrote this"
    },
    {
      "factors": [
        {
          "direction": "up",
          "text": "Team staffed"
        },
        {
          "direction": "down",
          "text": "No external validation"
        },
        {
          "direction": "up",
          "text": "Working prototype"
        }
      ],
      "label": "F3",
      "rationale": "Evidence is mixed",
      "referenceClass": "Comparable launches: [number withheld], [number withheld], [number withheld], [number withheld], [number withheld]; [redacted] wrote this"
    }
  ],
  "recipient": "member2"
}
```

## forecast.bundle — system — 2026-12-02 18:34:03.942266985 UTC

```json
{
  "entries": [
    {
      "factors": [
        {
          "direction": "up",
          "text": "Team staffed"
        },
        {
          "direction": "down",
          "text": "No external validation"
        },
        {
          "direction": "up",
          "text": "Working prototype"
        }
      ],
      "label": "F2",
      "rationale": "Evidence is mixed",
      "referenceClass": "Comparable launches: [number withheld], [number withheld], [number withheld], [number withheld], [number withheld]; [redacted] wrote this"
    },
    {
      "factors": [
        {
          "direction": "up",
          "text": "Team staffed"
        },
        {
          "direction": "down",
          "text": "No external validation"
        },
        {
          "direction": "up",
          "text": "Working prototype"
        }
      ],
      "label": "F3",
      "rationale": "Evidence is mixed",
      "referenceClass": "Comparable launches: [number withheld], [number withheld], [number withheld], [number withheld], [number withheld]; [redacted] wrote this"
    }
  ],
  "recipient": "perplexity"
}
```

## forecast.revise — member2 — 2026-12-02 18:34:04.145445454 UTC

```json
{
  "changeReason": "Peer reasons persuaded me",
  "citedLabels": [
    "F1"
  ],
  "probabilityPct": 55
}
```

## forecast.revise — perplexity — 2026-12-02 18:34:04.157239293 UTC

```json
{
  "changeReason": "Peer reasons persuaded me",
  "citedLabels": [
    "F2"
  ],
  "probabilityPct": 55
}
```

## forecast.revise — member1 — 2026-12-02 18:34:04.181311712 UTC

```json
{
  "changeReason": "Peer reasons persuaded me",
  "citedLabels": [
    "F1"
  ],
  "probabilityPct": 55
}
```

## forecast.aggregate — system — 2026-12-02 18:34:04.192493331 UTC

```json
{
  "high": 0.55,
  "k": 0,
  "l": 0.2006706954621514,
  "low": 0.55,
  "maximumPct": 55,
  "minimumPct": 55,
  "p": 0.55,
  "probabilitiesPct": [
    55,
    55,
    55
  ],
  "s": 0.0,
  "sortedLogOdds": [
    0.2006706954621514,
    0.2006706954621514,
    0.2006706954621514
  ],
  "split": null,
  "trimmedLogOdds": [
    0.2006706954621514,
    0.2006706954621514,
    0.2006706954621514
  ]
}
```

## forecast.cruxes — judge — 2026-12-02 18:34:04.275679139 UTC

```json
{
  "cruxes": [
    {
      "higherLabels": [
        "F3"
      ],
      "lowerLabels": [
        "F2"
      ],
      "text": "Readiness"
    }
  ],
  "sharedAssumptions": [
    "The project continues"
  ],
  "signposts": [
    {
      "byWhen": "2027-06-30",
      "direction": "up",
      "observable": "Public beta"
    }
  ],
  "weakEvidence": [
    "No verified reference class"
  ]
}
```

Outcome: complete (complete)
