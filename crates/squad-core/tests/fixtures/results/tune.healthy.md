# tune

Tuned: 0.50 to 1.00 on held-out cases.
Read the result and its supporting evidence below.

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

Generation 1 · member3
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

Dropped case Comparison 6:a: duplicate

Dropped case Comparison 6:b: duplicate


## Run details

> Squad /export · complete transcript and evidence. For the shareable result, run /save.
### Reusable suite and full archive

The archive includes proposals, the frozen split, every candidate, execution, sheet label map, digest, lineage and skipped work.

```json
{
  "executions": [
    {
      "candidateId": "715640a8-a728-463c-8a69-67c050771a16",
      "caseLabel": "T1",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "715640a8-a728-463c-8a69-67c050771a16",
      "caseLabel": "T2",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "715640a8-a728-463c-8a69-67c050771a16",
      "caseLabel": "T3",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "89ae5225-7b7c-495e-bb78-c902707e08fc",
      "caseLabel": "H1",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "89ae5225-7b7c-495e-bb78-c902707e08fc",
      "caseLabel": "H2",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "89ae5225-7b7c-495e-bb78-c902707e08fc",
      "caseLabel": "H3",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "89ae5225-7b7c-495e-bb78-c902707e08fc",
      "caseLabel": "T1",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "89ae5225-7b7c-495e-bb78-c902707e08fc",
      "caseLabel": "T2",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "89ae5225-7b7c-495e-bb78-c902707e08fc",
      "caseLabel": "T3",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "af47a3ad-4258-4b1e-896b-d7dc69f98b5b",
      "caseLabel": "H1",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "af47a3ad-4258-4b1e-896b-d7dc69f98b5b",
      "caseLabel": "H2",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "af47a3ad-4258-4b1e-896b-d7dc69f98b5b",
      "caseLabel": "H3",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "af47a3ad-4258-4b1e-896b-d7dc69f98b5b",
      "caseLabel": "T1",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "af47a3ad-4258-4b1e-896b-d7dc69f98b5b",
      "caseLabel": "T2",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "af47a3ad-4258-4b1e-896b-d7dc69f98b5b",
      "caseLabel": "T3",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "d6479c11-a945-4f98-9eb2-d557c5fdcb7d",
      "caseLabel": "T1",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "d6479c11-a945-4f98-9eb2-d557c5fdcb7d",
      "caseLabel": "T2",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "d6479c11-a945-4f98-9eb2-d557c5fdcb7d",
      "caseLabel": "T3",
      "output": "IMPROVED output",
      "truncated": false
    }
  ],
  "tuneArchive": {
    "candidates": [
      {
        "author": null,
        "changes": [],
        "generation": 0,
        "id": "89ae5225-7b7c-495e-bb78-c902707e08fc",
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
        "id": "af47a3ad-4258-4b1e-896b-d7dc69f98b5b",
        "incomplete": false,
        "parent": "89ae5225-7b7c-495e-bb78-c902707e08fc",
        "prompt": "PROMPT improved and concise; handle uncertainty."
      },
      {
        "author": "member4",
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
        "id": "d6479c11-a945-4f98-9eb2-d557c5fdcb7d",
        "incomplete": false,
        "parent": "89ae5225-7b7c-495e-bb78-c902707e08fc",
        "prompt": "PROMPT improved and concise; handle uncertainty."
      },
      {
        "author": "member2",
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
        "id": "715640a8-a728-463c-8a69-67c050771a16",
        "incomplete": false,
        "parent": "89ae5225-7b7c-495e-bb78-c902707e08fc",
        "prompt": "PROMPT improved and concise; handle uncertainty."
      }
    ],
    "champion": "af47a3ad-4258-4b1e-896b-d7dc69f98b5b",
    "champions": [
      "89ae5225-7b7c-495e-bb78-c902707e08fc",
      "af47a3ad-4258-4b1e-896b-d7dc69f98b5b"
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
          }
        ]
      }
    ],
    "finalists": [
      "89ae5225-7b7c-495e-bb78-c902707e08fc",
      "af47a3ad-4258-4b1e-896b-d7dc69f98b5b"
    ],
    "generation": 1,
    "generations": [
      {
        "best": "af47a3ad-4258-4b1e-896b-d7dc69f98b5b",
        "champion": "af47a3ad-4258-4b1e-896b-d7dc69f98b5b",
        "generation": 1,
        "promoted": true,
        "scores": {
          "715640a8-a728-463c-8a69-67c050771a16": 1.0,
          "89ae5225-7b7c-495e-bb78-c902707e08fc": 0.5,
          "af47a3ad-4258-4b1e-896b-d7dc69f98b5b": 1.0,
          "d6479c11-a945-4f98-9eb2-d557c5fdcb7d": 1.0
        }
      }
    ],
    "holdout": {
      "dropped": [],
      "finalists": [
        "89ae5225-7b7c-495e-bb78-c902707e08fc",
        "af47a3ad-4258-4b1e-896b-d7dc69f98b5b"
      ],
      "scores": {
        "89ae5225-7b7c-495e-bb78-c902707e08fc": 0.5,
        "af47a3ad-4258-4b1e-896b-d7dc69f98b5b": 1.0
      },
      "winner": "af47a3ad-4258-4b1e-896b-d7dc69f98b5b"
    },
    "jobs": [],
    "maps": {
      "H1": {
        "A": "89ae5225-7b7c-495e-bb78-c902707e08fc",
        "B": "af47a3ad-4258-4b1e-896b-d7dc69f98b5b"
      },
      "H2": {
        "A": "af47a3ad-4258-4b1e-896b-d7dc69f98b5b",
        "B": "89ae5225-7b7c-495e-bb78-c902707e08fc"
      },
      "H3": {
        "A": "89ae5225-7b7c-495e-bb78-c902707e08fc",
        "B": "af47a3ad-4258-4b1e-896b-d7dc69f98b5b"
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
      },
      "member5": {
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
      "winner": "af47a3ad-4258-4b1e-896b-d7dc69f98b5b"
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
        "member4",
        "member2",
        "member0",
        "member1",
        "member5"
      ],
      "seed": "3c687c08-3f4b-429e-b048-6503e8529352",
      "task": "provide helpful concise answers"
    },
    "sheets": [
      {
        "generation": 0,
        "holdout": false,
        "maps": {
          "T1": {
            "A": "89ae5225-7b7c-495e-bb78-c902707e08fc"
          },
          "T2": {
            "A": "89ae5225-7b7c-495e-bb78-c902707e08fc"
          },
          "T3": {
            "A": "89ae5225-7b7c-495e-bb78-c902707e08fc"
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
            "A": "89ae5225-7b7c-495e-bb78-c902707e08fc",
            "B": "af47a3ad-4258-4b1e-896b-d7dc69f98b5b",
            "C": "715640a8-a728-463c-8a69-67c050771a16",
            "D": "d6479c11-a945-4f98-9eb2-d557c5fdcb7d"
          },
          "T2": {
            "A": "af47a3ad-4258-4b1e-896b-d7dc69f98b5b",
            "B": "715640a8-a728-463c-8a69-67c050771a16",
            "C": "d6479c11-a945-4f98-9eb2-d557c5fdcb7d",
            "D": "89ae5225-7b7c-495e-bb78-c902707e08fc"
          },
          "T3": {
            "A": "715640a8-a728-463c-8a69-67c050771a16",
            "B": "d6479c11-a945-4f98-9eb2-d557c5fdcb7d",
            "C": "89ae5225-7b7c-495e-bb78-c902707e08fc",
            "D": "af47a3ad-4258-4b1e-896b-d7dc69f98b5b"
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
                },
                {
                  "label": "D",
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
                      "score": 4
                    },
                    {
                      "criterion": "Conciseness",
                      "score": 4
                    }
                  ]
                },
                {
                  "label": "D",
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
                },
                {
                  "label": "D",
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
          ]
        }
      },
      {
        "generation": 1,
        "holdout": true,
        "maps": {
          "H1": {
            "A": "89ae5225-7b7c-495e-bb78-c902707e08fc",
            "B": "af47a3ad-4258-4b1e-896b-d7dc69f98b5b"
          },
          "H2": {
            "A": "af47a3ad-4258-4b1e-896b-d7dc69f98b5b",
            "B": "89ae5225-7b7c-495e-bb78-c902707e08fc"
          },
          "H3": {
            "A": "89ae5225-7b7c-495e-bb78-c902707e08fc",
            "B": "af47a3ad-4258-4b1e-896b-d7dc69f98b5b"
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
              "caseLabel": "H2",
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
              "caseLabel": "H3",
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
            }
          ]
        }
      }
    ],
    "skipped": [],
    "skippedMembers": [],
    "skippedSteps": {},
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
        },
        {
          "caseRef": "P6:a",
          "why": "duplicate"
        },
        {
          "caseRef": "P6:b",
          "why": "duplicate"
        }
      ],
      "holdout": [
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
          "label": "H1",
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
          "label": "H2",
          "sourceRef": "P1:b"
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
          "label": "H3",
          "sourceRef": "P2:a"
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
          "label": "T2",
          "sourceRef": "P3:b"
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
          "label": "T3",
          "sourceRef": "P3:a"
        }
      ]
    }
  }
}
```
