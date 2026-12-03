# Patched plan

PATCHED_CHAIN_PLAN: authenticate requests and enforce a bounded queue.

## Risks addressed
- **Unauthenticated arbitrary requests:** Any outsider submits requests. Raised by member0, member1, member2, member3, perplexity. fixed: requests now require authorization.

## Risks still open
- None recorded.
