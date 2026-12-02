# Product issues retained in round two

These are recording observations on the integration merge in build.json, not fixes to application code.

| Issue | What remains visible | Evidence |
|---|---|---|
| Result descriptions truncate | Hero, chain and expert still ellipsize explanatory sentences at 82 columns. The selected-option detail helps, but the full row cannot be read. | [Hero menu](hero/frames/champion-next-step.png), [expert menu](expert/frames/guided-restored.png) |
| Expert strip wraps | Action names run together and Read result / Back wraps onto a second line. | [Expert strip](expert/frames/follow-up-strip.png) |
| Picker footer wraps | First-run and failure place secondary controls on a second row; the scan-consent view leaves Help on its own line. | [Picker](first-run/frames/picker.png), [scan consent](first-run/frames/free-scan.png) |
| Internal finding ledger remains raw | The PRD's end-result material contains serialized finding JSON, including internal source IDs and repeated Nancy occurrences. The clip scrolls through this material; no cuts remove it. | [Ledger in the actual PRD](bugs/raw-finding-ledger.png) |
| Theme preview covers content | The picker replaces the conversation entirely. A completed, populated contest is shown before and after; it cannot remain visible behind the picker on this build. | [Theme picker](themes/frames/dracula.png), [kept theme](themes/frames/kept-theme.png) |
| Wizard-to-room flash | First-run briefly exposes the launch prompt and saved-key location between picker and room startup. No key text appears. Retained in the picker strip. | [Transition](bugs/wizard-room-transition.png) |
| Guided peer-vote route rejects the jury | Putting @peers in the guided tournament question retains the default judge and is rejected. Hero uses the documented one-line command from the menu. This failed take is excluded from the published clip. | [Rejection frame](bugs/guided-peer-jury.png), [reproduction tape](bugs/guided-peer-jury.tape) |

The free-roster header shows member names rather than a raw session ID in these clips. This does not establish that the paid-header issue is fixed. The picker in this base uses its existing catalog order; a separate proven-model-first ranking is not visible. Free rows say FREE and no charge; paid rows stay unchecked. The wizard truthfully displays the optional paid-scan estimate before the free choice is confirmed.

Theme transition repaint behavior is checked in the consecutive-frame evidence. No half-painted transition is removed to conceal a product defect.

The ledger still is from a rejected intermediate take on the same application binary, before the final fixture PRD coverage refinement; the final chain also passes through the serialized ledger without cuts. The separate guided-jury reproduction is not one of the eight published clips.
