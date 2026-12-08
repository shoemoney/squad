# forecast

member5 could not complete a reply; that reply did not contribute to the
result. Will the project launch by 2027-12-31? Pooled probability:
55.0%. Spread of the room: 55.0%–55.0%; individual range: 55%–55%.

## Complete record

# FORECAST

Will the project launch by 2027-12-31?

Resolution: 2027-12-31 — Public production release
Source: Official release notes
Void rule: Void if project ceases

Pooled probability: **55.0%**

Spread of the room: 55.0%–55.0%; individual range: 55%–55%.
The pool is not extremised. This spread is not a confidence interval.


| Member  | First | Final | Revision |
| ------- | ----: | ----: | -------- |
| member0 | 70%   | 55%   | revised  |
| member1 | 30%   | 55%   | revised  |
| member2 | 40%   | 55%   | revised  |
| member3 | 50%   | 55%   | revised  |
| member4 | 60%   | 55%   | revised  |

## Cruxes
- Readiness (higher: F1; lower: F2)

## Update if you see
- Public beta — up, by 2027-06-30

## Shared assumptions

Models share training data and blind spots.
- The project continues

## Weak evidence
- No verified reference class



## Run details

> Squad /export · complete transcript and evidence. For the shareable result, run /save.
Skipped first forecasts: member5
### forecast.frame — judge — 2026-12-03 02:52:14.329987356 UTC

```json
{
  "forecastable": true,
  "question": "Will the project launch by 2027-12-31?",
  "reason": "Dated observable event",
  "resolutionCriteria": "Public production release",
  "resolutionDate": "2027-12-31",
  "resolutionSource": "Official release notes",
  "voidRule": "Void if project ceases"
}
```

### forecast.estimate — member0 — 2026-12-03 02:52:14.472049705 UTC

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
  "probabilityPct": 70,
  "rationale": "Evidence is mixed"
}
```

### forecast.estimate — member1 — 2026-12-03 02:52:14.479586043 UTC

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

### forecast.estimate — member2 — 2026-12-03 02:52:14.486705440 UTC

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

### forecast.estimate — member3 — 2026-12-03 02:52:14.494517496 UTC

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

### forecast.estimate — member4 — 2026-12-03 02:52:14.501825184 UTC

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
  "probabilityPct": 60,
  "rationale": "Evidence is mixed"
}
```

### forecast.aggregate — system — 2026-12-03 02:52:14.526683681 UTC

```json
{
  "high": 0.6602025811898432,
  "k": 1,
  "l": -1.850371707708594e-17,
  "low": 0.3397974188101569,
  "maximumPct": 70,
  "minimumPct": 30,
  "p": 0.5,
  "probabilitiesPct": [
    70,
    30,
    40,
    50,
    60
  ],
  "s": 0.6641971161145983,
  "sortedLogOdds": [
    -0.8472978603872036,
    -0.4054651081081643,
    0.0,
    0.4054651081081642,
    0.8472978603872034
  ],
  "split": null,
  "trimmedLogOdds": [
    -0.4054651081081643,
    0.0,
    0.4054651081081642
  ]
}
```

### forecast.bundle — system — 2026-12-03 02:52:14.526683681 UTC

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
      "label": "F5",
      "rationale": "Evidence is mixed",
      "referenceClass": "Comparable launches: [number withheld], [number withheld], [number withheld], [number withheld], [number withheld]; [redacted] wrote this"
    }
  ],
  "recipient": "member0"
}
```

### forecast.bundle — system — 2026-12-03 02:52:14.526683681 UTC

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
      "label": "F5",
      "rationale": "Evidence is mixed",
      "referenceClass": "Comparable launches: [number withheld], [number withheld], [number withheld], [number withheld], [number withheld]; [redacted] wrote this"
    }
  ],
  "recipient": "member1"
}
```

### forecast.bundle — system — 2026-12-03 02:52:14.526683681 UTC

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
  "recipient": "member2"
}
```

### forecast.bundle — system — 2026-12-03 02:52:14.526683681 UTC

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
      "label": "F5",
      "rationale": "Evidence is mixed",
      "referenceClass": "Comparable launches: [number withheld], [number withheld], [number withheld], [number withheld], [number withheld]; [redacted] wrote this"
    }
  ],
  "recipient": "member3"
}
```

### forecast.bundle — system — 2026-12-03 02:52:14.526683681 UTC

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
      "label": "F5",
      "rationale": "Evidence is mixed",
      "referenceClass": "Comparable launches: [number withheld], [number withheld], [number withheld], [number withheld], [number withheld]; [redacted] wrote this"
    }
  ],
  "recipient": "member4"
}
```

### forecast.revise — member0 — 2026-12-03 02:52:14.690353457 UTC

```json
{
  "changeReason": "Peer reasons persuaded me",
  "citedLabels": [
    "F2"
  ],
  "probabilityPct": 55
}
```

### forecast.revise — member1 — 2026-12-03 02:52:14.703348766 UTC

```json
{
  "changeReason": "Peer reasons persuaded me",
  "citedLabels": [
    "F1"
  ],
  "probabilityPct": 55
}
```

### forecast.revise — member2 — 2026-12-03 02:52:14.714229892 UTC

```json
{
  "changeReason": "Peer reasons persuaded me",
  "citedLabels": [
    "F1"
  ],
  "probabilityPct": 55
}
```

### forecast.revise — member3 — 2026-12-03 02:52:14.722216042 UTC

```json
{
  "changeReason": "Peer reasons persuaded me",
  "citedLabels": [
    "F1"
  ],
  "probabilityPct": 55
}
```

### forecast.revise — member4 — 2026-12-03 02:52:14.730026332 UTC

```json
{
  "changeReason": "Peer reasons persuaded me",
  "citedLabels": [
    "F1"
  ],
  "probabilityPct": 55
}
```

### forecast.aggregate — system — 2026-12-03 02:52:14.734606772 UTC

```json
{
  "high": 0.55,
  "k": 1,
  "l": 0.2006706954621514,
  "low": 0.55,
  "maximumPct": 55,
  "minimumPct": 55,
  "p": 0.55,
  "probabilitiesPct": [
    55,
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

### forecast.cruxes — judge — 2026-12-03 02:52:14.781002969 UTC

```json
{
  "cruxes": [
    {
      "higherLabels": [
        "F1"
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
### Call failure details · member5

Code: PROVIDER_ERROR; status: 503
