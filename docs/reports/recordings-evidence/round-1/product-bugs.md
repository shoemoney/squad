# Product issues observed while recording v0.8.0

## Raw session UUID in the main room header

The room header exposes the raw session UUID rather than a useful room title. Seen on release build `b99d6bdd`, including the guided-start rehearsal. [Frame](bugs/raw-session-uuid.png). Retained in the real UI; no header masking or fake title was applied.

## Missing proven-model ordering

The first-run proven-model-first feature is absent in this base. The recording shows the picker as shipped and its caption calls this out.

The original large, sparse terminal recording was rejected for README readability. It is replaced, not retained as a current demonstration.
