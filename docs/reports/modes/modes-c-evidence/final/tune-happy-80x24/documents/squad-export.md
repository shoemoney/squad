<!-- Squad /export · complete transcript and evidence. For the shareable result, run /save. -->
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
-Answer in one concise sentence
\ No newline at end of file
+PROMPT improved and concise; handle uncertainty.
\ No newline at end of file
```

## Lineage

Generation 0 · original

Generation 1 · member1
- Add precision — Avoid incomplete answers (T1)

## Held-out scores

| Case | Criterion | Original | Winner |
|---|---|---:|---:|
| H1 | Correctness | 2 | 4 |
| H1 | Conciseness | 2 | 4 |
| H2 | Correctness | 2 | 4 |
| H2 | Conciseness | 2 | 4 |
| H3 | Correctness | 2 | 4 |
| H3 | Conciseness | 2 | 4 |

## Train scores (last sheet)

| Case | Criterion | Original | Winner |
|---|---|---:|---:|
| T1 | Correctness | 2 | 4 |
| T1 | Conciseness | 2 | 4 |
| T2 | Correctness | 2 | 4 |
| T2 | Conciseness | 2 | 4 |
| T3 | Correctness | 2 | 4 |
| T3 | Conciseness | 2 | 4 |

## Generations

| Generation | Champion | Best variant | Promoted |
|---|---|---|---|
| 1 | 0.50 | 1.00 | true |

Dropped case P4:a: duplicate

Dropped case P4:b: duplicate

## Reusable suite and full archive

The archive includes proposals, the frozen split, every candidate, execution, sheet label map, digest, lineage and skipped work.

```json
{
  "executions": [
    {
      "candidateId": "272d5942-cdd8-44bd-a32a-7c3766759c66",
      "caseLabel": "T1",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "272d5942-cdd8-44bd-a32a-7c3766759c66",
      "caseLabel": "T2",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "272d5942-cdd8-44bd-a32a-7c3766759c66",
      "caseLabel": "T3",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "8b9ba5ea-182c-46d7-8b92-8636332297b1",
      "caseLabel": "H1",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "8b9ba5ea-182c-46d7-8b92-8636332297b1",
      "caseLabel": "H2",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "8b9ba5ea-182c-46d7-8b92-8636332297b1",
      "caseLabel": "H3",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "8b9ba5ea-182c-46d7-8b92-8636332297b1",
      "caseLabel": "T1",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "8b9ba5ea-182c-46d7-8b92-8636332297b1",
      "caseLabel": "T2",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "8b9ba5ea-182c-46d7-8b92-8636332297b1",
      "caseLabel": "T3",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "8d1a2015-1756-48ef-9fb5-0fff5a2ab26c",
      "caseLabel": "T1",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "8d1a2015-1756-48ef-9fb5-0fff5a2ab26c",
      "caseLabel": "T2",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "8d1a2015-1756-48ef-9fb5-0fff5a2ab26c",
      "caseLabel": "T3",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "d18bb52b-0e63-4724-8616-f8c14e499fed",
      "caseLabel": "H1",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "d18bb52b-0e63-4724-8616-f8c14e499fed",
      "caseLabel": "H2",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "d18bb52b-0e63-4724-8616-f8c14e499fed",
      "caseLabel": "H3",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "d18bb52b-0e63-4724-8616-f8c14e499fed",
      "caseLabel": "T1",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "d18bb52b-0e63-4724-8616-f8c14e499fed",
      "caseLabel": "T2",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "d18bb52b-0e63-4724-8616-f8c14e499fed",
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
        "id": "8b9ba5ea-182c-46d7-8b92-8636332297b1",
        "incomplete": false,
        "parent": null,
        "prompt": "Answer in one concise sentence"
      },
      {
        "author": "member1",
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
        "id": "d18bb52b-0e63-4724-8616-f8c14e499fed",
        "incomplete": false,
        "parent": "8b9ba5ea-182c-46d7-8b92-8636332297b1",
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
        "id": "272d5942-cdd8-44bd-a32a-7c3766759c66",
        "incomplete": false,
        "parent": "8b9ba5ea-182c-46d7-8b92-8636332297b1",
        "prompt": "PROMPT improved and concise; handle uncertainty."
      },
      {
        "author": "perplexity",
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
        "id": "8d1a2015-1756-48ef-9fb5-0fff5a2ab26c",
        "incomplete": false,
        "parent": "8b9ba5ea-182c-46d7-8b92-8636332297b1",
        "prompt": "PROMPT improved and concise; handle uncertainty."
      }
    ],
    "champion": "d18bb52b-0e63-4724-8616-f8c14e499fed",
    "champions": [
      "8b9ba5ea-182c-46d7-8b92-8636332297b1",
      "d18bb52b-0e63-4724-8616-f8c14e499fed"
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
      "8b9ba5ea-182c-46d7-8b92-8636332297b1",
      "d18bb52b-0e63-4724-8616-f8c14e499fed"
    ],
    "generation": 1,
    "generations": [
      {
        "best": "d18bb52b-0e63-4724-8616-f8c14e499fed",
        "champion": "d18bb52b-0e63-4724-8616-f8c14e499fed",
        "generation": 1,
        "promoted": true,
        "scores": {
          "272d5942-cdd8-44bd-a32a-7c3766759c66": 1.0,
          "8b9ba5ea-182c-46d7-8b92-8636332297b1": 0.5,
          "8d1a2015-1756-48ef-9fb5-0fff5a2ab26c": 1.0,
          "d18bb52b-0e63-4724-8616-f8c14e499fed": 1.0
        }
      }
    ],
    "holdout": {
      "dropped": [],
      "finalists": [
        "8b9ba5ea-182c-46d7-8b92-8636332297b1",
        "d18bb52b-0e63-4724-8616-f8c14e499fed"
      ],
      "scores": {
        "8b9ba5ea-182c-46d7-8b92-8636332297b1": 0.5,
        "d18bb52b-0e63-4724-8616-f8c14e499fed": 1.0
      },
      "winner": "d18bb52b-0e63-4724-8616-f8c14e499fed"
    },
    "jobs": [],
    "maps": {
      "H1": {
        "A": "d18bb52b-0e63-4724-8616-f8c14e499fed",
        "B": "8b9ba5ea-182c-46d7-8b92-8636332297b1"
      },
      "H2": {
        "A": "8b9ba5ea-182c-46d7-8b92-8636332297b1",
        "B": "d18bb52b-0e63-4724-8616-f8c14e499fed"
      },
      "H3": {
        "A": "d18bb52b-0e63-4724-8616-f8c14e499fed",
        "B": "8b9ba5ea-182c-46d7-8b92-8636332297b1"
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
      "perplexity": {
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
      "judge",
      "member0",
      "member1",
      "member2",
      "member3",
      "perplexity"
    ],
    "report": {
      "diff": "--- original\n+++ winner\n@@ -1,1 +1,1 @@\n-Answer in one concise sentence\n\\ No newline at end of file\n+PROMPT improved and concise; handle uncertainty.\n\\ No newline at end of file\n",
      "prompt": "PROMPT improved and concise; handle uncertainty.",
      "reason": "tuned",
      "resultLine": "Tuned: 0.50 to 1.00 on held-out cases.",
      "winner": "d18bb52b-0e63-4724-8616-f8c14e499fed"
    },
    "setup": {
      "executor": {
        "effort": "high",
        "model": "fixture/judge"
      },
      "generations": 3,
      "lengthBudget": 155,
      "participants": [
        "member0",
        "member1",
        "member2",
        "perplexity"
      ],
      "prompt": "Answer in one concise sentence",
      "rotation": [
        "member1",
        "member0",
        "perplexity",
        "member2"
      ],
      "seed": "19bdff9f-cdac-4137-93cd-a2280577f51e",
      "task": "Summarize a support ticket"
    },
    "sheets": [
      {
        "generation": 0,
        "holdout": false,
        "maps": {
          "T1": {
            "A": "8b9ba5ea-182c-46d7-8b92-8636332297b1"
          },
          "T2": {
            "A": "8b9ba5ea-182c-46d7-8b92-8636332297b1"
          },
          "T3": {
            "A": "8b9ba5ea-182c-46d7-8b92-8636332297b1"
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
            "A": "272d5942-cdd8-44bd-a32a-7c3766759c66",
            "B": "8b9ba5ea-182c-46d7-8b92-8636332297b1",
            "C": "d18bb52b-0e63-4724-8616-f8c14e499fed",
            "D": "8d1a2015-1756-48ef-9fb5-0fff5a2ab26c"
          },
          "T2": {
            "A": "8b9ba5ea-182c-46d7-8b92-8636332297b1",
            "B": "d18bb52b-0e63-4724-8616-f8c14e499fed",
            "C": "8d1a2015-1756-48ef-9fb5-0fff5a2ab26c",
            "D": "272d5942-cdd8-44bd-a32a-7c3766759c66"
          },
          "T3": {
            "A": "d18bb52b-0e63-4724-8616-f8c14e499fed",
            "B": "8d1a2015-1756-48ef-9fb5-0fff5a2ab26c",
            "C": "272d5942-cdd8-44bd-a32a-7c3766759c66",
            "D": "8b9ba5ea-182c-46d7-8b92-8636332297b1"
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
            }
          ]
        }
      },
      {
        "generation": 1,
        "holdout": true,
        "maps": {
          "H1": {
            "A": "d18bb52b-0e63-4724-8616-f8c14e499fed",
            "B": "8b9ba5ea-182c-46d7-8b92-8636332297b1"
          },
          "H2": {
            "A": "8b9ba5ea-182c-46d7-8b92-8636332297b1",
            "B": "d18bb52b-0e63-4724-8616-f8c14e499fed"
          },
          "H3": {
            "A": "d18bb52b-0e63-4724-8616-f8c14e499fed",
            "B": "8b9ba5ea-182c-46d7-8b92-8636332297b1"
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
              "SECRET_EXPECT concise"
            ],
            "input": "SECRET_EDGE input",
            "kind": "edge",
            "localId": "b",
            "mustNot": []
          },
          "label": "H2",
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
          "label": "H3",
          "sourceRef": "P3:b"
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
          "label": "T3",
          "sourceRef": "P1:a"
        }
      ]
    }
  }
}
```
