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
| member0 | 20% | 55% | revised |
| member1 | 30% | 55% | revised |
| member2 | 40% | 55% | revised |
| perplexity | 50% | 55% | revised |

## Cruxes
- Readiness (higher: F1; lower: F3)

## Update if you see
- Public beta — up, by 2027-06-30

## Shared assumptions

Models share training data and blind spots.
- The project continues

## Weak evidence
- No verified reference class

## forecast.frame — judge — 2026-12-02 18:33:51.257448750 UTC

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

## forecast.estimate — member0 — 2026-12-02 18:33:51.483550012 UTC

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
  "probabilityPct": 20,
  "rationale": "Evidence is mixed"
}
```

## forecast.estimate — member2 — 2026-12-02 18:33:51.496424896 UTC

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

## forecast.estimate — perplexity — 2026-12-02 18:33:51.513123605 UTC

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

## forecast.estimate — member1 — 2026-12-02 18:33:51.532740826 UTC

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

## forecast.aggregate — system — 2026-12-02 18:33:51.540949695 UTC

```json
{
  "high": 0.4838772945638818,
  "k": 0,
  "l": -0.6597643324038146,
  "low": 0.22183314332114903,
  "maximumPct": 50,
  "minimumPct": 20,
  "p": 0.34079255299185507,
  "probabilitiesPct": [
    20,
    30,
    40,
    50
  ],
  "s": 0.5952511449054366,
  "sortedLogOdds": [
    -1.3862943611198906,
    -0.8472978603872036,
    -0.4054651081081643,
    0.0
  ],
  "split": null,
  "trimmedLogOdds": [
    -1.3862943611198906,
    -0.8472978603872036,
    -0.4054651081081643,
    0.0
  ]
}
```

## forecast.bundle — system — 2026-12-02 18:33:51.540949695 UTC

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
      "label": "F4",
      "rationale": "Evidence is mixed",
      "referenceClass": "Comparable launches: [number withheld], [number withheld], [number withheld], [number withheld], [number withheld]; [redacted] wrote this"
    }
  ],
  "recipient": "member0"
}
```

## forecast.bundle — system — 2026-12-02 18:33:51.540949695 UTC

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
      "label": "F4",
      "rationale": "Evidence is mixed",
      "referenceClass": "Comparable launches: [number withheld], [number withheld], [number withheld], [number withheld], [number withheld]; [redacted] wrote this"
    }
  ],
  "recipient": "member1"
}
```

## forecast.bundle — system — 2026-12-02 18:33:51.540949695 UTC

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

## forecast.bundle — system — 2026-12-02 18:33:51.540949695 UTC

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
      "label": "F4",
      "rationale": "Evidence is mixed",
      "referenceClass": "Comparable launches: [number withheld], [number withheld], [number withheld], [number withheld], [number withheld]; [redacted] wrote this"
    }
  ],
  "recipient": "perplexity"
}
```

## forecast.revise — member1 — 2026-12-02 18:33:51.845328461 UTC

```json
{
  "changeReason": "Peer reasons persuaded me",
  "citedLabels": [
    "F1"
  ],
  "probabilityPct": 55
}
```

## forecast.revise — member2 — 2026-12-02 18:33:51.855761191 UTC

```json
{
  "changeReason": "Peer reasons persuaded me",
  "citedLabels": [
    "F1"
  ],
  "probabilityPct": 55
}
```

## forecast.revise — member0 — 2026-12-02 18:33:51.869302247 UTC

```json
{
  "changeReason": "Peer reasons persuaded me",
  "citedLabels": [
    "F2"
  ],
  "probabilityPct": 55
}
```

## forecast.revise — perplexity — 2026-12-02 18:33:51.880276206 UTC

```json
{
  "changeReason": "Peer reasons persuaded me",
  "citedLabels": [
    "F1"
  ],
  "probabilityPct": 55
}
```

## forecast.aggregate — system — 2026-12-02 18:33:51.887480795 UTC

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
    55,
    55
  ],
  "s": 0.0,
  "sortedLogOdds": [
    0.2006706954621514,
    0.2006706954621514,
    0.2006706954621514,
    0.2006706954621514
  ],
  "split": null,
  "trimmedLogOdds": [
    0.2006706954621514,
    0.2006706954621514,
    0.2006706954621514,
    0.2006706954621514
  ]
}
```

## forecast.cruxes — judge — 2026-12-02 18:33:52.000851520 UTC

```json
{
  "cruxes": [
    {
      "higherLabels": [
        "F1"
      ],
      "lowerLabels": [
        "F3"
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
