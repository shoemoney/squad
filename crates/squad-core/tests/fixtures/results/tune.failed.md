# tune

member5 could not complete a reply; that reply did not contribute to the
result. Tuned: 0.50 to 1.00 on held-out cases.

## Complete record

# TUNE

Tuned: 0.50 to 1.00 on held-out cases.

Reason: tuned

## Winning prompt

PROMPT improved and concise; handle uncertainty.

## Diff

```diff
--- original
+++ winner
@@ -1,1 +1,1 @@
-PROMPT answer clearly
\ No newline at end of file
+PROMPT improved and concise; handle uncertainty.
\ No newline at end of file
```

## Lineage

Original prompt · original

Generation 1 · member0
- Add precision — Avoid incomplete answers (T1)

## Held-out scores

| Case         | Criterion   | Original | Winner |
| ------------ | ----------- | -------: | -----: |
| Hypothesis 1 | Correctness | 2        | 4      |
| Hypothesis 1 | Conciseness | 2        | 4      |
| Hypothesis 2 | Correctness | 2        | 4      |
| Hypothesis 2 | Conciseness | 2        | 4      |
| Hypothesis 3 | Correctness | 2        | 4      |
| Hypothesis 3 | Conciseness | 2        | 4      |

## Train scores (last sheet)

| Case | Criterion   | Original | Winner |
| ---- | ----------- | -------: | -----: |
| T1   | Correctness | 2        | 4      |
| T1   | Conciseness | 2        | 4      |
| T2   | Correctness | 2        | 4      |
| T2   | Conciseness | 2        | 4      |
| T3   | Correctness | 2        | 4      |
| T3   | Conciseness | 2        | 4      |

## Generations

| Generation | Champion | Best variant | Promoted |
| ---------- | -------- | ------------ | -------- |
| 1          | 0.50     | 1.00         | true     |

Dropped case Comparison 4:a: duplicate

Dropped case Comparison 4:b: duplicate

Dropped case Comparison 5:a: duplicate

Dropped case Comparison 5:b: duplicate





## Run details

> Squad /export · complete transcript and evidence. For the shareable result, run /save.
Skipped member @member5 at tune.cases, tune.mutate
Skipped work 01a239d1-3c8f-722e-a7ab-31bb81f854d4
Skipped work 01a239d1-3e6c-7521-8c54-bf9923f125f4
### Reusable suite and full archive

The archive includes proposals, the frozen split, every candidate, execution, sheet label map, digest, lineage and skipped work.

```json
{
  "executions": [
    {
      "candidateId": "457b9497-091c-448c-bad4-a7e2da5cb398",
      "caseLabel": "H1",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "457b9497-091c-448c-bad4-a7e2da5cb398",
      "caseLabel": "H2",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "457b9497-091c-448c-bad4-a7e2da5cb398",
      "caseLabel": "H3",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "457b9497-091c-448c-bad4-a7e2da5cb398",
      "caseLabel": "T1",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "457b9497-091c-448c-bad4-a7e2da5cb398",
      "caseLabel": "T2",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "457b9497-091c-448c-bad4-a7e2da5cb398",
      "caseLabel": "T3",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "7cd11701-8237-4764-b333-26421aa196dc",
      "caseLabel": "T1",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "7cd11701-8237-4764-b333-26421aa196dc",
      "caseLabel": "T2",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "7cd11701-8237-4764-b333-26421aa196dc",
      "caseLabel": "T3",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "ba374005-942e-4d62-8c74-46634c2178a4",
      "caseLabel": "H1",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "ba374005-942e-4d62-8c74-46634c2178a4",
      "caseLabel": "H2",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "ba374005-942e-4d62-8c74-46634c2178a4",
      "caseLabel": "H3",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "ba374005-942e-4d62-8c74-46634c2178a4",
      "caseLabel": "T1",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "ba374005-942e-4d62-8c74-46634c2178a4",
      "caseLabel": "T2",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "ba374005-942e-4d62-8c74-46634c2178a4",
      "caseLabel": "T3",
      "output": "BASELINE output",
      "truncated": false
    }
  ],
  "tuneArchive": {
    "candidates": [
      {
        "author": null,
        "changes": [],
        "generation": 0,
        "id": "ba374005-942e-4d62-8c74-46634c2178a4",
        "incomplete": false,
        "parent": null,
        "prompt": "PROMPT answer clearly"
      },
      {
        "author": "member3",
        "changes": [
          {
            "targets": [
              "T1"
            ],
            "what": "Add precision",
            "why": "Avoid incomplete answers"
          }
        ],
        "generation": 1,
        "id": "7cd11701-8237-4764-b333-26421aa196dc",
        "incomplete": false,
        "parent": "ba374005-942e-4d62-8c74-46634c2178a4",
        "prompt": "PROMPT improved and concise; handle uncertainty."
      },
      {
        "author": "member0",
        "changes": [
          {
            "targets": [
              "T1"
            ],
            "what": "Add precision",
            "why": "Avoid incomplete answers"
          }
        ],
        "generation": 1,
        "id": "457b9497-091c-448c-bad4-a7e2da5cb398",
        "incomplete": false,
        "parent": "ba374005-942e-4d62-8c74-46634c2178a4",
        "prompt": "PROMPT improved and concise; handle uncertainty."
      }
    ],
    "champion": "457b9497-091c-448c-bad4-a7e2da5cb398",
    "champions": [
      "ba374005-942e-4d62-8c74-46634c2178a4",
      "457b9497-091c-448c-bad4-a7e2da5cb398"
    ],
    "digests": [
      {
        "cases": [
          {
            "caseLabel": "T1",
            "kind": "typical",
            "note": "Partially addresses requested behavior",
            "scores": [
              {
                "criterion": "Correctness",
                "score": 2
              },
              {
                "criterion": "Conciseness",
                "score": 2
              }
            ]
          },
          {
            "caseLabel": "T2",
            "kind": "edge",
            "note": "Partially addresses requested behavior",
            "scores": [
              {
                "criterion": "Correctness",
                "score": 2
              },
              {
                "criterion": "Conciseness",
                "score": 2
              }
            ]
          },
          {
            "caseLabel": "T3",
            "kind": "edge",
            "note": "Partially addresses requested behavior",
            "scores": [
              {
                "criterion": "Correctness",
                "score": 2
              },
              {
                "criterion": "Conciseness",
                "score": 2
              }
            ]
          }
        ]
      },
      {
        "cases": [
          {
            "caseLabel": "T1",
            "kind": "typical",
            "note": "Partially addresses requested behavior",
            "scores": [
              {
                "criterion": "Correctness",
                "score": 4
              },
              {
                "criterion": "Conciseness",
                "score": 4
              }
            ]
          },
          {
            "caseLabel": "T2",
            "kind": "edge",
            "note": "Partially addresses requested behavior",
            "scores": [
              {
                "criterion": "Correctness",
                "score": 4
              },
              {
                "criterion": "Conciseness",
                "score": 4
              }
            ]
          },
          {
            "caseLabel": "T3",
            "kind": "edge",
            "note": "Partially addresses requested behavior",
            "scores": [
              {
                "criterion": "Correctness",
                "score": 4
              },
              {
                "criterion": "Conciseness",
                "score": 4
              }
            ]
          }
        ]
      }
    ],
    "finalists": [
      "ba374005-942e-4d62-8c74-46634c2178a4",
      "457b9497-091c-448c-bad4-a7e2da5cb398"
    ],
    "generation": 1,
    "generations": [
      {
        "best": "457b9497-091c-448c-bad4-a7e2da5cb398",
        "champion": "457b9497-091c-448c-bad4-a7e2da5cb398",
        "generation": 1,
        "promoted": true,
        "scores": {
          "457b9497-091c-448c-bad4-a7e2da5cb398": 1.0,
          "7cd11701-8237-4764-b333-26421aa196dc": 1.0,
          "ba374005-942e-4d62-8c74-46634c2178a4": 0.5
        }
      }
    ],
    "holdout": {
      "dropped": [],
      "finalists": [
        "ba374005-942e-4d62-8c74-46634c2178a4",
        "457b9497-091c-448c-bad4-a7e2da5cb398"
      ],
      "scores": {
        "457b9497-091c-448c-bad4-a7e2da5cb398": 1.0,
        "ba374005-942e-4d62-8c74-46634c2178a4": 0.5
      },
      "winner": "457b9497-091c-448c-bad4-a7e2da5cb398"
    },
    "jobs": [],
    "maps": {
      "H1": {
        "A": "457b9497-091c-448c-bad4-a7e2da5cb398",
        "B": "ba374005-942e-4d62-8c74-46634c2178a4"
      },
      "H2": {
        "A": "ba374005-942e-4d62-8c74-46634c2178a4",
        "B": "457b9497-091c-448c-bad4-a7e2da5cb398"
      },
      "H3": {
        "A": "457b9497-091c-448c-bad4-a7e2da5cb398",
        "B": "ba374005-942e-4d62-8c74-46634c2178a4"
      }
    },
    "proposals": {
      "member0": {
        "cases": [
          {
            "expect": [
              "SECRET_EXPECT useful answer"
            ],
            "input": "SECRET_CASE one two three four five six seven",
            "kind": "typical",
            "localId": "a",
            "mustNot": [
              "SECRET_FORBIDDEN fabrication"
            ]
          },
          {
            "expect": [
              "SECRET_EXPECT concise"
            ],
            "input": "SECRET_EDGE input",
            "kind": "edge",
            "localId": "b",
            "mustNot": []
          }
        ],
        "criteria": [
          {
            "description": "SECRET_RUBRIC correct response to every requirement",
            "localId": "r",
            "name": "Correctness"
          },
          {
            "description": "SECRET_RUBRIC avoid padding",
            "localId": "s",
            "name": "Conciseness"
          }
        ]
      },
      "member1": {
        "cases": [
          {
            "expect": [
              "SECRET_EXPECT useful answer"
            ],
            "input": "SECRET_CASE one two three four five six seven",
            "kind": "typical",
            "localId": "a",
            "mustNot": [
              "SECRET_FORBIDDEN fabrication"
            ]
          },
          {
            "expect": [
              "SECRET_EXPECT concise"
            ],
            "input": "SECRET_EDGE input",
            "kind": "edge",
            "localId": "b",
            "mustNot": []
          }
        ],
        "criteria": [
          {
            "description": "SECRET_RUBRIC correct response to every requirement",
            "localId": "r",
            "name": "Correctness"
          },
          {
            "description": "SECRET_RUBRIC avoid padding",
            "localId": "s",
            "name": "Conciseness"
          }
        ]
      },
      "member2": {
        "cases": [
          {
            "expect": [
              "SECRET_EXPECT useful answer"
            ],
            "input": "SECRET_CASE one two three four five six seven",
            "kind": "typical",
            "localId": "a",
            "mustNot": [
              "SECRET_FORBIDDEN fabrication"
            ]
          },
          {
            "expect": [
              "SECRET_EXPECT concise"
            ],
            "input": "SECRET_EDGE input",
            "kind": "edge",
            "localId": "b",
            "mustNot": []
          }
        ],
        "criteria": [
          {
            "description": "SECRET_RUBRIC correct response to every requirement",
            "localId": "r",
            "name": "Correctness"
          },
          {
            "description": "SECRET_RUBRIC avoid padding",
            "localId": "s",
            "name": "Conciseness"
          }
        ]
      },
      "member3": {
        "cases": [
          {
            "expect": [
              "SECRET_EXPECT useful answer"
            ],
            "input": "SECRET_CASE one two three four five six seven",
            "kind": "typical",
            "localId": "a",
            "mustNot": [
              "SECRET_FORBIDDEN fabrication"
            ]
          },
          {
            "expect": [
              "SECRET_EXPECT concise"
            ],
            "input": "SECRET_EDGE input",
            "kind": "edge",
            "localId": "b",
            "mustNot": []
          }
        ],
        "criteria": [
          {
            "description": "SECRET_RUBRIC correct response to every requirement",
            "localId": "r",
            "name": "Correctness"
          },
          {
            "description": "SECRET_RUBRIC avoid padding",
            "localId": "s",
            "name": "Conciseness"
          }
        ]
      },
      "member4": {
        "cases": [
          {
            "expect": [
              "SECRET_EXPECT useful answer"
            ],
            "input": "SECRET_CASE one two three four five six seven",
            "kind": "typical",
            "localId": "a",
            "mustNot": [
              "SECRET_FORBIDDEN fabrication"
            ]
          },
          {
            "expect": [
              "SECRET_EXPECT concise"
            ],
            "input": "SECRET_EDGE input",
            "kind": "edge",
            "localId": "b",
            "mustNot": []
          }
        ],
        "criteria": [
          {
            "description": "SECRET_RUBRIC correct response to every requirement",
            "localId": "r",
            "name": "Correctness"
          },
          {
            "description": "SECRET_RUBRIC avoid padding",
            "localId": "s",
            "name": "Conciseness"
          }
        ]
      }
    },
    "redaction": [
      "fixture",
      "fixture/judge",
      "fixture/member0",
      "fixture/member1",
      "fixture/member2",
      "fixture/member3",
      "fixture/member4",
      "fixture/member5",
      "judge",
      "member0",
      "member1",
      "member2",
      "member3",
      "member4",
      "member5"
    ],
    "report": {
      "diff": "--- original\n+++ winner\n@@ -1,1 +1,1 @@\n-PROMPT answer clearly\n\\ No newline at end of file\n+PROMPT improved and concise; handle uncertainty.\n\\ No newline at end of file\n",
      "prompt": "PROMPT improved and concise; handle uncertainty.",
      "reason": "tuned",
      "resultLine": "Tuned: 0.50 to 1.00 on held-out cases.",
      "winner": "457b9497-091c-448c-bad4-a7e2da5cb398"
    },
    "setup": {
      "executor": {
        "effort": "high",
        "model": "fixture/judge"
      },
      "generations": 1,
      "lengthBudget": 153,
      "participants": [
        "member0",
        "member1",
        "member2",
        "member3",
        "member4",
        "member5"
      ],
      "prompt": "PROMPT answer clearly",
      "rotation": [
        "member3",
        "member0",
        "member5",
        "member4",
        "member2",
        "member1"
      ],
      "seed": "7cc00a1e-d1be-47fe-9754-8e0cd6097631",
      "task": "provide helpful concise answers"
    },
    "sheets": [
      {
        "generation": 0,
        "holdout": false,
        "maps": {
          "T1": {
            "A": "ba374005-942e-4d62-8c74-46634c2178a4"
          },
          "T2": {
            "A": "ba374005-942e-4d62-8c74-46634c2178a4"
          },
          "T3": {
            "A": "ba374005-942e-4d62-8c74-46634c2178a4"
          }
        },
        "sheet": {
          "cases": [
            {
              "caseLabel": "T1",
              "outputs": [
                {
                  "label": "A",
                  "note": "Partially addresses requested behavior",
                  "scores": [
                    {
                      "criterion": "Correctness",
                      "score": 2
                    },
                    {
                      "criterion": "Conciseness",
                      "score": 2
                    }
                  ]
                }
              ]
            },
            {
              "caseLabel": "T2",
              "outputs": [
                {
                  "label": "A",
                  "note": "Partially addresses requested behavior",
                  "scores": [
                    {
                      "criterion": "Correctness",
                      "score": 2
                    },
                    {
                      "criterion": "Conciseness",
                      "score": 2
                    }
                  ]
                }
              ]
            },
            {
              "caseLabel": "T3",
              "outputs": [
                {
                  "label": "A",
                  "note": "Partially addresses requested behavior",
                  "scores": [
                    {
                      "criterion": "Correctness",
                      "score": 2
                    },
                    {
                      "criterion": "Conciseness",
                      "score": 2
                    }
                  ]
                }
              ]
            }
          ]
        }
      },
      {
        "generation": 1,
        "holdout": false,
        "maps": {
          "T1": {
            "A": "457b9497-091c-448c-bad4-a7e2da5cb398",
            "B": "ba374005-942e-4d62-8c74-46634c2178a4",
            "C": "7cd11701-8237-4764-b333-26421aa196dc"
          },
          "T2": {
            "A": "ba374005-942e-4d62-8c74-46634c2178a4",
            "B": "7cd11701-8237-4764-b333-26421aa196dc",
            "C": "457b9497-091c-448c-bad4-a7e2da5cb398"
          },
          "T3": {
            "A": "7cd11701-8237-4764-b333-26421aa196dc",
            "B": "457b9497-091c-448c-bad4-a7e2da5cb398",
            "C": "ba374005-942e-4d62-8c74-46634c2178a4"
          }
        },
        "sheet": {
          "cases": [
            {
              "caseLabel": "T1",
              "outputs": [
                {
                  "label": "A",
                  "note": "Partially addresses requested behavior",
                  "scores": [
                    {
                      "criterion": "Correctness",
                      "score": 4
                    },
                    {
                      "criterion": "Conciseness",
                      "score": 4
                    }
                  ]
                },
                {
                  "label": "B",
                  "note": "Partially addresses requested behavior",
                  "scores": [
                    {
                      "criterion": "Correctness",
                      "score": 2
                    },
                    {
                      "criterion": "Conciseness",
                      "score": 2
                    }
                  ]
                },
                {
                  "label": "C",
                  "note": "Partially addresses requested behavior",
                  "scores": [
                    {
                      "criterion": "Correctness",
                      "score": 4
                    },
                    {
                      "criterion": "Conciseness",
                      "score": 4
                    }
                  ]
                }
              ]
            },
            {
              "caseLabel": "T2",
              "outputs": [
                {
                  "label": "A",
                  "note": "Partially addresses requested behavior",
                  "scores": [
                    {
                      "criterion": "Correctness",
                      "score": 2
                    },
                    {
                      "criterion": "Conciseness",
                      "score": 2
                    }
                  ]
                },
                {
                  "label": "B",
                  "note": "Partially addresses requested behavior",
                  "scores": [
                    {
                      "criterion": "Correctness",
                      "score": 4
                    },
                    {
                      "criterion": "Conciseness",
                      "score": 4
                    }
                  ]
                },
                {
                  "label": "C",
                  "note": "Partially addresses requested behavior",
                  "scores": [
                    {
                      "criterion": "Correctness",
                      "score": 4
                    },
                    {
                      "criterion": "Conciseness",
                      "score": 4
                    }
                  ]
                }
              ]
            },
            {
              "caseLabel": "T3",
              "outputs": [
                {
                  "label": "A",
                  "note": "Partially addresses requested behavior",
                  "scores": [
                    {
                      "criterion": "Correctness",
                      "score": 4
                    },
                    {
                      "criterion": "Conciseness",
                      "score": 4
                    }
                  ]
                },
                {
                  "label": "B",
                  "note": "Partially addresses requested behavior",
                  "scores": [
                    {
                      "criterion": "Correctness",
                      "score": 4
                    },
                    {
                      "criterion": "Conciseness",
                      "score": 4
                    }
                  ]
                },
                {
                  "label": "C",
                  "note": "Partially addresses requested behavior",
                  "scores": [
                    {
                      "criterion": "Correctness",
                      "score": 2
                    },
                    {
                      "criterion": "Conciseness",
                      "score": 2
                    }
                  ]
                }
              ]
            }
          ]
        }
      },
      {
        "generation": 1,
        "holdout": true,
        "maps": {
          "H1": {
            "A": "457b9497-091c-448c-bad4-a7e2da5cb398",
            "B": "ba374005-942e-4d62-8c74-46634c2178a4"
          },
          "H2": {
            "A": "ba374005-942e-4d62-8c74-46634c2178a4",
            "B": "457b9497-091c-448c-bad4-a7e2da5cb398"
          },
          "H3": {
            "A": "457b9497-091c-448c-bad4-a7e2da5cb398",
            "B": "ba374005-942e-4d62-8c74-46634c2178a4"
          }
        },
        "sheet": {
          "cases": [
            {
              "caseLabel": "H1",
              "outputs": [
                {
                  "label": "A",
                  "note": "Partially addresses requested behavior",
                  "scores": [
                    {
                      "criterion": "Correctness",
                      "score": 4
                    },
                    {
                      "criterion": "Conciseness",
                      "score": 4
                    }
                  ]
                },
                {
                  "label": "B",
                  "note": "Partially addresses requested behavior",
                  "scores": [
                    {
                      "criterion": "Correctness",
                      "score": 2
                    },
                    {
                      "criterion": "Conciseness",
                      "score": 2
                    }
                  ]
                }
              ]
            },
            {
              "caseLabel": "H2",
              "outputs": [
                {
                  "label": "A",
                  "note": "Partially addresses requested behavior",
                  "scores": [
                    {
                      "criterion": "Correctness",
                      "score": 2
                    },
                    {
                      "criterion": "Conciseness",
                      "score": 2
                    }
                  ]
                },
                {
                  "label": "B",
                  "note": "Partially addresses requested behavior",
                  "scores": [
                    {
                      "criterion": "Correctness",
                      "score": 4
                    },
                    {
                      "criterion": "Conciseness",
                      "score": 4
                    }
                  ]
                }
              ]
            },
            {
              "caseLabel": "H3",
              "outputs": [
                {
                  "label": "A",
                  "note": "Partially addresses requested behavior",
                  "scores": [
                    {
                      "criterion": "Correctness",
                      "score": 4
                    },
                    {
                      "criterion": "Conciseness",
                      "score": 4
                    }
                  ]
                },
                {
                  "label": "B",
                  "note": "Partially addresses requested behavior",
                  "scores": [
                    {
                      "criterion": "Correctness",
                      "score": 2
                    },
                    {
                      "criterion": "Conciseness",
                      "score": 2
                    }
                  ]
                }
              ]
            }
          ]
        }
      }
    ],
    "skipped": [
      "01a239d1-3c8f-722e-a7ab-31bb81f854d4",
      "01a239d1-3e6c-7521-8c54-bf9923f125f4"
    ],
    "skippedMembers": [
      "member5"
    ],
    "skippedSteps": {
      "01a239d1-3c8f-722e-a7ab-31bb81f854d4": [
        "member5",
        "tune.cases"
      ],
      "01a239d1-3e6c-7521-8c54-bf9923f125f4": [
        "member5",
        "tune.mutate"
      ]
    },
    "suite": {
      "dropped": [
        {
          "caseRef": "P4:a",
          "why": "duplicate"
        },
        {
          "caseRef": "P4:b",
          "why": "duplicate"
        },
        {
          "caseRef": "P5:a",
          "why": "duplicate"
        },
        {
          "caseRef": "P5:b",
          "why": "duplicate"
        }
      ],
      "holdout": [
        {
          "case": {
            "expect": [
              "SECRET_EXPECT useful answer"
            ],
            "input": "SECRET_CASE one two three four five six seven",
            "kind": "typical",
            "localId": "a",
            "mustNot": [
              "SECRET_FORBIDDEN fabrication"
            ]
          },
          "label": "H1",
          "sourceRef": "P2:a"
        },
        {
          "case": {
            "expect": [
              "SECRET_EXPECT useful answer"
            ],
            "input": "SECRET_CASE one two three four five six seven",
            "kind": "typical",
            "localId": "a",
            "mustNot": [
              "SECRET_FORBIDDEN fabrication"
            ]
          },
          "label": "H2",
          "sourceRef": "P1:a"
        },
        {
          "case": {
            "expect": [
              "SECRET_EXPECT concise"
            ],
            "input": "SECRET_EDGE input",
            "kind": "edge",
            "localId": "b",
            "mustNot": []
          },
          "label": "H3",
          "sourceRef": "P1:b"
        }
      ],
      "rubric": [
        {
          "description": "SECRET_RUBRIC correct response to every requirement",
          "name": "Correctness",
          "sourceRefs": [
            "P1:r"
          ]
        },
        {
          "description": "SECRET_RUBRIC avoid padding",
          "name": "Conciseness",
          "sourceRefs": [
            "P1:s"
          ]
        }
      ],
      "train": [
        {
          "case": {
            "expect": [
              "SECRET_EXPECT useful answer"
            ],
            "input": "SECRET_CASE one two three four five six seven",
            "kind": "typical",
            "localId": "a",
            "mustNot": [
              "SECRET_FORBIDDEN fabrication"
            ]
          },
          "label": "T1",
          "sourceRef": "P3:a"
        },
        {
          "case": {
            "expect": [
              "SECRET_EXPECT concise"
            ],
            "input": "SECRET_EDGE input",
            "kind": "edge",
            "localId": "b",
            "mustNot": []
          },
          "label": "T2",
          "sourceRef": "P2:b"
        },
        {
          "case": {
            "expect": [
              "SECRET_EXPECT concise"
            ],
            "input": "SECRET_EDGE input",
            "kind": "edge",
            "localId": "b",
            "mustNot": []
          },
          "label": "T3",
          "sourceRef": "P3:b"
        }
      ]
    }
  }
}
```
### Call failure details · member5

Code: PROVIDER_ERROR; status: 503
