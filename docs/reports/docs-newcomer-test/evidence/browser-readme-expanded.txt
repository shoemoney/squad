     

😖 Pain: I asked one AI for a plan and got one confident answer. I cannot tell if it is any good, and checking means pasting it into other chats and reconciling by hand.

✨ Potential: What if several models each answered on their own, ranked each other blind, and the winner was then attacked, patched and written up while you pressed Enter?

✅ Proof: a full guided chain, question to saved PRD, completed on real models for $0.29 (Cheap class, 1.0 candidate, measured 2026-12-03). Install the latest stable release:

curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh | bash

🎞️ Recording of the 1.0 candidate build on the synthetic offline fixture: the behavior is real, the answers and prices are synthetic. Open the GIF file

🥊 Squad: several AI models work the same task in one terminal room, compete, and hand you a plan that survived attack. Rust and Ratatui, every model call through OpenRouter, sessions kept in local SQLite, 19 modes, a 34-model catalog (11 free, 23 paid), 4,000+ automated tests.

🧪 Prerelease. The latest published release is v0.9.0-beta.1. The one-line installer installs the latest stable release, v0.8.0. 1.0.0 is in release qualification and is not released. Everything marked 🆕 is on the 1.0 candidate branch, not in a published build. Which version do I get?

📚 Contents
	
🌱 Start	🚀 Quick start · 🧭 The guided chain · 💡 How it works · 🥋 Why it is different
🧭 Explore	🥊 All 19 modes · 📖 Read the result · 🧰 Around the room · 🔌 Tool server
📚 Reference	💸 Pricing and limits · 🛟 Member fail-over · 🎹 Commands · 📦 Platforms · 🔧 Troubleshooting · 🚦 What's new · 📍 Roadmap · 🧪 Evidence
🚀 Quick start

Today, with the latest stable release (v0.8.0). You need:

🧰 Before you start	
💻 A machine	macOS arm64, or Linux x64 with glibc 2.35+
🛠️ Tools	Bash, curl, CA certificates, tar (plus xz if tar lacks it), sha256sum or macOS shasum
🖥️ A terminal	At least 80 columns by 24 rows
🔑 An OpenRouter key	openrouter.ai/keys. Free models work with no card, but still need a key
curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh | bash
export PATH="$HOME/.local/bin:$PATH"
squad --version
squad setup
squad

👀 You should see: squad --version prints the v0.8.0 version. squad setup opens a key entry screen and a model picker: paste your key, choose free models and a free judge for a first try, and save the roster. squad then opens the start menu: Build a plan, Break something, Just chat.

Your first plan: choose Build a plan, pick Tournament, type a question, choose participants, read the checked summary and press Enter. The reader shows the saved file name. /save [path] saves the result somewhere you choose; a finished PRD gets a -prd.md name. Sessions live under ~/.local/share/squad on Linux and ~/Library/Application Support/squad on macOS. squad -r resumes the newest session; a bare squad starts a new one. Walkthrough

📥 Other ways to install	Command or page
🍺 Homebrew, stable formula	brew install shoemoney/tap/squad
🧪 The published beta, in its own folder (optional)	bash install.sh --version v0.9.0-beta.1 --dir "$HOME/.local/bin/squad-beta" after downloading install.sh; see the install guide
🦀 Source	Locked build, Rust 1.99.1
🆕 Coming in 1.0
	Today (v0.8.0)	🆕 1.0 candidate
🚪 First run	Run squad setup, then squad	squad on a fresh machine opens setup by itself
🔑 Key	Key entry screen and model picker	Masked key entry, a key check, then roster choice. The key is saved only when you finish setup or explicitly choose to save it
🎚️ Paid presets	Choose models yourself	Cheap, Mid (default) and Premium presets, prices shown
💸 Price prompt	A cost preview before paid contests	A likely and a maximum price before each paid chain step (details)

🎞️ 1.0 candidate on the synthetic offline fixture (placeholder key, no provider calls). Open the GIF file

🧭 The guided chain

The headline journey. Enter moves forward at every step.

In words: Tournament, then Blow it up, then Patch, then Negative Nancy, then Write the PRD, ending in a saved PRD file.

Step	What happens
🏆 Tournament	Pick a question and participants; blind entries compete to a champion
💣 Blow it up	Attack the winner and read the findings that survive
🩹 Patch	Revise the plan against those findings
💁 Negative Nancy	Attack, rewrite and attack again
📋 Write the PRD	Turn the material into a dependency-ordered document and save it

Follow the highlighted action after each result. You can jump to Write the PRD earlier or open More actions. Refusals can offer a smaller summary, a staged PRD, different models or an editable brief; each change is checked again before anything is sent.

🎞️ 1.0 candidate on the synthetic offline fixture, from Build a plan through the price review to the saved PRD. Open the GIF file

🎬 The start menu

🎞️ 1.0 candidate on the synthetic offline fixture. Open the GIF file

💡 How it works

The tournament starts blind. Later rounds deliberately share anonymous critiques. Other modes have their own visibility rules.

💡 Idea	What it means
🥊 Compete	Models answer independently, rank each other blind, and the weakest is eliminated until one champion remains
💣 Challenge	The champion is attacked, patched and attacked again before you rely on it
💾 Save	Sessions live in local SQLite; results and PRDs save as files
💸 Spend safely	A price is shown before paid work; a daily limit applies; free models cost nothing
🛟 Recover	When a member fails, another takes the role over
🔌 Plug in	The same room is available to coding agents as a tool server
🔍 One request, step by step
You type a question and choose participants.
Squad shows a likely and a maximum price for paid work.
You press Enter to run it.
The room commits the work to SQLite.
Members get independent assignments through OpenRouter.
Entries and critiques come back and are persisted.
You read the result and choose the next step.

Mechanism checks and offline verification

🥋 Why it is different
💬 With one chat	🥊 With Squad
You ask for another opinion yourself	Members draft independent tournament entries before seeing each other's work
You reconcile competing answers	Blind rankings and elimination produce a champion; critiques drive revisions
You ask whether the plan is safe	Blow it up and Negative Nancy attack it on purpose
You copy the answer into the next prompt	Guided follow-ups carry saved material into the next step
You assemble the document yourself	Write the PRD works backward from the result and saves a file
You track each call's cost elsewhere	A price shows before paid work, with a daily ledger in the room
One model fails and the chat is over	Another member takes the role over and the result says so
You need a card to try it	Free models work with no card

⚠️ Agreement does not establish truth. Peer judging and a separate judge can both miss mistakes. Trace checks the sources you supply; it does not research the web.

🥊 Modes

19 ways to put models in a room. Run squad modes for the offline inventory.

🥊 All 19 modes, grouped

🏆 Compete

Mode	What you get
🥊 Debate · $debate	Two members argue; an optional judge scores and rules.
🏆 Tournament · $tournament	Blind entries compete through elimination; peers or a judge rank them.
📊 Survey · $survey	Collect independent perspectives and group the answers.
🏅 Rank · $rank	Order supplied items through pair comparisons and audit cycles.

💣 Challenge a plan

Mode	What you get
🧊 Grill · $grill	Cross-examine a lead plan, then rebuild it.
📋 Census · $census	Find omissions in a plan, with a pause for your revision.
✅ Crosscheck · $crosscheck	Check a plan against a goal and challenge the findings.
💣 Blow it up · $blow_it_up	Attack a plan, challenge the attacks and rank surviving findings.
💁 Negative Nancy · $negative_nancy	List reasons a plan fails, revise it, then attack again. Also accepts $why_it_fails.

🔨 Build and explore

Mode	What you get
🔨 Forge · $forge	Draft alternatives, critique them and test a fusion.
🔬 Probe · $probe	Compare explanations and propose checks that distinguish them.
⚖️ Decide · $decide	Score options against a rubric and inspect sensitivity.
🔮 Forecast · $forecast	Pool forecasts for a dated yes/no question and expose cruxes.
🤝 Negotiate · $negotiate	Rehearse hypothetical negotiations and save a playbook.
🍑 Bass Ackwards PRD · $bass_ackwards_prd	Work backward from the finished result to a saved PRD.

🔍 Check evidence and specs

Mode	What you get
📖 Readback · $readback	Surface conflicting readings of a spec and ask you to resolve them.
🐛 Debug · $debug	Narrow a failure using tests you run and results you supply.
🔍 Trace · $trace	Audit claims against a source packet you supply.
🎛️ Tune · $tune	Compare prompt revisions on a frozen suite with held-out cases.

Input formats and detailed mode pages

🎞️ Earlier builds: beta recordings and older per-mode clips

Recorded on earlier builds, so screens differ from the 1.0 candidate. All on the synthetic offline fixture unless the demo page says live.

0.9.0-beta.1 (published prerelease): hero · start menu · chain · result reader · fail-over · setup

v0.1.0 to v0.5.0: Tournament · Peer-voted tournament · Debate · Grill · Census · Crosscheck · Survey · Probe · Forge · Forecast · Decide · Negotiate · Blow it up · Readback · Debug · Trace · Rank · Tune · Bass Ackwards PRD

📖 Read the result

🎞️ 1.0 candidate on the synthetic offline fixture. Open the GIF file

The saved document leads with the answer. Supporting evidence and Run details stay one keypress away: press d for technical details. Sessions and saved files

🧰 Around the room
🗂️ Sessions: reopen an earlier room

🎞️ 1.0 candidate, synthetic offline fixture. squad sessions lists them; squad -r resumes the newest. Open the GIF file

🆘 Help: F1 on any screen

🎞️ 1.0 candidate, synthetic offline fixture. Open the GIF file

🎨 Themes: live previews

🎞️ 1.0 candidate, synthetic offline fixture. squad theme lists or creates themes. Open the GIF file

💸 Pricing and limits
🔒 The price rules

🆕 1.0 candidate behavior, verified in live acceptance on 2026-12-03 and still in qualification. It is not how the published v0.8.0 or the beta behave. Evidence: rounds five and five-b of the live acceptance report, where all five paid stages (Tournament, Blow it up, Patch, Negative Nancy, PRD) showed a numeric likely and maximum price and the chosen class held stage by stage.

🔒 Rule	What it means
🏷️ Quote first	Every paid step shows a likely price and a maximum price before it runs
⏎ Enter stays inside your limit	Enter runs work within your limit and never approves work above it
🎚️ Enter never changes your class	The price class you picked stays until you change it
🆓 Free needs no card	Free models work with no card, subject to provider rate limits
🎚️ Paid preset	Idea
🪙 Cheap	Three proven models at the lower end of the price range
💰 Mid (default)	Three proven models around the middle of the price range
💎 Premium	Three proven models at the upper end of the price range

The sets can overlap; their prices are shown before you pick.

🎞️ 1.0 candidate, synthetic offline fixture, synthetic prices. The first prompt shows a whole-chain worst case above the $0.50 limit and offers to run one stage at a time. The last shows a follow-up with likely $0.07 and uncapped maximum $0.89 offered with a $0.50 hard remaining-budget cap, so calls stop before exceeding it and the result may be partial; Run this step is the selected line and Back to my result is free. Open the GIF file

📏 Measured on real models, 2026-12-03
🎚️ Class	Full chain, question to saved PRD	What the figure includes
🪙 Cheap	$0.293141	Tournament, Blow it up, Patch, Negative Nancy and PRD, with Enter only (live acceptance round three)
💰 Mid	$0.859450	The same five stages, plus $0.064547 of paid setup (round five-b). Stages: Tournament $0.087156, Blow it up $0.061356, Patch $0.009166, Negative Nancy $0.292955, PRD $0.344270

🧐 What these runs prove: the workflow completes to a saved PRD and what it costs. They do not prove the PRD is good: round three's quality check failed, and round five-b's PRD covered the whole build but its "risks addressed" contradicted its final tasks. Document quality is part of 1.0 qualification.

One run each; prices move, so the quote the app shows before each step is the number to trust. Receipts, pinned to a commit · Cost detail

⚙️ Defaults and settings
Setting	Default	Effect
SQUAD_DEBATE_CONFIRM_USD	2	Expected cost above this needs approval
SQUAD_DAILY_MAX_USD	150	Daily spending limit; each attempt must fit its reservation before dispatch

A reservation is headroom, not a charge. A run can start and later stop at the daily limit, and unknown receipts can hold reserved funds until reconciled. When the likely cost fits but the full reservation does not, a stage can offer a hard remaining-budget ceiling; its warning explains that work may stop and the result may be partial. Pricing, free setup and limits

🛟 Member fail-over

When a model fails, refuses or returns nothing usable, another member takes over the role automatically, and the result says so.

In words: a failed role passes to another member with the same input; if no eligible member is left, the result can be partial.

🎞️ 1.0 candidate, synthetic offline fixture. Gemini fails, Claude takes over and finishes the patch; the saved patch reader itself does not name the member who took over. Open the GIF file

Paid replacements must fit the original call bound; free replacements stay free. Completed work is kept and the recovery is disclosed. A peer ballot stays with its assigned voter, and Tune keeps its frozen executor; an exhausted roster can still leave a failed or partial result. Recovery details

🔌 Tool server for coding agents
squad mcp

Your coding client connects over stdio or authenticated Streamable HTTP and uses the same roster and daily budget. Direct review tools cover tournament, Grill, Forge, Blow it up and Negative Nancy. Paid direct reviews require an explicit max_usd; legacy self-confirmation is a separate opt-in.

🎞️ 1.0 candidate, synthetic offline fixture: a small script initializes the server, lists 13 tools and calls the roster tool. Open the GIF file

Server, cost authorization and limits · Client configurations · Offline examples

🎹 Command reference

🎞️ 1.0 candidate, synthetic offline fixture: squad --version, squad doctor and squad modes. Open the GIF file

Command	Purpose
squad	Open the room (and setup on a fresh machine 🆕)
squad setup	Configure a key and roster
squad modes	List available modes offline
squad run	Run a planning chain headless
squad send	Submit a room message
squad mcp	Serve the tool protocol
squad export	Export saved results
squad catalog	Browse the model catalog
squad models	Print the roster
squad sessions	List saved sessions
squad doctor	Check setup
squad theme	List or create themes
squad help	Show command help
⌨ Keys in the room
Key	Effect
F1	Context help
Ctrl+P	Command palette
Ctrl+G	Toggle expert and guided presentation
Ctrl+C while working	Cancel current work, then follow the recovery choices
Ctrl+C while idle	Exit
Esc	Return to the previous choice

Headless: squad send '@all What should this release include?' --yes --json. --yes approves the cost confirmation, not unlimited spending; the daily cap still applies.

Generated from the branch binary's --help; captured output. Use squad <command> --help for flags.

📦 Platform grid
🍎 macOS arm64	🐧 Linux x64	🦀 Source	⏳ Not shipped
Installer or archive	Installer or archive, glibc 2.35+	Locked build, Rust 1.99.1	Intel Mac, Windows, Linux arm64, musl/Alpine. See the roadmap

Homebrew installs the published stable formula; the tap has no beta formula. No awk is required, and missing commands are diagnosed before anything downloads. Source needs Git, Rust 1.99.1 and a C compiler and linker (Xcode Command Line Tools on macOS). Copy-paste instructions and install transcripts

🔧 Troubleshooting
🚨 You see	✅ Next step
Key required or rejected	Run squad setup to add or replace your OpenRouter key
DAILY_MAX_REACHED	Reduce the work or use cheaper models; inspect spend and reservations before raising the daily cap
COST_UNKNOWN	Refresh and check catalog pricing; Squad refuses an unpriceable attempt
Room already open	Close the process using that session, or start a separate session
Context too large	Choose an offered summary or staged recovery, or reduce the supplied material
Terminal too small	Resize to at least 80×24
Plain mode explains headless alternatives	Use squad modes, squad send or MCP; plain mode is not the full interactive wizard

Real error messages and recovery commands · Terminal support · Accessibility and scripting

🚦 What's new
	📦 Published now: v0.9.0-beta.1 (prerelease)	🆕 Coming in 1.0 (candidate, not released)
🧭 Journey	Start menu, guided chain from Tournament to a saved PRD, checked recovery	Same chain, with a price quote at every paid step
🛟 Recovery	Member fail-over, state-preserving help, clearer saved results	Setup keeps your key out of the file unless you choose to save it
💸 Money	Cost preview, daily limit, free roster	Cheap, Mid and Premium presets; likely and maximum price before every paid step
🚪 First run	squad setup, then squad	squad on a fresh machine opens setup by itself
🛠️ Installer	macOS arm64 and Linux x64	Hardened for a stock machine, checked in CI

Changelog · Beta notes · 1.0 notes (draft)

📍 Roadmap
When	What	Certainty
✅ Shipped	Guided chain, 19 modes, fail-over, tool server	Published as v0.9.0-beta.1
🔨 Now	1.0.0: every mode completes on real free models, a stranger gets from install to a saved result, installers verified on clean machines	A commitment being finished: release qualification
⬜ Next	Linux ARM64 and static builds; a plain numbered interactive mode	Planned for the first releases after 1.0, already built and in verification; no dates
⬜ Later	Local models, coding-plan clients and mixed rooms; media tournaments; a web front end	Planned, no commitment
💭 Exploring	Sign in with OpenRouter instead of pasting a key	Not committed

➡️ The full roadmap

🧪 Evidence and limits
🔎 Evidence	Scope
Live acceptance receipts	Real-model chains behind the cost figures, pinned to a commit
Offline review kit	Executable recovery, setup and lifecycle journeys; synthetic providers
Integration and end-to-end journeys	Revision-specific passes, recovery journeys and unresolved review findings
Security review	Operations and security checks at their stated revision
Branch verification	Install attempts, offline checks and remaining gaps
1.0 recording provenance	Build, hashes and review of the recordings above
🚧 Known limits
Every recording on this page is the synthetic offline fixture. They show behavior, not model quality or price. The 1.0 candidate recordings were made with a build that still reports version 0.9.0-beta.1.
A model can be wrong even when its peers agree. Review saved findings.
Context limits, invalid responses, unavailable models and the daily cap can prevent completion; summaries reduce coverage on purpose.
Free models need an OpenRouter key and can be rate limited or unavailable.
Human screen-reader and broader native-terminal verification are not finished.
The catalog ships 34 OpenRouter models (11 free, 23 paid); availability changes.
📄 License

Apache-2.0. See LICENSE and NOTICE.

🤝 Contributing

🐛 Report a bug with your version, terminal and reproduction steps. Keep credentials and private prompts out of reports. 💡 Have a feature idea? Open an issue and read the roadmap first. Build with the pinned toolchain and run the relevant checks before proposing a change.

🥊 Bring a question. Leave with fewer untested assumptions. 🥊

🐛 Report a bug · 📦 Releases · 📍 Roadmap · ⬆️ Back to top