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
      "candidateId": "010c7adb-3b32-496e-91d8-5afcf66c0b16",
      "caseLabel": "H1",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "010c7adb-3b32-496e-91d8-5afcf66c0b16",
      "caseLabel": "H2",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "010c7adb-3b32-496e-91d8-5afcf66c0b16",
      "caseLabel": "H3",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "010c7adb-3b32-496e-91d8-5afcf66c0b16",
      "caseLabel": "T1",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "010c7adb-3b32-496e-91d8-5afcf66c0b16",
      "caseLabel": "T2",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "010c7adb-3b32-496e-91d8-5afcf66c0b16",
      "caseLabel": "T3",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "46f0de17-9277-4a74-b10c-247f239434b4",
      "caseLabel": "T1",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "46f0de17-9277-4a74-b10c-247f239434b4",
      "caseLabel": "T2",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "46f0de17-9277-4a74-b10c-247f239434b4",
      "caseLabel": "T3",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "76127d24-9b13-4802-9a77-2298cde15b95",
      "caseLabel": "H1",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "76127d24-9b13-4802-9a77-2298cde15b95",
      "caseLabel": "H2",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "76127d24-9b13-4802-9a77-2298cde15b95",
      "caseLabel": "H3",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "76127d24-9b13-4802-9a77-2298cde15b95",
      "caseLabel": "T1",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "76127d24-9b13-4802-9a77-2298cde15b95",
      "caseLabel": "T2",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "76127d24-9b13-4802-9a77-2298cde15b95",
      "caseLabel": "T3",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "ec668d12-b17b-4b9b-85c6-6fc29704b8a8",
      "caseLabel": "T1",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "ec668d12-b17b-4b9b-85c6-6fc29704b8a8",
      "caseLabel": "T2",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "ec668d12-b17b-4b9b-85c6-6fc29704b8a8",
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
        "id": "76127d24-9b13-4802-9a77-2298cde15b95",
        "incomplete": false,
        "parent": null,
        "prompt": "Answer in one concise sentence"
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
        "id": "46f0de17-9277-4a74-b10c-247f239434b4",
        "incomplete": false,
        "parent": "76127d24-9b13-4802-9a77-2298cde15b95",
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
        "id": "010c7adb-3b32-496e-91d8-5afcf66c0b16",
        "incomplete": false,
        "parent": "76127d24-9b13-4802-9a77-2298cde15b95",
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
        "id": "ec668d12-b17b-4b9b-85c6-6fc29704b8a8",
        "incomplete": false,
        "parent": "76127d24-9b13-4802-9a77-2298cde15b95",
        "prompt": "PROMPT improved and concise; handle uncertainty."
      }
    ],
    "champion": "010c7adb-3b32-496e-91d8-5afcf66c0b16",
    "champions": [
      "76127d24-9b13-4802-9a77-2298cde15b95",
      "010c7adb-3b32-496e-91d8-5afcf66c0b16"
    ],
    "digests": [
      {
        "cases": [
          {
            "caseLabel": "T1",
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
      "76127d24-9b13-4802-9a77-2298cde15b95",
      "010c7adb-3b32-496e-91d8-5afcf66c0b16"
    ],
    "generation": 1,
    "generations": [
      {
        "best": "010c7adb-3b32-496e-91d8-5afcf66c0b16",
        "champion": "010c7adb-3b32-496e-91d8-5afcf66c0b16",
        "generation": 1,
        "promoted": true,
        "scores": {
          "010c7adb-3b32-496e-91d8-5afcf66c0b16": 1.0,
          "46f0de17-9277-4a74-b10c-247f239434b4": 1.0,
          "76127d24-9b13-4802-9a77-2298cde15b95": 0.5,
          "ec668d12-b17b-4b9b-85c6-6fc29704b8a8": 1.0
        }
      }
    ],
    "holdout": {
      "dropped": [],
      "finalists": [
        "76127d24-9b13-4802-9a77-2298cde15b95",
        "010c7adb-3b32-496e-91d8-5afcf66c0b16"
      ],
      "scores": {
        "010c7adb-3b32-496e-91d8-5afcf66c0b16": 1.0,
        "76127d24-9b13-4802-9a77-2298cde15b95": 0.5
      },
      "winner": "010c7adb-3b32-496e-91d8-5afcf66c0b16"
    },
    "jobs": [],
    "maps": {
      "H1": {
        "A": "76127d24-9b13-4802-9a77-2298cde15b95",
        "B": "010c7adb-3b32-496e-91d8-5afcf66c0b16"
      },
      "H2": {
        "A": "010c7adb-3b32-496e-91d8-5afcf66c0b16",
        "B": "76127d24-9b13-4802-9a77-2298cde15b95"
      },
      "H3": {
        "A": "76127d24-9b13-4802-9a77-2298cde15b95",
        "B": "010c7adb-3b32-496e-91d8-5afcf66c0b16"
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
      "winner": "010c7adb-3b32-496e-91d8-5afcf66c0b16"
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
        "perplexity",
        "member1",
        "member0",
        "member2"
      ],
      "seed": "baa63a97-12c2-4ce5-b48e-3c54458d6a49",
      "task": "Summarize a support ticket"
    },
    "sheets": [
      {
        "generation": 0,
        "holdout": false,
        "maps": {
          "T1": {
            "A": "76127d24-9b13-4802-9a77-2298cde15b95"
          },
          "T2": {
            "A": "76127d24-9b13-4802-9a77-2298cde15b95"
          },
          "T3": {
            "A": "76127d24-9b13-4802-9a77-2298cde15b95"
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
            "A": "010c7adb-3b32-496e-91d8-5afcf66c0b16",
            "B": "76127d24-9b13-4802-9a77-2298cde15b95",
            "C": "ec668d12-b17b-4b9b-85c6-6fc29704b8a8",
            "D": "46f0de17-9277-4a74-b10c-247f239434b4"
          },
          "T2": {
            "A": "76127d24-9b13-4802-9a77-2298cde15b95",
            "B": "ec668d12-b17b-4b9b-85c6-6fc29704b8a8",
            "C": "46f0de17-9277-4a74-b10c-247f239434b4",
            "D": "010c7adb-3b32-496e-91d8-5afcf66c0b16"
          },
          "T3": {
            "A": "ec668d12-b17b-4b9b-85c6-6fc29704b8a8",
            "B": "46f0de17-9277-4a74-b10c-247f239434b4",
            "C": "010c7adb-3b32-496e-91d8-5afcf66c0b16",
            "D": "76127d24-9b13-4802-9a77-2298cde15b95"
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
            "A": "76127d24-9b13-4802-9a77-2298cde15b95",
            "B": "010c7adb-3b32-496e-91d8-5afcf66c0b16"
          },
          "H2": {
            "A": "010c7adb-3b32-496e-91d8-5afcf66c0b16",
            "B": "76127d24-9b13-4802-9a77-2298cde15b95"
          },
          "H3": {
            "A": "76127d24-9b13-4802-9a77-2298cde15b95",
            "B": "010c7adb-3b32-496e-91d8-5afcf66c0b16"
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
          "label": "H2",
          "sourceRef": "P1:a"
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
              "SECRET_EXPECT concise"
            ],
            "input": "SECRET_EDGE input",
            "kind": "edge",
            "localId": "b",
            "mustNot": []
          },
          "label": "T1",
          "sourceRef": "P3:b"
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
