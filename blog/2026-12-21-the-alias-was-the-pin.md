# The alias was the pin

*2026-12-21, updated 2026-12-22*

Squad sends one idea to several AI models. Each writes a full plan (a PRD), and a Squad Leader model combines
them into one. A model can run through the OpenRouter API, or through a "CLI seat": Squad starts a coding tool
you already pay for, such as Claude Code or Muse, and uses that plan.

The job was one line: move our leader to Claude Opus 5.6. I called it done three times. It was wrong every
time, and each check I trusted was too small to show it.

**First: "nothing to migrate."** I searched the source for the old model ID and found none in live code.
Squad's defaults use `~anthropic/claude-opus-latest` on OpenRouter, which follows the newest Opus. True, but
our own runs don't use OpenRouter for the leader. They use a Claude Code seat.

**Second: "the seat uses an alias, so it's fine."** The seat passes `--model opus`. No version number, so
nothing to bump. But Squad runs a copy of Claude Code pinned to 2.1.346, the version its seats were qualified
against, and that copy decides what `opus` means. Our shells did set
`ANTHROPIC_DEFAULT_OPUS_MODEL=claude-opus-5-6`. Squad clears the environment before it starts a seat, on
purpose, so the setting never arrived. Two short prompts settled it. The answering model is the one named in
Claude Code's own JSON output:

| Asked for | Served by |
|---|---|
| `opus` | `claude-opus-5-5` |
| `claude-opus-5-6` | `claude-opus-5-6` |

Pinning the binary and cleaning the environment were both right. Together they turned a "latest" alias into a
version pin that no search for a version number could find.

**Third: "fixed, it's one settings line."** I put the exact ID on all four machines. `squad doctor --seats`
passed the leader seat on every one. The first draft of this post ended there, with one line at the bottom: no full Squad
run has gone through the 5.6 leader.

That line was the important one. The first full run wrote five PRDs, handed them to the leader, and died four
minutes later with `Rejected Claude event: type=user`.

## What the doctor couldn't see

The pinned Claude Code is older than 5.6 and doesn't recognize it. It runs the model anyway, with a default
limit of 32,000 output tokens per turn instead of the 128,000 it gives 5.5. `CLAUDE_CODE_MAX_OUTPUT_TOKENS`
raises it. Same prompt each time, 180,648 bytes with five PRDs in it:

| Leader | Limit per turn | Output tokens, all turns | Result |
|---|---|---|---|
| Opus 5.5 | 128,000 | 46,093 | one turn, finished |
| Opus 5.6, as I had set it | 32,000 | 62,423 | cut off, resumed in a second turn |
| Opus 5.6, limit raised to 64,000 | 64,000 | 73,869 | still cut off |
| Opus 5.6, limit raised to 128,000 | 128,000 | 69,829 and 70,622 | one turn, finished, twice |

When Claude Code hits the limit it adds a `user` message of its own, "Output token limit hit. Resume directly",
and carries on in a second turn. That was the `type=user` event in the error. Squad accepts a single turn and
nothing else, so it threw the answer away. That rule is correct. The error message wasn't good enough: it named
the event and not the cause.

My test had been "Reply with exactly: ok". It proved which model answered. It could never have shown a limit
that only matters after 32,000 tokens.

## What else the real run found

- **The Muse seats were blocked, and I had the reason half right.** I blamed an auto-update from 1.4.28 to
  1.5.1. That was enough to block all four machines, because Squad compares a SHA-256 hash of the installed
  files with the one it was qualified against. But three of them also had an outdated hash saved in their
  settings, so undoing the update would have fixed only one. We now point Squad at its own read-only copy of
  Muse, which can't update itself.
- **Muse sometimes ends with the wrong marker.** Squad asks for a start line and an end line around each
  answer. In 32 direct calls, one finished PRD ended with the start line again, and Squad would have discarded
  it. In the real run, two of seven writer calls also failed the marker check. Their raw text wasn't kept, so
  their cause is unknown.
- **The safety net had a hole.** When a seat fails, Squad falls back to OpenRouter. If that account has no
  credits, the fallback fails too, and the next screen still recommended OpenRouter first.

The fixes are in [#29](https://github.com/shoemoney/squad/pull/29). With them in, the same idea went through the
whole pipeline: five writers finished on the first try, and the 5.6 leader wrote 60,901 tokens in one turn. The
old limit would have cut it off at about half.

## What I'd keep

A health check answers the question it was built to ask. Ours asks whether the program is the right one, signed
in, with the right flags. All of that was true while the seat could not do its job. The check that counted was
the job itself, at full size, and it cost about ten minutes.
