# decide

member5 could not complete a reply; that reply did not contribute to the
result. Winner: Build. robust · margin 3.00 points · 5 members rank the
leader first

## Complete record

# Decide

Status: complete (complete)

DECIDE

OPTIONS
- Build — A service
- Buy — A service

RUBRIC

- Cost: Higher scores are better (weight 60%; support 5)
- Reliability: Higher scores are better (weight 40%; support 5)

Winner: Build
robust · margin 3.00 points · 5 members rank the leader first

| Option | Total points |
| ------ | -----------: |
| Build  | 8.00         |
| Buy    | 5.00         |

SCORES (* contested: score range ≥ 4)

| Criterion   | Build | Buy  |
| ----------- | ----: | ---: |
| Cost        | 8.00  | 5.00 |
| Reliability | 8.00  | 5.00 |

WHAT FLIPS IT

| Removed criterion | Ranking                                 |
| ----------------- | --------------------------------------- |
| Cost              | Build (8.00 points) > Buy (5.00 points) |
| Reliability       | Build (8.00 points) > Buy (5.00 points) |

| Criterion | Rival | Overtakes when weight |
| --------- | ----- | --------------------: |

Flip conditions

Dissents

Evidence gaps
- Validate cost estimates

Skipped members: member5: decide.options, member5: decide.criteria, member5: decide.score

## Committed proposals and tally inputs


## Run details

> Squad /export · complete transcript and evidence. For the shareable result, run /save.
#### decide.options · member0

```json
{
  "options": [
    {
      "description": "Build the service",
      "localId": "a",
      "name": "Build"
    },
    {
      "description": "Buy the service",
      "localId": "b",
      "name": "Buy"
    }
  ]
}
```

#### decide.options · member1

```json
{
  "options": [
    {
      "description": "Build the service",
      "localId": "a",
      "name": "Build"
    },
    {
      "description": "Buy the service",
      "localId": "b",
      "name": "Buy"
    }
  ]
}
```

#### decide.options · member2

```json
{
  "options": [
    {
      "description": "Build the service",
      "localId": "a",
      "name": "Build"
    },
    {
      "description": "Buy the service",
      "localId": "b",
      "name": "Buy"
    }
  ]
}
```

#### decide.options · member3

```json
{
  "options": [
    {
      "description": "Build the service",
      "localId": "a",
      "name": "Build"
    },
    {
      "description": "Buy the service",
      "localId": "b",
      "name": "Buy"
    }
  ]
}
```

#### decide.options · member4

```json
{
  "options": [
    {
      "description": "Build the service",
      "localId": "a",
      "name": "Build"
    },
    {
      "description": "Buy the service",
      "localId": "b",
      "name": "Buy"
    }
  ]
}
```

#### decide.shortlist · judge

```json
{
  "options": [
    {
      "description": "A service",
      "name": "Build",
      "optionId": "o1",
      "sources": [
        {
          "localId": "a",
          "memberLabel": "Member1"
        },
        {
          "localId": "a",
          "memberLabel": "Member4"
        },
        {
          "localId": "a",
          "memberLabel": "Member5"
        },
        {
          "localId": "a",
          "memberLabel": "Member2"
        },
        {
          "localId": "a",
          "memberLabel": "Member6"
        }
      ]
    },
    {
      "description": "A service",
      "name": "Buy",
      "optionId": "o2",
      "sources": [
        {
          "localId": "b",
          "memberLabel": "Member1"
        },
        {
          "localId": "b",
          "memberLabel": "Member4"
        },
        {
          "localId": "b",
          "memberLabel": "Member5"
        },
        {
          "localId": "b",
          "memberLabel": "Member2"
        },
        {
          "localId": "b",
          "memberLabel": "Member6"
        }
      ]
    }
  ]
}
```

#### decide.criteria · member0

```json
{
  "criteria": [
    {
      "definition": "Lower cost is better",
      "localId": "a",
      "name": "Cost",
      "weight": 60
    },
    {
      "definition": "More reliable is better",
      "localId": "b",
      "name": "Reliability",
      "weight": 40
    }
  ]
}
```

#### decide.criteria · member1

```json
{
  "criteria": [
    {
      "definition": "Lower cost is better",
      "localId": "a",
      "name": "Cost",
      "weight": 60
    },
    {
      "definition": "More reliable is better",
      "localId": "b",
      "name": "Reliability",
      "weight": 40
    }
  ]
}
```

#### decide.criteria · member2

```json
{
  "criteria": [
    {
      "definition": "Lower cost is better",
      "localId": "a",
      "name": "Cost",
      "weight": 60
    },
    {
      "definition": "More reliable is better",
      "localId": "b",
      "name": "Reliability",
      "weight": 40
    }
  ]
}
```

#### decide.criteria · member3

```json
{
  "criteria": [
    {
      "definition": "Lower cost is better",
      "localId": "a",
      "name": "Cost",
      "weight": 60
    },
    {
      "definition": "More reliable is better",
      "localId": "b",
      "name": "Reliability",
      "weight": 40
    }
  ]
}
```

#### decide.criteria · member4

```json
{
  "criteria": [
    {
      "definition": "Lower cost is better",
      "localId": "a",
      "name": "Cost",
      "weight": 60
    },
    {
      "definition": "More reliable is better",
      "localId": "b",
      "name": "Reliability",
      "weight": 40
    }
  ]
}
```

#### decide.freeze · judge

```json
{
  "criteria": [
    {
      "criterionId": "c1",
      "definition": "Higher scores are better",
      "name": "Cost",
      "sources": [
        {
          "localId": "a",
          "memberLabel": "Member1"
        },
        {
          "localId": "a",
          "memberLabel": "Member4"
        },
        {
          "localId": "a",
          "memberLabel": "Member5"
        },
        {
          "localId": "a",
          "memberLabel": "Member2"
        },
        {
          "localId": "a",
          "memberLabel": "Member6"
        }
      ]
    },
    {
      "criterionId": "c2",
      "definition": "Higher scores are better",
      "name": "Reliability",
      "sources": [
        {
          "localId": "b",
          "memberLabel": "Member1"
        },
        {
          "localId": "b",
          "memberLabel": "Member4"
        },
        {
          "localId": "b",
          "memberLabel": "Member5"
        },
        {
          "localId": "b",
          "memberLabel": "Member2"
        },
        {
          "localId": "b",
          "memberLabel": "Member6"
        }
      ]
    }
  ]
}
```

#### decide.rubric · system

```json
{
  "dropped": [],
  "kept": [
    {
      "criterion": {
        "criterionId": "c1",
        "definition": "Higher scores are better",
        "name": "Cost",
        "sources": [
          {
            "localId": "a",
            "memberLabel": "Member1"
          },
          {
            "localId": "a",
            "memberLabel": "Member4"
          },
          {
            "localId": "a",
            "memberLabel": "Member5"
          },
          {
            "localId": "a",
            "memberLabel": "Member2"
          },
          {
            "localId": "a",
            "memberLabel": "Member6"
          }
        ]
      },
      "meanWeight": 60.0,
      "support": 5,
      "weight": 0.6
    },
    {
      "criterion": {
        "criterionId": "c2",
        "definition": "Higher scores are better",
        "name": "Reliability",
        "sources": [
          {
            "localId": "b",
            "memberLabel": "Member1"
          },
          {
            "localId": "b",
            "memberLabel": "Member4"
          },
          {
            "localId": "b",
            "memberLabel": "Member5"
          },
          {
            "localId": "b",
            "memberLabel": "Member2"
          },
          {
            "localId": "b",
            "memberLabel": "Member6"
          }
        ]
      },
      "meanWeight": 40.0,
      "support": 5,
      "weight": 0.4
    }
  ]
}
```

#### decide.score · member0

```json
{
  "cells": [
    {
      "criterionId": "c1",
      "evidence": "Source assumptions support this score",
      "optionId": "o1",
      "score": 8
    },
    {
      "criterionId": "c2",
      "evidence": "Source assumptions support this score",
      "optionId": "o1",
      "score": 8
    },
    {
      "criterionId": "c1",
      "evidence": "Source assumptions support this score",
      "optionId": "o2",
      "score": 5
    },
    {
      "criterionId": "c2",
      "evidence": "Source assumptions support this score",
      "optionId": "o2",
      "score": 5
    }
  ]
}
```

#### decide.score · member1

```json
{
  "cells": [
    {
      "criterionId": "c1",
      "evidence": "Source assumptions support this score",
      "optionId": "o2",
      "score": 5
    },
    {
      "criterionId": "c2",
      "evidence": "Source assumptions support this score",
      "optionId": "o2",
      "score": 5
    },
    {
      "criterionId": "c1",
      "evidence": "Source assumptions support this score",
      "optionId": "o1",
      "score": 8
    },
    {
      "criterionId": "c2",
      "evidence": "Source assumptions support this score",
      "optionId": "o1",
      "score": 8
    }
  ]
}
```

#### decide.score · member2

```json
{
  "cells": [
    {
      "criterionId": "c1",
      "evidence": "Source assumptions support this score",
      "optionId": "o1",
      "score": 8
    },
    {
      "criterionId": "c2",
      "evidence": "Source assumptions support this score",
      "optionId": "o1",
      "score": 8
    },
    {
      "criterionId": "c1",
      "evidence": "Source assumptions support this score",
      "optionId": "o2",
      "score": 5
    },
    {
      "criterionId": "c2",
      "evidence": "Source assumptions support this score",
      "optionId": "o2",
      "score": 5
    }
  ]
}
```

#### decide.score · member3

```json
{
  "cells": [
    {
      "criterionId": "c1",
      "evidence": "Source assumptions support this score",
      "optionId": "o2",
      "score": 5
    },
    {
      "criterionId": "c2",
      "evidence": "Source assumptions support this score",
      "optionId": "o2",
      "score": 5
    },
    {
      "criterionId": "c1",
      "evidence": "Source assumptions support this score",
      "optionId": "o1",
      "score": 8
    },
    {
      "criterionId": "c2",
      "evidence": "Source assumptions support this score",
      "optionId": "o1",
      "score": 8
    }
  ]
}
```

#### decide.score · member4

```json
{
  "cells": [
    {
      "criterionId": "c1",
      "evidence": "Source assumptions support this score",
      "optionId": "o2",
      "score": 5
    },
    {
      "criterionId": "c2",
      "evidence": "Source assumptions support this score",
      "optionId": "o2",
      "score": 5
    },
    {
      "criterionId": "c1",
      "evidence": "Source assumptions support this score",
      "optionId": "o1",
      "score": 8
    },
    {
      "criterionId": "c2",
      "evidence": "Source assumptions support this score",
      "optionId": "o1",
      "score": 8
    }
  ]
}
```

#### decide.matrix · system

```json
{
  "cells": [
    {
      "contested": false,
      "criterionId": "c1",
      "median": 8.0,
      "optionId": "o1"
    },
    {
      "contested": false,
      "criterionId": "c2",
      "median": 8.0,
      "optionId": "o1"
    },
    {
      "contested": false,
      "criterionId": "c1",
      "median": 5.0,
      "optionId": "o2"
    },
    {
      "contested": false,
      "criterionId": "c2",
      "median": 5.0,
      "optionId": "o2"
    }
  ],
  "flips": [],
  "leaveOneOut": [
    {
      "criterionId": "c1",
      "ranking": [
        {
          "optionId": "o1",
          "total": 8.0
        },
        {
          "optionId": "o2",
          "total": 5.0
        }
      ]
    },
    {
      "criterionId": "c2",
      "ranking": [
        {
          "optionId": "o1",
          "total": 8.0
        },
        {
          "optionId": "o2",
          "total": 5.0
        }
      ]
    }
  ],
  "margin": 3.0,
  "memberSupport": 5,
  "ranking": [
    {
      "optionId": "o1",
      "total": 8.0
    },
    {
      "optionId": "o2",
      "total": 5.0
    }
  ],
  "robust": true,
  "winner": "o1"
}
```

#### decide.explain · judge

```json
{
  "dissents": [],
  "evidenceGaps": [
    "Validate cost estimates"
  ],
  "flipConditions": []
}
```

#### decide.report · system

```json
{
  "explanation": {
    "dissents": [],
    "evidenceGaps": [
      "Validate cost estimates"
    ],
    "flipConditions": []
  },
  "matrix": {
    "cells": [
      {
        "contested": false,
        "criterionId": "c1",
        "median": 8.0,
        "optionId": "o1"
      },
      {
        "contested": false,
        "criterionId": "c2",
        "median": 8.0,
        "optionId": "o1"
      },
      {
        "contested": false,
        "criterionId": "c1",
        "median": 5.0,
        "optionId": "o2"
      },
      {
        "contested": false,
        "criterionId": "c2",
        "median": 5.0,
        "optionId": "o2"
      }
    ],
    "flips": [],
    "leaveOneOut": [
      {
        "criterionId": "c1",
        "ranking": [
          {
            "optionId": "o1",
            "total": 8.0
          },
          {
            "optionId": "o2",
            "total": 5.0
          }
        ]
      },
      {
        "criterionId": "c2",
        "ranking": [
          {
            "optionId": "o1",
            "total": 8.0
          },
          {
            "optionId": "o2",
            "total": 5.0
          }
        ]
      }
    ],
    "margin": 3.0,
    "memberSupport": 5,
    "ranking": [
      {
        "optionId": "o1",
        "total": 8.0
      },
      {
        "optionId": "o2",
        "total": 5.0
      }
    ],
    "robust": true,
    "winner": "o1"
  },
  "options": [
    {
      "description": "A service",
      "name": "Build",
      "optionId": "o1"
    },
    {
      "description": "A service",
      "name": "Buy",
      "optionId": "o2"
    }
  ],
  "proposers": {
    "Member1": "member0",
    "Member2": "member3",
    "Member3": "member5",
    "Member4": "member1",
    "Member5": "member2",
    "Member6": "member4"
  },
  "rubric": {
    "dropped": [],
    "kept": [
      {
        "criterion": {
          "criterionId": "c1",
          "definition": "Higher scores are better",
          "name": "Cost",
          "sources": [
            {
              "localId": "a",
              "memberLabel": "Member1"
            },
            {
              "localId": "a",
              "memberLabel": "Member4"
            },
            {
              "localId": "a",
              "memberLabel": "Member5"
            },
            {
              "localId": "a",
              "memberLabel": "Member2"
            },
            {
              "localId": "a",
              "memberLabel": "Member6"
            }
          ]
        },
        "meanWeight": 60.0,
        "support": 5,
        "weight": 0.6
      },
      {
        "criterion": {
          "criterionId": "c2",
          "definition": "Higher scores are better",
          "name": "Reliability",
          "sources": [
            {
              "localId": "b",
              "memberLabel": "Member1"
            },
            {
              "localId": "b",
              "memberLabel": "Member4"
            },
            {
              "localId": "b",
              "memberLabel": "Member5"
            },
            {
              "localId": "b",
              "memberLabel": "Member2"
            },
            {
              "localId": "b",
              "memberLabel": "Member6"
            }
          ]
        },
        "meanWeight": 40.0,
        "support": 5,
        "weight": 0.4
      }
    ]
  },
  "skipped": [
    "member5: decide.options",
    "member5: decide.criteria",
    "member5: decide.score"
  ]
}
```

### Call failure details · member5

Code: PROVIDER_ERROR; status: 503
- Reference 1: `01a2396c-95d4-778c-b5e1-17134f8b71bb`
