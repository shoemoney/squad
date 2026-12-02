<!-- Squad /export · complete transcript and evidence. For the shareable result, run /save. -->
# TUNE

Tuned: 0.50 to 1.00 on held-out cases.

Reason: `tuned`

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
      "candidateId": "8163bfa9-e028-4824-a259-cf3fad1ca861",
      "caseLabel": "H1",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "8163bfa9-e028-4824-a259-cf3fad1ca861",
      "caseLabel": "H2",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "8163bfa9-e028-4824-a259-cf3fad1ca861",
      "caseLabel": "H3",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "8163bfa9-e028-4824-a259-cf3fad1ca861",
      "caseLabel": "T1",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "8163bfa9-e028-4824-a259-cf3fad1ca861",
      "caseLabel": "T2",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "8163bfa9-e028-4824-a259-cf3fad1ca861",
      "caseLabel": "T3",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "9beaa276-6c20-48b2-99ba-280fc8e7bd68",
      "caseLabel": "T1",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "9beaa276-6c20-48b2-99ba-280fc8e7bd68",
      "caseLabel": "T2",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "9beaa276-6c20-48b2-99ba-280fc8e7bd68",
      "caseLabel": "T3",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "c2530c44-e6cf-47a2-bd24-344e4508e47f",
      "caseLabel": "H1",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "c2530c44-e6cf-47a2-bd24-344e4508e47f",
      "caseLabel": "H2",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "c2530c44-e6cf-47a2-bd24-344e4508e47f",
      "caseLabel": "H3",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "c2530c44-e6cf-47a2-bd24-344e4508e47f",
      "caseLabel": "T1",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "c2530c44-e6cf-47a2-bd24-344e4508e47f",
      "caseLabel": "T2",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "c2530c44-e6cf-47a2-bd24-344e4508e47f",
      "caseLabel": "T3",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "cf385709-db6a-4c57-8f57-d832927a405a",
      "caseLabel": "T1",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "cf385709-db6a-4c57-8f57-d832927a405a",
      "caseLabel": "T2",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "cf385709-db6a-4c57-8f57-d832927a405a",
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
        "id": "8163bfa9-e028-4824-a259-cf3fad1ca861",
        "incomplete": false,
        "parent": null,
        "prompt": "Answer in one concise sentence"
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
        "id": "9beaa276-6c20-48b2-99ba-280fc8e7bd68",
        "incomplete": false,
        "parent": "8163bfa9-e028-4824-a259-cf3fad1ca861",
        "prompt": "PROMPT improved and concise; handle uncertainty."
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
        "id": "c2530c44-e6cf-47a2-bd24-344e4508e47f",
        "incomplete": false,
        "parent": "8163bfa9-e028-4824-a259-cf3fad1ca861",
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
        "id": "cf385709-db6a-4c57-8f57-d832927a405a",
        "incomplete": false,
        "parent": "8163bfa9-e028-4824-a259-cf3fad1ca861",
        "prompt": "PROMPT improved and concise; handle uncertainty."
      }
    ],
    "champion": "c2530c44-e6cf-47a2-bd24-344e4508e47f",
    "champions": [
      "8163bfa9-e028-4824-a259-cf3fad1ca861",
      "c2530c44-e6cf-47a2-bd24-344e4508e47f"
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
      "8163bfa9-e028-4824-a259-cf3fad1ca861",
      "c2530c44-e6cf-47a2-bd24-344e4508e47f"
    ],
    "generation": 1,
    "generations": [
      {
        "best": "c2530c44-e6cf-47a2-bd24-344e4508e47f",
        "champion": "c2530c44-e6cf-47a2-bd24-344e4508e47f",
        "generation": 1,
        "promoted": true,
        "scores": {
          "8163bfa9-e028-4824-a259-cf3fad1ca861": 0.5,
          "9beaa276-6c20-48b2-99ba-280fc8e7bd68": 1.0,
          "c2530c44-e6cf-47a2-bd24-344e4508e47f": 1.0,
          "cf385709-db6a-4c57-8f57-d832927a405a": 1.0
        }
      }
    ],
    "holdout": {
      "dropped": [],
      "finalists": [
        "8163bfa9-e028-4824-a259-cf3fad1ca861",
        "c2530c44-e6cf-47a2-bd24-344e4508e47f"
      ],
      "scores": {
        "8163bfa9-e028-4824-a259-cf3fad1ca861": 0.5,
        "c2530c44-e6cf-47a2-bd24-344e4508e47f": 1.0
      },
      "winner": "c2530c44-e6cf-47a2-bd24-344e4508e47f"
    },
    "jobs": [],
    "maps": {
      "H1": {
        "A": "c2530c44-e6cf-47a2-bd24-344e4508e47f",
        "B": "8163bfa9-e028-4824-a259-cf3fad1ca861"
      },
      "H2": {
        "A": "8163bfa9-e028-4824-a259-cf3fad1ca861",
        "B": "c2530c44-e6cf-47a2-bd24-344e4508e47f"
      },
      "H3": {
        "A": "c2530c44-e6cf-47a2-bd24-344e4508e47f",
        "B": "8163bfa9-e028-4824-a259-cf3fad1ca861"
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
      "winner": "c2530c44-e6cf-47a2-bd24-344e4508e47f"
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
        "member0",
        "member1",
        "perplexity",
        "member2"
      ],
      "seed": "ddc32730-7d6d-4a73-83a0-9820d37e9b58",
      "task": "Summarize a support ticket"
    },
    "sheets": [
      {
        "generation": 0,
        "holdout": false,
        "maps": {
          "T1": {
            "A": "8163bfa9-e028-4824-a259-cf3fad1ca861"
          },
          "T2": {
            "A": "8163bfa9-e028-4824-a259-cf3fad1ca861"
          },
          "T3": {
            "A": "8163bfa9-e028-4824-a259-cf3fad1ca861"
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
            "A": "9beaa276-6c20-48b2-99ba-280fc8e7bd68",
            "B": "c2530c44-e6cf-47a2-bd24-344e4508e47f",
            "C": "cf385709-db6a-4c57-8f57-d832927a405a",
            "D": "8163bfa9-e028-4824-a259-cf3fad1ca861"
          },
          "T2": {
            "A": "c2530c44-e6cf-47a2-bd24-344e4508e47f",
            "B": "cf385709-db6a-4c57-8f57-d832927a405a",
            "C": "8163bfa9-e028-4824-a259-cf3fad1ca861",
            "D": "9beaa276-6c20-48b2-99ba-280fc8e7bd68"
          },
          "T3": {
            "A": "cf385709-db6a-4c57-8f57-d832927a405a",
            "B": "8163bfa9-e028-4824-a259-cf3fad1ca861",
            "C": "9beaa276-6c20-48b2-99ba-280fc8e7bd68",
            "D": "c2530c44-e6cf-47a2-bd24-344e4508e47f"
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
            }
          ]
        }
      },
      {
        "generation": 1,
        "holdout": true,
        "maps": {
          "H1": {
            "A": "c2530c44-e6cf-47a2-bd24-344e4508e47f",
            "B": "8163bfa9-e028-4824-a259-cf3fad1ca861"
          },
          "H2": {
            "A": "8163bfa9-e028-4824-a259-cf3fad1ca861",
            "B": "c2530c44-e6cf-47a2-bd24-344e4508e47f"
          },
          "H3": {
            "A": "c2530c44-e6cf-47a2-bd24-344e4508e47f",
            "B": "8163bfa9-e028-4824-a259-cf3fad1ca861"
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
              "SECRET_EXPECT concise"
            ],
            "input": "SECRET_EDGE input",
            "kind": "edge",
            "localId": "b",
            "mustNot": []
          },
          "label": "H1",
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
              "SECRET_EXPECT useful answer"
            ],
            "input": "SECRET_CASE one two three four five six seven",
            "kind": "typical",
            "localId": "a",
            "mustNot": [
              "SECRET_FORBIDDEN fabrication"
            ]
          },
          "label": "T2",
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
          "label": "T3",
          "sourceRef": "P2:b"
        }
      ]
    }
  }
}
```
