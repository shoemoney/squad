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

Generation 1 · perplexity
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

Skipped member @member0 at tune.cases

Skipped work 01a2388b-970a-72f4-8537-b7db4830bc29

## Reusable suite and full archive

The archive includes proposals, the frozen split, every candidate, execution, sheet label map, digest, lineage and skipped work.

```json
{
  "executions": [
    {
      "candidateId": "5687c7ee-ed82-4ab8-b6bc-10586b2f0d70",
      "caseLabel": "H1",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "5687c7ee-ed82-4ab8-b6bc-10586b2f0d70",
      "caseLabel": "H2",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "5687c7ee-ed82-4ab8-b6bc-10586b2f0d70",
      "caseLabel": "H3",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "5687c7ee-ed82-4ab8-b6bc-10586b2f0d70",
      "caseLabel": "T1",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "5687c7ee-ed82-4ab8-b6bc-10586b2f0d70",
      "caseLabel": "T2",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "5687c7ee-ed82-4ab8-b6bc-10586b2f0d70",
      "caseLabel": "T3",
      "output": "BASELINE output",
      "truncated": false
    },
    {
      "candidateId": "887ec666-16b3-47a6-861b-7f3c3db5b798",
      "caseLabel": "H1",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "887ec666-16b3-47a6-861b-7f3c3db5b798",
      "caseLabel": "H2",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "887ec666-16b3-47a6-861b-7f3c3db5b798",
      "caseLabel": "H3",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "887ec666-16b3-47a6-861b-7f3c3db5b798",
      "caseLabel": "T1",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "887ec666-16b3-47a6-861b-7f3c3db5b798",
      "caseLabel": "T2",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "887ec666-16b3-47a6-861b-7f3c3db5b798",
      "caseLabel": "T3",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "cdfd18ec-3b67-4864-a559-3309fb5824ac",
      "caseLabel": "T1",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "cdfd18ec-3b67-4864-a559-3309fb5824ac",
      "caseLabel": "T2",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "cdfd18ec-3b67-4864-a559-3309fb5824ac",
      "caseLabel": "T3",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "f475e1c0-ae5f-495c-9480-fd0f75f996d2",
      "caseLabel": "T1",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "f475e1c0-ae5f-495c-9480-fd0f75f996d2",
      "caseLabel": "T2",
      "output": "IMPROVED output",
      "truncated": false
    },
    {
      "candidateId": "f475e1c0-ae5f-495c-9480-fd0f75f996d2",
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
        "id": "5687c7ee-ed82-4ab8-b6bc-10586b2f0d70",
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
        "id": "887ec666-16b3-47a6-861b-7f3c3db5b798",
        "incomplete": false,
        "parent": "5687c7ee-ed82-4ab8-b6bc-10586b2f0d70",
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
        "id": "f475e1c0-ae5f-495c-9480-fd0f75f996d2",
        "incomplete": false,
        "parent": "5687c7ee-ed82-4ab8-b6bc-10586b2f0d70",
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
        "id": "cdfd18ec-3b67-4864-a559-3309fb5824ac",
        "incomplete": false,
        "parent": "5687c7ee-ed82-4ab8-b6bc-10586b2f0d70",
        "prompt": "PROMPT improved and concise; handle uncertainty."
      }
    ],
    "champion": "887ec666-16b3-47a6-861b-7f3c3db5b798",
    "champions": [
      "5687c7ee-ed82-4ab8-b6bc-10586b2f0d70",
      "887ec666-16b3-47a6-861b-7f3c3db5b798"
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
      "5687c7ee-ed82-4ab8-b6bc-10586b2f0d70",
      "887ec666-16b3-47a6-861b-7f3c3db5b798"
    ],
    "generation": 1,
    "generations": [
      {
        "best": "887ec666-16b3-47a6-861b-7f3c3db5b798",
        "champion": "887ec666-16b3-47a6-861b-7f3c3db5b798",
        "generation": 1,
        "promoted": true,
        "scores": {
          "5687c7ee-ed82-4ab8-b6bc-10586b2f0d70": 0.5,
          "887ec666-16b3-47a6-861b-7f3c3db5b798": 1.0,
          "cdfd18ec-3b67-4864-a559-3309fb5824ac": 1.0,
          "f475e1c0-ae5f-495c-9480-fd0f75f996d2": 1.0
        }
      }
    ],
    "holdout": {
      "dropped": [],
      "finalists": [
        "5687c7ee-ed82-4ab8-b6bc-10586b2f0d70",
        "887ec666-16b3-47a6-861b-7f3c3db5b798"
      ],
      "scores": {
        "5687c7ee-ed82-4ab8-b6bc-10586b2f0d70": 0.5,
        "887ec666-16b3-47a6-861b-7f3c3db5b798": 1.0
      },
      "winner": "887ec666-16b3-47a6-861b-7f3c3db5b798"
    },
    "jobs": [],
    "maps": {
      "H1": {
        "A": "5687c7ee-ed82-4ab8-b6bc-10586b2f0d70",
        "B": "887ec666-16b3-47a6-861b-7f3c3db5b798"
      },
      "H2": {
        "A": "887ec666-16b3-47a6-861b-7f3c3db5b798",
        "B": "5687c7ee-ed82-4ab8-b6bc-10586b2f0d70"
      },
      "H3": {
        "A": "5687c7ee-ed82-4ab8-b6bc-10586b2f0d70",
        "B": "887ec666-16b3-47a6-861b-7f3c3db5b798"
      }
    },
    "proposals": {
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
      "winner": "887ec666-16b3-47a6-861b-7f3c3db5b798"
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
        "member2",
        "member1",
        "member0"
      ],
      "seed": "ae5c7a47-1811-4402-8fbf-f5893066aefb",
      "task": "Summarize a support ticket"
    },
    "sheets": [
      {
        "generation": 0,
        "holdout": false,
        "maps": {
          "T1": {
            "A": "5687c7ee-ed82-4ab8-b6bc-10586b2f0d70"
          },
          "T2": {
            "A": "5687c7ee-ed82-4ab8-b6bc-10586b2f0d70"
          },
          "T3": {
            "A": "5687c7ee-ed82-4ab8-b6bc-10586b2f0d70"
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
            "A": "5687c7ee-ed82-4ab8-b6bc-10586b2f0d70",
            "B": "cdfd18ec-3b67-4864-a559-3309fb5824ac",
            "C": "887ec666-16b3-47a6-861b-7f3c3db5b798",
            "D": "f475e1c0-ae5f-495c-9480-fd0f75f996d2"
          },
          "T2": {
            "A": "cdfd18ec-3b67-4864-a559-3309fb5824ac",
            "B": "887ec666-16b3-47a6-861b-7f3c3db5b798",
            "C": "f475e1c0-ae5f-495c-9480-fd0f75f996d2",
            "D": "5687c7ee-ed82-4ab8-b6bc-10586b2f0d70"
          },
          "T3": {
            "A": "887ec666-16b3-47a6-861b-7f3c3db5b798",
            "B": "f475e1c0-ae5f-495c-9480-fd0f75f996d2",
            "C": "5687c7ee-ed82-4ab8-b6bc-10586b2f0d70",
            "D": "cdfd18ec-3b67-4864-a559-3309fb5824ac"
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
            "A": "5687c7ee-ed82-4ab8-b6bc-10586b2f0d70",
            "B": "887ec666-16b3-47a6-861b-7f3c3db5b798"
          },
          "H2": {
            "A": "887ec666-16b3-47a6-861b-7f3c3db5b798",
            "B": "5687c7ee-ed82-4ab8-b6bc-10586b2f0d70"
          },
          "H3": {
            "A": "5687c7ee-ed82-4ab8-b6bc-10586b2f0d70",
            "B": "887ec666-16b3-47a6-861b-7f3c3db5b798"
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
      "01a2388b-970a-72f4-8537-b7db4830bc29"
    ],
    "skippedMembers": [
      "member0"
    ],
    "skippedSteps": {
      "01a2388b-970a-72f4-8537-b7db4830bc29": [
        "member0",
        "tune.cases"
      ]
    },
    "suite": {
      "dropped": [],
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
              "SECRET_EXPECT concise"
            ],
            "input": "SECRET_EDGE input",
            "kind": "edge",
            "localId": "b",
            "mustNot": []
          },
          "label": "T1",
          "sourceRef": "P2:b"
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
          "sourceRef": "P1:b"
        }
      ]
    }
  }
}
```
