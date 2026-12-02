# Product issues observed while recording v0.8.0

## Raw session UUID in the main room header

The room header exposes the raw session UUID rather than a useful room title. Seen on release build `b99d6bdd`, including the guided-start rehearsal. [Frame](bugs/raw-session-uuid.png). Retained in the real UI; no header masking or fake title was applied.

## Missing proven-model ordering

The first-run proven-model-first feature is absent in this base. The recording shows the picker as shipped and its caption calls this out. [Picker frame](first-run/frames/picker.png).

The original large, sparse terminal recording was rejected for README readability. It is replaced, not retained as a current demonstration.

## Follow-up chat exposes the internal finding ledger

Patch and Nancy copy the finding ledger into the visible user message, including internal UUIDs and raw JSON. The text wraps across the room during the follow-up. [Frame](bugs/raw-finding-ledger.png). The chain recording documents this defect here and uses explicitly labelled time cuts across those model waits; no product change or masked terminal content is used.

## Expert follow-up strip wraps at README terminal width

At about 98 columns the compact follow-up strip wraps “Back to the room” onto a second line. [Frame](bugs/expert-strip-wrap.png). The expert recording retains the shipped behavior; it cannot honestly prove a one-line follow-up at this width.
