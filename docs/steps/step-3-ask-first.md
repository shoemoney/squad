# Step 3 — Ask me first

Status: built. The question prompt was tested on real models on 2026-12-22.

## What it is

Before the combine, the Squad Leader reads the finished drafts and names the few disagreements that only the person with the idea can settle. Squad asks those questions. The answers go into the combine and into Blow it up as final decisions.

It runs only in Plan My Idea. Code Review, Plan a New Feature, Design Review, MCP runs and YOLO combine as before. Its cost is its own `ask` stage in `run.json`.

## Flow

1. All writers finish, and you choose Combine.
2. One price screen covers two calls: the questions and the combine. You can approve and ask (recommended, preselected), skip the questions and just combine, or cancel.
3. The question call runs. A temporary failure, such as a rate limit, is tried again. Anything else, such as an answer Squad cannot read, skips the questions and the combine starts.
4. If the leader finds no disagreement worth a question, the combine starts at once.
5. Otherwise you answer one question per page, up to 5. Each page lists the options, recommended first, with how many writers chose each. You can also type your own answer (up to 300 characters) or choose "Let the Squad Leader decide". A review page lists every answer before anything is sent.
6. The combine starts by itself. The answers are saved as `<idea>-decisions.md`, and every later prompt is told about them.
7. If you cancel while the questions are open, the combine is dropped. Only the question call is charged.

If the question call fails for any reason, the combine goes on without questions, and Squad says so in one plain sentence. With no answers, every prompt is byte for byte what it was before.

## Where the prompt is

The question prompt, its rules, the parser and the limits (up to 5 questions, 2 to 4 options each) live in `crates/squad-cli/src/ask.rs`. Read them there; this page does not copy them.

## Proof

Measured on 2026-12-22 in the test run `ask-disagreements-2026-12-22`, which sits outside this repository. Its README has the rules written before the run, and the raw verdicts are in its `verdicts` folder.

- **Reliability.** The question call parsed on every call: 3 first calls and 9 repeats, over 3 ideas (shoe, clinic and web). Each gave 4 or 5 questions.
- **Obedience.** For each idea, the test answered every question with the option the leader did not recommend. Then it combined the same drafts twice: once with the answers, once without. There were 14 decisions in all (5, 4 and 5 per idea).
  - With the answers, 14 of 14 decisions were FOLLOWED, and all three judges agreed on each one.
  - Without the answers, 3 were followed, 1 was split and 10 were broken.
- **Haiku.** As the question model, Haiku returned invalid JSON on 1 of 3 first calls. So the question call uses the Squad Leader's model. The proof used Claude Opus 5.6 at low effort.

Honest limits:

- Three ideas, one combine per idea and arm. That is a small sample.
- A script chose the answers, always the one the leader did not recommend. So the test shows that the combine follows a stated answer. It does not show that people answer well.
- The judges were Antigravity, Kimi and Muse. They read each plan blind to which plan had the answers.
- The "without" combines are the old runs from the instruction-order test, not fresh runs.
- The judge script's own tally reads 11 broken, because it breaks a three-way split by set order. This page counts that split as split, as the proof README does.
- The 14 decisions were measured with a Python prototype that uses the same prompt wording. The built app was then run live once, on a fourth idea, with five CLI-seat writers and a CLI-seat leader: four questions in about 20 seconds, answered with two unrecommended options, one typed answer and one left to the leader. The plan followed all three answers, including a typed rule that no draft had suggested.

## Tested and not shipped

On the same day (2026-12-22, test run `prompt-order-2026-12-22`), the leader's instructions were moved to come after the drafts. The result was a tie: 44 to 28 votes over 3 ideas, with the new order losing the clinic idea. The pass rule counted that as a tie, so it was not shipped, and Squad main is unchanged.

## What it does not do

- It does not run in YOLO, Code Review, Plan a New Feature, Design Review or MCP runs.
- It does not ask more than 5 questions, and an answer cannot go past 300 characters.
- It does not re-ask once the combine has started.
- It does not judge whether an answer is a good one, and Squad does not check the finished plan against your answers. It tells the leader to follow them; the proof above measured how well that works.
- It does not measure plan quality with the answers. The proof measures obedience, not preference.
