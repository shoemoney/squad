# Negative Nancy: every model lists the reasons it will fail, the plan is revised, then they try again

`@all $negative_nancy <plan or saved-result.md> [--rounds N] [--author nick] [-- focus]`

Rounds range from 1 to 5, default 3. Every member attacks for N rounds. The author
rewrites the complete plan once. Everyone attacks that revision for N more rounds.
A contest champion is the author when the source is a quoted contest result;
otherwise `--author nick` selects a member, with the first member as the default.
`@nick $negative_nancy` uses that member's latest reply and the entire roster.

Attack replies contain only failure reasons, at most 700 words and 2,048 visible
tokens, with at most six reasons. Titles are at most 64 UTF-8 bytes and each
evidence passage at most 160 UTF-8 bytes, so repeated rounds fit ordinary model
contexts. Later steps receive bounded reason digests; the report retains every
member and round occurrence. They must add reasons or sharpen earlier ones with evidence. Replies that
praise, defend or propose repairs receive one reminder, then remain labelled in the
report. Repeated titles or explicit `duplicateOf` references fold into the original
reason with member and round provenance and an “Already raised” count. Rewrites
have the long-entry allowance: 8,192 visible tokens, with a 6,000-word ceiling.

The report ranks severity first, then the number of distinct members. “Fixed by
revision” means the author says it was addressed and no later attack raised it
again; it is not independent proof of a fix. Repeated reasons after the rewrite
survive; reasons first found afterward are new. Revision decisions include every
reason, including rejected ones and why. Missing replies are disclosed as forfeits.

Blow It Up attacks once, then challenges the attacks. Nancy never defends or
challenges attacks: it repeatedly attacks, with one rewrite in the middle.

Paid rooms show the estimate and reservation in preflight. Free rooms say free.
Quit and resume the session to continue an unfinished run. A saved input produces
`<name>-nancy.md` beside that input; pasted plans save in the session's results
folder. The original plan and full revised plan are preserved in the evidence.

Next steps:

- **Keep result (default):** `/save`.
- **Read all evidence:** `/export negative_nancy`.
- **Leave:** `/quit`.

`$why_it_fails` is a plain alias for `$negative_nancy`, with the same options and results.
