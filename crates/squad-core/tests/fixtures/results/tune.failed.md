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

Generation 0 · original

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

Skipped member @member5 at tune.cases, tune.mutate



## Reusable suite and full archive

The archive includes proposals, the frozen split, every candidate, execution, sheet label map, digest, lineage and skipped work.


## Run details

> Squad /export · complete transcript and evidence. For the shareable result, run /save.
Skipped work 01a2396c-afce-740a-9fbe-fa25a59230e6
Skipped work 01a2396c-b0fa-7059-92cb-c0db71987a30
```json
{
  "executions": [
    {
      "candidateId": "3dd20407-4311-4dcf-98d1-c70d4c21ac98",
      "caseLabel": "T1",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "3dd20407-4311-4dcf-98d1-c70d4c21ac98",
      "caseLabel": "T2",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "3dd20407-4311-4dcf-98d1-c70d4c21ac98",
      "caseLabel": "T3",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "5b127a65-585f-4205-82bf-78fd0a1c9527",
      "caseLabel": "H1",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "5b127a65-585f-4205-82bf-78fd0a1c9527",
      "caseLabel": "H2",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "5b127a65-585f-4205-82bf-78fd0a1c9527",
      "caseLabel": "H3",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "5b127a65-585f-4205-82bf-78fd0a1c9527",
      "caseLabel": "T1",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "5b127a65-585f-4205-82bf-78fd0a1c9527",
      "caseLabel": "T2",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "5b127a65-585f-4205-82bf-78fd0a1c9527",
      "caseLabel": "T3",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "60e369c9-3b2a-4590-a7f8-add08541b5d9",
      "caseLabel": "H1",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "60e369c9-3b2a-4590-a7f8-add08541b5d9",
      "caseLabel": "H2",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "60e369c9-3b2a-4590-a7f8-add08541b5d9",
      "caseLabel": "H3",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "60e369c9-3b2a-4590-a7f8-add08541b5d9",
      "caseLabel": "T1",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "60e369c9-3b2a-4590-a7f8-add08541b5d9",
      "caseLabel": "T2",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "60e369c9-3b2a-4590-a7f8-add08541b5d9",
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
        "id": "60e369c9-3b2a-4590-a7f8-add08541b5d9",
        "incomplete": false,
        "parent": null,
        "prompt": "PROMPT answer clearly"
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
        "id": "3dd20407-4311-4dcf-98d1-c70d4c21ac98",
        "incomplete": false,
        "parent": "60e369c9-3b2a-4590-a7f8-add08541b5d9",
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
        "id": "5b127a65-585f-4205-82bf-78fd0a1c9527",
        "incomplete": false,
        "parent": "60e369c9-3b2a-4590-a7f8-add08541b5d9",
        "prompt": "PROMPT improved and concise; handle uncertainty."
      }
    ],
    "champion": "5b127a65-585f-4205-82bf-78fd0a1c9527",
    "champions": [
      "60e369c9-3b2a-4590-a7f8-add08541b5d9",
      "5b127a65-585f-4205-82bf-78fd0a1c9527"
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
      "60e369c9-3b2a-4590-a7f8-add08541b5d9",
      "5b127a65-585f-4205-82bf-78fd0a1c9527"
    ],
    "generation": 1,
    "generations": [
      {
        "best": "5b127a65-585f-4205-82bf-78fd0a1c9527",
        "champion": "5b127a65-585f-4205-82bf-78fd0a1c9527",
        "generation": 1,
        "promoted": true,
        "scores": {
          "3dd20407-4311-4dcf-98d1-c70d4c21ac98": 1.0,
          "5b127a65-585f-4205-82bf-78fd0a1c9527": 1.0,
          "60e369c9-3b2a-4590-a7f8-add08541b5d9": 0.5
        }
      }
    ],
    "holdout": {
      "dropped": [],
      "finalists": [
        "60e369c9-3b2a-4590-a7f8-add08541b5d9",
        "5b127a65-585f-4205-82bf-78fd0a1c9527"
      ],
      "scores": {
        "5b127a65-585f-4205-82bf-78fd0a1c9527": 1.0,
        "60e369c9-3b2a-4590-a7f8-add08541b5d9": 0.5
      },
      "winner": "5b127a65-585f-4205-82bf-78fd0a1c9527"
    },
    "jobs": [],
    "maps": {
      "H1": {
        "A": "60e369c9-3b2a-4590-a7f8-add08541b5d9",
        "B": "5b127a65-585f-4205-82bf-78fd0a1c9527"
      },
      "H2": {
        "A": "5b127a65-585f-4205-82bf-78fd0a1c9527",
        "B": "60e369c9-3b2a-4590-a7f8-add08541b5d9"
      },
      "H3": {
        "A": "60e369c9-3b2a-4590-a7f8-add08541b5d9",
        "B": "5b127a65-585f-4205-82bf-78fd0a1c9527"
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
      "winner": "5b127a65-585f-4205-82bf-78fd0a1c9527"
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
        "member2",
        "member0",
        "member5",
        "member3",
        "member4",
        "member1"
      ],
      "seed": "781a77fb-9c56-4860-b994-dec51b4670a4",
      "task": "provide helpful concise answers"
    },
    "sheets": [
      {
        "generation": 0,
        "holdout": false,
        "maps": {
          "T1": {
            "A": "60e369c9-3b2a-4590-a7f8-add08541b5d9"
          },
          "T2": {
            "A": "60e369c9-3b2a-4590-a7f8-add08541b5d9"
          },
          "T3": {
            "A": "60e369c9-3b2a-4590-a7f8-add08541b5d9"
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
            "A": "60e369c9-3b2a-4590-a7f8-add08541b5d9",
            "B": "3dd20407-4311-4dcf-98d1-c70d4c21ac98",
            "C": "5b127a65-585f-4205-82bf-78fd0a1c9527"
          },
          "T2": {
            "A": "3dd20407-4311-4dcf-98d1-c70d4c21ac98",
            "B": "5b127a65-585f-4205-82bf-78fd0a1c9527",
            "C": "60e369c9-3b2a-4590-a7f8-add08541b5d9"
          },
          "T3": {
            "A": "5b127a65-585f-4205-82bf-78fd0a1c9527",
            "B": "60e369c9-3b2a-4590-a7f8-add08541b5d9",
            "C": "3dd20407-4311-4dcf-98d1-c70d4c21ac98"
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
            "A": "60e369c9-3b2a-4590-a7f8-add08541b5d9",
            "B": "5b127a65-585f-4205-82bf-78fd0a1c9527"
          },
          "H2": {
            "A": "5b127a65-585f-4205-82bf-78fd0a1c9527",
            "B": "60e369c9-3b2a-4590-a7f8-add08541b5d9"
          },
          "H3": {
            "A": "60e369c9-3b2a-4590-a7f8-add08541b5d9",
            "B": "5b127a65-585f-4205-82bf-78fd0a1c9527"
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
    "skipped": [
      "01a2396c-afce-740a-9fbe-fa25a59230e6",
      "01a2396c-b0fa-7059-92cb-c0db71987a30"
    ],
    "skippedMembers": [
      "member5"
    ],
    "skippedSteps": {
      "01a2396c-afce-740a-9fbe-fa25a59230e6": [
        "member5",
        "tune.cases"
      ],
      "01a2396c-b0fa-7059-92cb-c0db71987a30": [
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
          "label": "T3",
          "sourceRef": "P1:b"
        }
      ]
    }
  }
}
```
### Call failure details · member5

Code: PROVIDER_ERROR; status: 503
