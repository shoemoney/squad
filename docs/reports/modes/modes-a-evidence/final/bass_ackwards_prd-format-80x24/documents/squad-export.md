<!-- Squad /export · complete transcript and evidence. For the shareable result, run /save. -->
PRD saved to /tmp/modes-a-reviewed/bass_ackwards_prd-format-80x24/data/sessions/01a23809-78c3-77e7-8cea-1f63d48867a2/exports/status-page-01a23809-863a-76dc-9aad-b82610513513-prd.md

# Status page

## Overview
A hosted public page with alerts.

## Requirements
- Public page is reachable
- Outage alerts reach operators
- History persists after restart

## Definition of done
- D1 — Public page is reachable (verified by: HTTP request; support: 3)
- D2 — Outage alerts reach operators (verified by: Simulated outage; support: 3)
- D3 — History persists after restart (verified by: Restart test; support: 3)

## Dependency order
**Critical path:** M1.P1.L1 → M2.P1.L1
**Can run in parallel:** level 1: M1.P1.L1 · level 2: M2.P1.L1

## Milestones

### M1 — Foundation
**Goal:** Serve status
**Serves:** D1

#### Phase M1.P1 — Build
- [ ] M1.P1.L1 — Deploy the public status page (owner: Developer; needs: Host available; after: ; done: D1; risk: Host outage)

### M2 — Alerts
**Goal:** Notify operators
**Serves:** D2

#### Phase M2.P1 — Notify
- [ ] M2.P1.L1 — Deliver outage alerts (owner: Operator; needs: Page available; after: M1.P1.L1; done: D2; risk: Delivery failure)

## Open questions

Checks have findings; see Appendix → Checks.

## Appendix

### Single-source done items

### Checks
- Every line maps to DoD: true
- Every DoD item served: false
- No missing dependency: true
- No dependency cycle: true
- Uncovered DoD: D3

### Provenance

- Foundation: perplexity — From member tree
- Alerts: perplexity — From member tree

### Changes after review


### Last must-haves


### Skipped members

- member0 at DEFINING_DONE
- member0 at BUILDING_TREES
- member0 at REVIEWING
- member0 at MUST_HAVES

## Full contest record

### bass_ackwards_prd.setup

```json
{
  "endResult": "The public status page is deployed with outage alerts and persistent history.",
  "today": null
}
```

### bass_ackwards_prd.done

```json
{
  "items": [
    {
      "localId": "a",
      "test": "Public page is reachable",
      "verifiedBy": "HTTP request"
    },
    {
      "localId": "b",
      "test": "Outage alerts reach operators",
      "verifiedBy": "Simulated outage"
    },
    {
      "localId": "c",
      "test": "History persists after restart",
      "verifiedBy": "Restart test"
    }
  ]
}
```

### bass_ackwards_prd.done

```json
{
  "items": [
    {
      "localId": "a",
      "test": "Public page is reachable",
      "verifiedBy": "HTTP request"
    },
    {
      "localId": "b",
      "test": "Outage alerts reach operators",
      "verifiedBy": "Simulated outage"
    },
    {
      "localId": "c",
      "test": "History persists after restart",
      "verifiedBy": "Restart test"
    }
  ]
}
```

### bass_ackwards_prd.done

```json
{
  "items": [
    {
      "localId": "a",
      "test": "Public page is reachable",
      "verifiedBy": "HTTP request"
    },
    {
      "localId": "b",
      "test": "Outage alerts reach operators",
      "verifiedBy": "Simulated outage"
    },
    {
      "localId": "c",
      "test": "History persists after restart",
      "verifiedBy": "Restart test"
    }
  ]
}
```

### bass_ackwards_prd.freeze

```json
{
  "groups": [
    {
      "sourceRefs": [
        "A1:a",
        "A2:a",
        "A3:a"
      ],
      "text": "Public page is reachable"
    },
    {
      "sourceRefs": [
        "A1:b",
        "A2:b",
        "A3:b"
      ],
      "text": "Outage alerts reach operators"
    },
    {
      "sourceRefs": [
        "A1:c",
        "A2:c",
        "A3:c"
      ],
      "text": "History persists after restart"
    }
  ]
}
```

### bass_ackwards_prd.definition

```json
{
  "items": [
    {
      "id": "D1",
      "sourceRefs": [
        "A1:a",
        "A2:a",
        "A3:a"
      ],
      "support": 3,
      "test": "Public page is reachable",
      "verifiedBy": "HTTP request"
    },
    {
      "id": "D2",
      "sourceRefs": [
        "A1:b",
        "A2:b",
        "A3:b"
      ],
      "support": 3,
      "test": "Outage alerts reach operators",
      "verifiedBy": "Simulated outage"
    },
    {
      "id": "D3",
      "sourceRefs": [
        "A1:c",
        "A2:c",
        "A3:c"
      ],
      "support": 3,
      "test": "History persists after restart",
      "verifiedBy": "Restart test"
    }
  ],
  "singleSource": []
}
```

### bass_ackwards_prd.tree

```json
{
  "gapNote": null,
  "nodes": [
    {
      "deliverable": "Public page",
      "nodeId": "n1",
      "ownerRole": "Developer",
      "parent": null,
      "precondition": "Page available",
      "risk": "Host unavailable",
      "serves": [
        "D1"
      ]
    },
    {
      "deliverable": "Container deployment",
      "nodeId": "n2",
      "ownerRole": "Operator",
      "parent": "n1",
      "precondition": "Host prepared",
      "risk": "Bad configuration",
      "serves": [
        "D1"
      ]
    },
    {
      "deliverable": "Source control",
      "nodeId": "n3",
      "ownerRole": "Developer",
      "parent": "n2",
      "precondition": "Repository created",
      "risk": "Missing access",
      "serves": [
        "D2"
      ]
    }
  ],
  "reachesToday": true,
  "todayAssumptions": []
}
```

### bass_ackwards_prd.tree

```json
{
  "gapNote": null,
  "nodes": [
    {
      "deliverable": "Public page",
      "nodeId": "n1",
      "ownerRole": "Developer",
      "parent": null,
      "precondition": "Page available",
      "risk": "Host unavailable",
      "serves": [
        "D1"
      ]
    },
    {
      "deliverable": "Container deployment",
      "nodeId": "n2",
      "ownerRole": "Operator",
      "parent": "n1",
      "precondition": "Host prepared",
      "risk": "Bad configuration",
      "serves": [
        "D1"
      ]
    },
    {
      "deliverable": "Source control",
      "nodeId": "n3",
      "ownerRole": "Developer",
      "parent": "n2",
      "precondition": "Repository created",
      "risk": "Missing access",
      "serves": [
        "D2"
      ]
    }
  ],
  "reachesToday": true,
  "todayAssumptions": []
}
```

### bass_ackwards_prd.tree

```json
{
  "gapNote": null,
  "nodes": [
    {
      "deliverable": "Public page",
      "nodeId": "n1",
      "ownerRole": "Developer",
      "parent": null,
      "precondition": "Page available",
      "risk": "Host unavailable",
      "serves": [
        "D1"
      ]
    },
    {
      "deliverable": "Container deployment",
      "nodeId": "n2",
      "ownerRole": "Operator",
      "parent": "n1",
      "precondition": "Host prepared",
      "risk": "Bad configuration",
      "serves": [
        "D1"
      ]
    },
    {
      "deliverable": "Source control",
      "nodeId": "n3",
      "ownerRole": "Developer",
      "parent": "n2",
      "precondition": "Repository created",
      "risk": "Missing access",
      "serves": [
        "D2"
      ]
    }
  ],
  "reachesToday": true,
  "todayAssumptions": []
}
```

### bass_ackwards_prd.merge

```json
{
  "milestones": [
    {
      "goal": "Serve status",
      "key": null,
      "localId": "m1",
      "phases": [
        {
          "key": null,
          "lineItems": [
            {
              "dependsOn": [],
              "key": null,
              "localId": "l1",
              "ownerRole": "Developer",
              "precondition": "Host available",
              "risk": "Host outage",
              "serves": [
                "D1"
              ],
              "sources": [
                "T1:n1"
              ],
              "text": "Deploy the public status page"
            }
          ],
          "localId": "p1",
          "title": "Build"
        }
      ],
      "provenance": {
        "note": "From member tree",
        "sourceLabels": [
          "T1"
        ]
      },
      "title": "Foundation"
    },
    {
      "goal": "Notify operators",
      "key": null,
      "localId": "m2",
      "phases": [
        {
          "key": null,
          "lineItems": [
            {
              "dependsOn": [
                "l1"
              ],
              "key": null,
              "localId": "l2",
              "ownerRole": "Operator",
              "precondition": "Page available",
              "risk": "Delivery failure",
              "serves": [
                "D2"
              ],
              "sources": [
                "T1:n2"
              ],
              "text": "Deliver outage alerts"
            }
          ],
          "localId": "p2",
          "title": "Notify"
        }
      ],
      "provenance": {
        "note": "From member tree",
        "sourceLabels": [
          "T1"
        ]
      },
      "title": "Alerts"
    }
  ],
  "openQuestions": [],
  "overview": "A hosted public page with alerts.",
  "overviewProvenance": {
    "note": "Shared plan",
    "sourceLabels": [
      "T1"
    ]
  },
  "title": "Status page"
}
```

### bass_ackwards_prd.version

```json
{
  "milestones": [
    {
      "goal": "Serve status",
      "key": "K1",
      "localId": "m1",
      "phases": [
        {
          "key": "K2",
          "lineItems": [
            {
              "dependsOn": [],
              "key": "K3",
              "localId": "l1",
              "ownerRole": "Developer",
              "precondition": "Host available",
              "risk": "Host outage",
              "serves": [
                "D1"
              ],
              "sources": [
                "T1:n1"
              ],
              "text": "Deploy the public status page"
            }
          ],
          "localId": "p1",
          "title": "Build"
        }
      ],
      "provenance": {
        "note": "From member tree",
        "sourceLabels": [
          "T1"
        ]
      },
      "title": "Foundation"
    },
    {
      "goal": "Notify operators",
      "key": "K4",
      "localId": "m2",
      "phases": [
        {
          "key": "K5",
          "lineItems": [
            {
              "dependsOn": [
                "K3"
              ],
              "key": "K6",
              "localId": "l2",
              "ownerRole": "Operator",
              "precondition": "Page available",
              "risk": "Delivery failure",
              "serves": [
                "D2"
              ],
              "sources": [
                "T1:n2"
              ],
              "text": "Deliver outage alerts"
            }
          ],
          "localId": "p2",
          "title": "Notify"
        }
      ],
      "provenance": {
        "note": "From member tree",
        "sourceLabels": [
          "T1"
        ]
      },
      "title": "Alerts"
    }
  ],
  "openQuestions": [],
  "overview": "A hosted public page with alerts.",
  "overviewProvenance": {
    "note": "Shared plan",
    "sourceLabels": [
      "T1"
    ]
  },
  "title": "Status page"
}
```

### bass_ackwards_prd.review

```json
{
  "build": null,
  "comments": [
    {
      "comment": "Clarify verification",
      "localId": "c",
      "proposed": null,
      "quote": "Deploy the public status page"
    },
    {
      "comment": "Dropped",
      "localId": "bad",
      "proposed": null,
      "quote": "This quote does not exist anywhere"
    }
  ]
}
```

### bass_ackwards_prd.review

```json
{
  "build": "Build the status page and alerts.",
  "comments": [
    {
      "comment": "Clarify verification",
      "localId": "c",
      "proposed": null,
      "quote": "Deploy the public status page"
    },
    {
      "comment": "Dropped",
      "localId": "bad",
      "proposed": null,
      "quote": "This quote does not exist anywhere"
    }
  ]
}
```

### bass_ackwards_prd.review

```json
{
  "build": null,
  "comments": [
    {
      "comment": "Clarify verification",
      "localId": "c",
      "proposed": null,
      "quote": "Deploy the public status page"
    },
    {
      "comment": "Dropped",
      "localId": "bad",
      "proposed": null,
      "quote": "This quote does not exist anywhere"
    }
  ]
}
```

### bass_ackwards_prd.revise

```json
{
  "decisions": [
    {
      "appliedTo": [],
      "reason": "Already covered",
      "ref": "R1:c",
      "removes": [],
      "verdict": "reject"
    },
    {
      "appliedTo": [],
      "reason": "Already covered",
      "ref": "R2:c",
      "removes": [],
      "verdict": "reject"
    },
    {
      "appliedTo": [],
      "reason": "Already covered",
      "ref": "R3:c",
      "removes": [],
      "verdict": "reject"
    }
  ],
  "edits": []
}
```

### bass_ackwards_prd.version

```json
{
  "milestones": [
    {
      "goal": "Serve status",
      "key": "K1",
      "localId": "m1",
      "phases": [
        {
          "key": "K2",
          "lineItems": [
            {
              "dependsOn": [],
              "key": "K3",
              "localId": "l1",
              "ownerRole": "Developer",
              "precondition": "Host available",
              "risk": "Host outage",
              "serves": [
                "D1"
              ],
              "sources": [
                "T1:n1"
              ],
              "text": "Deploy the public status page"
            }
          ],
          "localId": "p1",
          "title": "Build"
        }
      ],
      "provenance": {
        "note": "From member tree",
        "sourceLabels": [
          "T1"
        ]
      },
      "title": "Foundation"
    },
    {
      "goal": "Notify operators",
      "key": "K4",
      "localId": "m2",
      "phases": [
        {
          "key": "K5",
          "lineItems": [
            {
              "dependsOn": [
                "K3"
              ],
              "key": "K6",
              "localId": "l2",
              "ownerRole": "Operator",
              "precondition": "Page available",
              "risk": "Delivery failure",
              "serves": [
                "D2"
              ],
              "sources": [
                "T1:n2"
              ],
              "text": "Deliver outage alerts"
            }
          ],
          "localId": "p2",
          "title": "Notify"
        }
      ],
      "provenance": {
        "note": "From member tree",
        "sourceLabels": [
          "T1"
        ]
      },
      "title": "Alerts"
    }
  ],
  "openQuestions": [],
  "overview": "A hosted public page with alerts.",
  "overviewProvenance": {
    "note": "Shared plan",
    "sourceLabels": [
      "T1"
    ]
  },
  "title": "Status page"
}
```

### bass_ackwards_prd.must_have

```json
{
  "additions": [
    {
      "dependsOn": [],
      "localId": "a",
      "ownerRole": "Operator",
      "risk": "Missing documentation",
      "serves": [
        "D1"
      ],
      "text": "Add operations guide",
      "under": "K1",
      "why": "Make operations repeatable"
    }
  ]
}
```

### bass_ackwards_prd.must_have

```json
{
  "additions": [
    {
      "dependsOn": [],
      "localId": "a",
      "ownerRole": "Operator",
      "risk": "Missing documentation",
      "serves": [
        "D1"
      ],
      "text": "Add operations guide",
      "under": "K1",
      "why": "Make operations repeatable"
    }
  ]
}
```

### bass_ackwards_prd.must_have

```json
{
  "additions": [
    {
      "dependsOn": [],
      "localId": "a",
      "ownerRole": "Operator",
      "risk": "Missing documentation",
      "serves": [
        "D1"
      ],
      "text": "Add operations guide",
      "under": "K1",
      "why": "Make operations repeatable"
    }
  ]
}
```

### bass_ackwards_prd.finalize

```json
{
  "decisions": [
    {
      "appliedTo": [],
      "reason": "Already covered",
      "ref": "H1:a",
      "removes": [],
      "verdict": "reject"
    },
    {
      "appliedTo": [],
      "reason": "Already covered",
      "ref": "H2:a",
      "removes": [],
      "verdict": "reject"
    },
    {
      "appliedTo": [],
      "reason": "Already covered",
      "ref": "H3:a",
      "removes": [],
      "verdict": "reject"
    }
  ],
  "edits": []
}
```

### bass_ackwards_prd.version

```json
{
  "milestones": [
    {
      "goal": "Serve status",
      "key": "K1",
      "localId": "m1",
      "phases": [
        {
          "key": "K2",
          "lineItems": [
            {
              "dependsOn": [],
              "key": "K3",
              "localId": "l1",
              "ownerRole": "Developer",
              "precondition": "Host available",
              "risk": "Host outage",
              "serves": [
                "D1"
              ],
              "sources": [
                "T1:n1"
              ],
              "text": "Deploy the public status page"
            }
          ],
          "localId": "p1",
          "title": "Build"
        }
      ],
      "provenance": {
        "note": "From member tree",
        "sourceLabels": [
          "T1"
        ]
      },
      "title": "Foundation"
    },
    {
      "goal": "Notify operators",
      "key": "K4",
      "localId": "m2",
      "phases": [
        {
          "key": "K5",
          "lineItems": [
            {
              "dependsOn": [
                "K3"
              ],
              "key": "K6",
              "localId": "l2",
              "ownerRole": "Operator",
              "precondition": "Page available",
              "risk": "Delivery failure",
              "serves": [
                "D2"
              ],
              "sources": [
                "T1:n2"
              ],
              "text": "Deliver outage alerts"
            }
          ],
          "localId": "p2",
          "title": "Notify"
        }
      ],
      "provenance": {
        "note": "From member tree",
        "sourceLabels": [
          "T1"
        ]
      },
      "title": "Alerts"
    }
  ],
  "openQuestions": [],
  "overview": "A hosted public page with alerts.",
  "overviewProvenance": {
    "note": "Shared plan",
    "sourceLabels": [
      "T1"
    ]
  },
  "title": "Status page"
}
```

### bass_ackwards_prd.checks

```json
{
  "acyclic": true,
  "covered": false,
  "criticalPath": [
    "K3",
    "K6"
  ],
  "dependencies": true,
  "levels": [
    [
      "K3"
    ],
    [
      "K6"
    ]
  ],
  "mapped": true,
  "uncovered": [
    "D3"
  ]
}
```

### bass_ackwards_prd.report

```json
{
  "checks": {
    "acyclic": true,
    "covered": false,
    "criticalPath": [
      "K3",
      "K6"
    ],
    "dependencies": true,
    "levels": [
      [
        "K3"
      ],
      [
        "K6"
      ]
    ],
    "mapped": true,
    "uncovered": [
      "D3"
    ]
  },
  "decisions": [
    {
      "decisions": [
        {
          "appliedTo": [],
          "reason": "Already covered",
          "ref": "R1:c",
          "removes": [],
          "verdict": "reject"
        },
        {
          "appliedTo": [],
          "reason": "Already covered",
          "ref": "R2:c",
          "removes": [],
          "verdict": "reject"
        },
        {
          "appliedTo": [],
          "reason": "Already covered",
          "ref": "R3:c",
          "removes": [],
          "verdict": "reject"
        }
      ],
      "stage": "Revising"
    },
    {
      "decisions": [
        {
          "appliedTo": [],
          "reason": "Already covered",
          "ref": "H1:a",
          "removes": [],
          "verdict": "reject"
        },
        {
          "appliedTo": [],
          "reason": "Already covered",
          "ref": "H2:a",
          "removes": [],
          "verdict": "reject"
        },
        {
          "appliedTo": [],
          "reason": "Already covered",
          "ref": "H3:a",
          "removes": [],
          "verdict": "reject"
        }
      ],
      "stage": "Finalizing"
    }
  ],
  "droppedQuotes": 3,
  "humanApplication": [],
  "humanNotes": [],
  "markdown": "# Status page\n\n## Overview\nA hosted public page with alerts.\n\n## Requirements\n- Public page is reachable\n- Outage alerts reach operators\n- History persists after restart\n\n## Definition of done\n- D1 — Public page is reachable (verified by: HTTP request; support: 3)\n- D2 — Outage alerts reach operators (verified by: Simulated outage; support: 3)\n- D3 — History persists after restart (verified by: Restart test; support: 3)\n\n## Dependency order\n**Critical path:** M1.P1.L1 → M2.P1.L1\n**Can run in parallel:** level 1: M1.P1.L1 · level 2: M2.P1.L1\n\n## Milestones\n\n### M1 — Foundation\n**Goal:** Serve status\n**Serves:** D1\n\n#### Phase M1.P1 — Build\n- [ ] M1.P1.L1 — Deploy the public status page (owner: Developer; needs: Host available; after: ; done: D1; risk: Host outage)\n\n### M2 — Alerts\n**Goal:** Notify operators\n**Serves:** D2\n\n#### Phase M2.P1 — Notify\n- [ ] M2.P1.L1 — Deliver outage alerts (owner: Operator; needs: Page available; after: M1.P1.L1; done: D2; risk: Delivery failure)\n\n## Open questions\n\nChecks have findings; see Appendix → Checks.\n\n## Appendix\n\n### Single-source done items\n\n### Checks\n- Every line maps to DoD: true\n- Every DoD item served: false\n- No missing dependency: true\n- No dependency cycle: true\n- Uncovered DoD: D3\n\n### Provenance\n\n- Foundation: perplexity — From member tree\n- Alerts: perplexity — From member tree\n\n### Changes after review\n\n\n### Last must-haves\n\n\n### Skipped members\n\n- member0 at DEFINING_DONE\n- member0 at BUILDING_TREES\n- member0 at REVIEWING\n- member0 at MUST_HAVES\n",
  "mustHaveLog": [
    {
      "author": "member1",
      "entry": {
        "dependsOn": [],
        "localId": "a",
        "ownerRole": "Operator",
        "ref": "H1:a",
        "risk": "Missing documentation",
        "serves": [
          "D1"
        ],
        "text": "Add operations guide",
        "under": "K1",
        "why": "Make operations repeatable"
      }
    },
    {
      "author": "member2",
      "entry": {
        "dependsOn": [],
        "localId": "a",
        "ownerRole": "Operator",
        "ref": "H2:a",
        "risk": "Missing documentation",
        "serves": [
          "D1"
        ],
        "text": "Add operations guide",
        "under": "K1",
        "why": "Make operations repeatable"
      }
    },
    {
      "author": "perplexity",
      "entry": {
        "dependsOn": [],
        "localId": "a",
        "ownerRole": "Operator",
        "ref": "H3:a",
        "risk": "Missing documentation",
        "serves": [
          "D1"
        ],
        "text": "Add operations guide",
        "under": "K1",
        "why": "Make operations repeatable"
      }
    }
  ],
  "path": "/tmp/modes-a-reviewed/bass_ackwards_prd-format-80x24/data/sessions/01a23809-78c3-77e7-8cea-1f63d48867a2/exports/status-page-01a23809-863a-76dc-9aad-b82610513513-prd.md",
  "provenance": {
    "A1": "member1",
    "A2": "perplexity",
    "A3": "member2",
    "T1": "perplexity",
    "T2": "member1",
    "T3": "member2"
  },
  "reviewLog": [
    {
      "author": "member2",
      "entry": {
        "build": null,
        "comment": "Clarify verification",
        "lens": "GAPS",
        "proposed": null,
        "quote": "Deploy the public status page",
        "ref": "R1:c"
      },
      "quoteValid": true
    },
    {
      "author": "member2",
      "entry": {
        "build": null,
        "comment": "Dropped",
        "lens": "GAPS",
        "proposed": null,
        "quote": "This quote does not exist anywhere",
        "ref": "R1:bad"
      },
      "quoteValid": false
    },
    {
      "author": "perplexity",
      "entry": {
        "build": "Build the status page and alerts.",
        "comment": "Clarify verification",
        "lens": "READBACK",
        "proposed": null,
        "quote": "Deploy the public status page",
        "ref": "R2:c"
      },
      "quoteValid": true
    },
    {
      "author": "perplexity",
      "entry": {
        "build": "Build the status page and alerts.",
        "comment": "Dropped",
        "lens": "READBACK",
        "proposed": null,
        "quote": "This quote does not exist anywhere",
        "ref": "R2:bad"
      },
      "quoteValid": false
    },
    {
      "author": "member1",
      "entry": {
        "build": null,
        "comment": "Clarify verification",
        "lens": "ATTACK",
        "proposed": null,
        "quote": "Deploy the public status page",
        "ref": "R3:c"
      },
      "quoteValid": true
    },
    {
      "author": "member1",
      "entry": {
        "build": null,
        "comment": "Dropped",
        "lens": "ATTACK",
        "proposed": null,
        "quote": "This quote does not exist anywhere",
        "ref": "R3:bad"
      },
      "quoteValid": false
    }
  ],
  "saveError": null,
  "skippedMembers": [
    {
      "member": "member0",
      "step": "DEFINING_DONE",
      "workId": "01a23809-86d5-7079-bd95-284e9955aae7"
    },
    {
      "member": "member0",
      "step": "BUILDING_TREES",
      "workId": "01a23809-8ab1-7764-95f9-cbbe367674b6"
    },
    {
      "member": "member0",
      "step": "REVIEWING",
      "workId": "01a23809-8f37-704c-b4bd-97a389d5ee0f"
    },
    {
      "member": "member0",
      "step": "MUST_HAVES",
      "workId": "01a23809-928d-72e7-b045-7ea43633ad71"
    }
  ]
}
```

### bass_ackwards_prd.saved

```json
{
  "bytes": 1552,
  "filename": "status-page-01a23809-863a-76dc-9aad-b82610513513-prd.md",
  "path": "/tmp/modes-a-reviewed/bass_ackwards_prd-format-80x24/data/sessions/01a23809-78c3-77e7-8cea-1f63d48867a2/exports/status-page-01a23809-863a-76dc-9aad-b82610513513-prd.md",
  "sha256": "15d6706953d5d2c458cbbe297afaa17963d594089d14fb587a2313d8c95719c3"
}
```
