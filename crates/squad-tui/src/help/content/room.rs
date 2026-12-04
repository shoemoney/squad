use super::super::{HelpContext, HelpTopic};
#[allow(non_upper_case_globals)]
pub static Composer: HelpTopic = HelpTopic {
    id: "composer",
    title: "Room composer",
    summary: "Address members with @nick or @all, then write your message. Tab offers recipients, modes and commands.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::ClearLine),
        super::super::bindings::hint(super::super::bindings::Action::Focus),
        super::super::bindings::hint(super::super::bindings::Action::Complete),
        super::super::bindings::hint(super::super::bindings::Action::Enter),
        super::super::bindings::hint(super::super::bindings::Action::Help),
    ],
    commands: &[("/help", "Open contextual help")],
    tips: &[
        "Esc dismisses the outcome bar after overlays and active stop actions.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Composer, HelpContext::Palette],
};
#[allow(non_upper_case_globals)]
pub static Transcript: HelpTopic = HelpTopic {
    id: "transcript",
    title: "Transcript",
    summary: "F6 moves focus to the transcript. Up/Down selects a message. With no current message, Up starts at the latest and Down at the first. On a focused eligible ordinary reply: Space selects a finished reply; t retries an unretried failure, r regenerates an eligible reply, x stops a running reply. End returns live.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Focus),
        super::super::bindings::hint(super::super::bindings::Action::Select),
        super::super::bindings::hint(super::super::bindings::Action::Retry),
        super::super::bindings::hint(super::super::bindings::Action::Regenerate),
        super::super::bindings::hint(super::super::bindings::Action::Stop),
        super::super::bindings::hint(super::super::bindings::Action::Copy),
    ],
    commands: &[("/help", "Open contextual help")],
    tips: &["Esc or F1 closes help and returns to the same screen."],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Search: HelpTopic = HelpTopic {
    id: "search",
    title: "Transcript search",
    summary: "Ctrl+F searches loaded transcript text. Enter and Down advance; Up and Shift+Enter move to the previous match.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Search),
        super::super::bindings::hint(super::super::bindings::Action::Enter),
        super::super::bindings::hint(super::super::bindings::Action::Up),
        super::super::bindings::hint(super::super::bindings::Action::Down),
        super::super::bindings::hint(super::super::bindings::Action::Escape),
    ],
    commands: &[("/help", "Open contextual help")],
    tips: &["Esc or F1 closes help and returns to the same screen."],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Typeahead: HelpTopic = HelpTopic {
    id: "typeahead",
    title: "Suggestions",
    summary: "Type @, $ or / to find recipients, modes or commands. Tab opens the starter menu; Enter accepts only when the suggestion is eligible for Enter completion; otherwise it submits the input. First Tab opens and selects; the next Tab accepts.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Complete),
        super::super::bindings::hint(super::super::bindings::Action::Up),
        super::super::bindings::hint(super::super::bindings::Action::Down),
        super::super::bindings::hint(super::super::bindings::Action::Enter),
        super::super::bindings::hint(super::super::bindings::Action::Escape),
    ],
    commands: &[("/help", "Open contextual help")],
    tips: &[
        "Shift+Tab selects the previous suggestion.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Confirm: HelpTopic = HelpTopic {
    id: "confirm",
    title: "Plan confirmation",
    summary: "Enter runs work inside your limit and never approves work above it. Above your limit or with no run allowance set, Enter goes back to edit the request; Y explicitly approves the selected plan. Enter never changes the price class you picked. Press y to approve or n or q to cancel. Esc keeps your draft. Review participants, work and estimated cost, plus the upper bound. Approval does not override the session limit.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Confirm),
        super::super::bindings::hint(super::super::bindings::Action::Cancel),
        (
            super::super::bindings::hint(super::super::bindings::Action::Escape).0,
            "Keep draft; cancel plan",
        ),
    ],
    commands: &[("/help", "Open contextual help")],
    tips: &[
        "Approval cannot override the session spending limit. While awaiting acknowledgement, approval is paused.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static QuitConfirm: HelpTopic = HelpTopic {
    id: "quit-confirm",
    title: "Discard unsaved draft?",
    summary: "Keep editing is selected. In the room, Enter, Esc or n closes this choice and retains your text. In the room, only y discards the unsaved draft and quits Squad. During setup, Enter chooses the highlighted row (Keep editing initially); the labelled q option discards setup and y has no effect. F1 or ? opens help without choosing either action; close help to return to the same choice. Saved results remain on disk.",
    keys: &[
        (
            super::super::bindings::hint(super::super::bindings::Action::Enter).0,
            "Room: keep editing; setup: highlighted choice (Keep initially)",
        ),
        (
            super::super::bindings::hint(super::super::bindings::Action::Escape).0,
            "Keep editing",
        ),
        (
            super::super::bindings::hint(super::super::bindings::Action::Cancel).0,
            "Keep editing",
        ),
        (
            super::super::bindings::hint(super::super::bindings::Action::Confirm).0,
            "Room draft: discard and quit (setup uses q)",
        ),
        (
            super::super::bindings::hint(super::super::bindings::Action::Help).0,
            "Help and return",
        ),
    ],
    commands: &[],
    tips: &[
        "Opening help never approves discarding a draft.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static ExportPath: HelpTopic = HelpTopic {
    id: "exportpath",
    title: "Export destination",
    summary: "For an export, Tab offers a new filename after a collision; edit an unwritable path to a writable directory. Enter writes the export; Esc cancels. In setup destination entry, Enter only accepts the destination and returns to setup; it saves neither an export nor the key, and Tab has no action.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Enter),
        super::super::bindings::hint(super::super::bindings::Action::Escape),
    ],
    commands: &[("/help", "Open contextual help")],
    tips: &[
        "Target problem: no such contest or wrong mode? Esc to the composer, run the intended mode or correct its target, then retry. Targets are checked before the destination opens.",
        "Bare /export debate targets the latest debate in this room; an explicit ID after the mode still works. No such contest means no destination editor.",
        "Destination problem: path exists or not writable? Keep this editor open and change the path; Tab offers an unused filename after a collision. Existing files are never overwritten.",
        "/export room exports the room transcript and evidence; /save saves a result artifact.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Pick: HelpTopic = HelpTopic {
    id: "pick",
    title: "Participant selection",
    summary: "Enter uses the suggested eligible participants shown on screen. To choose others, type the required @names and press Enter. Other room messages remain available while selection waits.",
    keys: &[super::super::bindings::hint(
        super::super::bindings::Action::Help,
    )],
    commands: &[("/help", "Open contextual help")],
    tips: &["Esc or F1 closes help and returns to the same screen."],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static HumanStep: HelpTopic = HelpTopic {
    id: "humanstep",
    title: "Human review",
    summary: "The contest is waiting for your observation or decision. Read your pending question, answer example and the effect of /continue below.",
    keys: &[super::super::bindings::hint(
        super::super::bindings::Action::Help,
    )],
    commands: &[
        (
            "/answer <your observation or decision>",
            "Respond to the pending step using its example above",
        ),
        (
            "/continue",
            "Advance the pending step; read its consequence above",
        ),
        ("/help", "Open contextual help"),
    ],
    tips: &["Esc or F1 closes help and returns to the same screen."],
    see_also: &[HelpContext::Composer],
};

#[allow(non_upper_case_globals)]
pub static Commands: HelpTopic = HelpTopic {
    id: "commands",
    title: "Commands",
    summary: "Supported room commands and their syntax",
    keys: super::super::bindings::RECOVERY_KEYS,
    commands: &[],
    tips: &["Esc or F1 closes help and returns to the same screen."],
    see_also: &[HelpContext::Composer],
};

#[allow(non_upper_case_globals)]
pub static Settings: HelpTopic = HelpTopic {
    id: "settings",
    title: "Settings (/set)",
    summary: "Current room values, valid ranges and scope. Use /set NAME VALUE to change the next contest.",
    keys: super::super::bindings::RECOVERY_KEYS,
    commands: &[],
    tips: &["Esc or F1 closes help and returns to the same screen."],
    see_also: &[HelpContext::Composer],
};

#[allow(non_upper_case_globals)]
pub static Sessions: HelpTopic = HelpTopic {
    id: "sessions",
    title: "Sessions",
    summary: "From the room, list saved sessions with /sessions or Ctrl+P then Sessions. While browsing, Up/Down selects and PgUp/PgDn moves eight rows; Enter switches a healthy session only when work, acknowledgement and plans are idle. Press r to rename (Left/Right/Home/End moves the cursor, Delete removes the next character, Enter saves, Esc cancels; empty names are refused). Press d or Delete to delete: Keep is selected first; Up/Down, Left/Right or Tab changes the deletion choice. Conversation deletion keeps saved files; a separate option also removes session directory files. Exports elsewhere stay at their chosen paths. Session spend is retained. Switch rooms before deleting the currently open session. Finish or /stop active work and cancel pending plans first. Drafts stay with their session while this app is open. While browsing, Esc or q closes without switching. During rename, q is name text; Esc cancels renaming.",
    keys: super::super::bindings::RECOVERY_KEYS,
    commands: &[("/sessions", "List and switch sessions")],
    tips: &["Esc or F1 closes help and returns to the same screen."],
    see_also: &[HelpContext::Composer],
};

#[allow(non_upper_case_globals)]
pub static GuidedMenus: HelpTopic = HelpTopic {
    id: "guided-menus",
    title: "Guided menus and expert mode",
    summary: "Choose Build a plan, Break something or Just chat. Arrows and Enter select; numbers and displayed letters choose directly. Enter the requested material, then choose everyone or type member names. Normal cost approval still applies. Esc goes back at each step, and opens plain chat at the first screen. After every contest, Now what? saves the result and offers follow-ups in fresh context. Its leave option returns to the start menu (guided) or prompt (expert). Ctrl+G controls both menu forms.",
    keys: &[
        ("Enter", "Choose / next / start"),
        ("Esc", "Back / plain chat"),
        ("Ctrl+G", "Toggle expert mode"),
        ("F1", "Open help"),
        ("?", "Help outside text fields"),
        ("Tab", "Result action menu: expand compact options"),
        ("q", "Root: quit (draft: confirm); submenu: back"),
        (
            "Ctrl+C",
            "Cancel work or plan; otherwise quit (draft: confirm)",
        ),
    ],
    commands: &[
        ("$", "Every mode, grouped by purpose"),
        ("normal prompt", "Type @ for recipients"),
        ("--expert / --guided", "Override the saved menu preference"),
    ],
    tips: &[
        "Now what? groups Keep going and Finish. Its displayed w choice writes or revises the PRD, with the original question, current plan and fixed, surviving or accepted findings in fresh context. The private session chain manifest survives quit and resume; new startup plans create separate chains.",
        "$, @ and / switch to the normal prompt. Ctrl+P opens commands; F1 and ? open help and return to the same menu. Ctrl+G persists the preference. After three completed contests, the expert offer appears once; every answer dismisses it permanently.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Composer, HelpContext::Palette],
};

#[allow(non_upper_case_globals)]
pub static AdmissionWaiting: HelpTopic = HelpTopic {
    id: "admission-wait",
    title: "Waiting for acknowledgement",
    summary: "Your request was sent and Squad is waiting for the room to acknowledge it. Keep waiting is the default. Submission is paused so the request cannot be sent twice. In the ordinary composer you can still edit your next draft; a pending plan dialog blocks editing. Ctrl+C cancels an ordinary pending request and keeps this room open. An idle price-quote request instead follows the normal quit and discard-confirmation path.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Help),
        (
            super::super::bindings::hint(super::super::bindings::Action::Quit).0,
            "Ordinary request: cancel; idle quote: quit (draft: confirm)",
        ),
    ],
    commands: &[],
    tips: &[
        "If the room stops responding, quit and reopen the same session with squad -r. Inspect its history before sending again; do not assume an unacknowledged request was unbilled.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Confirm, HelpContext::Sessions],
};

#[allow(non_upper_case_globals)]
pub static ResultReader: HelpTopic = HelpTopic {
    id: "read-result",
    title: "Read the result",
    summary: "You are reading the retained result inside its action menu. Up/Down or j and k scroll one line; PageUp/PageDown move one page; Home or g goes to the start, End or G to the end. The footer shows position and the end of the document. Technical run details are hidden initially; use the details toggle to read identifiers, provenance and export commands. Toggle back to restore your result position. Esc from details returns to the result; Esc or v from the result returns to the same options. q leaves the result for the start menu or room. Ctrl+C cancels work or a pending plan first; otherwise quits, with draft confirmation.",
    keys: &[
        crate::help::bindings::hint(crate::help::bindings::Action::ResultDetails),
        ("Up", "Read earlier lines"),
        ("Down", "Read later lines"),
        ("PgUp", "Read the previous page"),
        ("PgDn", "Read the next page"),
        ("Home", "Start of document (also g)"),
        ("g", "Start of document"),
        ("End", "End of document (also G)"),
        ("G", "End of document"),
        ("Esc", "Details: back to result; result: back to options"),
        ("F1", "Help"),
        (
            "Ctrl+C",
            "Cancel work or plan; otherwise quit (draft: confirm)",
        ),
    ],
    commands: &[],
    tips: &[
        "The saved file and exports retain the complete result and technical details. The details toggle only changes this reader and never starts provider work.",
        "If no readable result is retained, return with Esc and inspect its failure or save/export options. Reading and opening help never starts another contest.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::ResultMenu, HelpContext::Reports],
};

#[allow(non_upper_case_globals)]
pub static ThemePicker: HelpTopic = HelpTopic {
    id: "theme-picker",
    title: "Choose a theme",
    summary: "Choose how the room looks. Up/Down previews the highlighted theme. Enter keeps it; Esc or q restores the previous theme. Close help to return to the same preview and selection. Ctrl+C cancels work or a pending plan first; otherwise quits, with draft confirmation.",
    keys: &[
        ("Up", "Preview the previous theme"),
        ("Down", "Preview the next theme"),
        ("Enter", "Keep the previewed theme"),
        ("Esc", "Restore the previous theme (also q)"),
        ("q", "Restore the previous theme"),
        ("F1", "Help"),
        (
            "Ctrl+C",
            "Cancel work or plan; otherwise quit (draft: confirm)",
        ),
    ],
    commands: &[("/theme", "Open theme selection")],
    tips: &[
        "If a custom theme cannot load, choose a built-in theme or Esc to restore the previous one. Repair the custom theme file before trying it again.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Commands],
};

#[allow(non_upper_case_globals)]
pub static StatusDetails: HelpTopic = HelpTopic {
    id: "status-details",
    title: "Status details",
    summary: "Read the current session, saved material and call status. Up/Down and PgUp/PgDn scroll the details. Esc closes the details and returns to the room; help closes back to the same status and scroll position. No work starts here.",
    keys: &[
        ("Up", "Scroll up"),
        ("Down", "Scroll down"),
        ("PgUp", "Previous page"),
        ("PgDn", "Next page"),
        ("Esc", "Close details"),
        ("F1", "Help"),
    ],
    commands: &[],
    tips: &[
        "If work failed, read its cause and use the offered recovery choices after closing this view. For a missing result, return to the room and select its saved result. Opening these details never retries a call.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::ResultReader, HelpContext::Error],
};

#[allow(non_upper_case_globals)]
pub static PatchRunning: HelpTopic = HelpTopic {
    id: "patch_running",
    title: "Patch in progress",
    summary: "A member is revising the saved plan against the finding ledger, recording which findings are fixed or accepted. A reply usually takes seconds to a few minutes; the room shows elapsed time and provider retries. Wait for the patched plan and its next-step menu.",
    keys: &[
        ("Enter", "Empty composer: keep waiting; text: submit"),
        ("Esc", "Dismiss overlays first, then stop active reply"),
        ("F1", "Help"),
        ("Ctrl+C", "Cancel active work"),
    ],
    commands: &[("/stop", "Stop the patch")],
    tips: &[
        "You can read earlier replies while the patch runs. Completed evidence remains saved if you stop.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Composer, HelpContext::BlowItUp],
};

#[allow(non_upper_case_globals)]
pub static FreeQuota: HelpTopic = HelpTopic {
    id: "free-quota",
    title: "Account free quota exhausted",
    summary: "The account free quota is exhausted until the displayed reset. Your saved session and any paid quote are kept while you read help. Close help before choosing an action.",
    keys: &[
        (
            "Enter",
            "When idle: exit now; wait and resume the saved session later",
        ),
        (
            "p",
            "Review paid switching; requests a quote without approval",
        ),
        (
            "c",
            "Approve only the exact displayed paid quote after reading every page",
        ),
        (
            "Esc",
            "Close help; on the quota screen stay without quitting",
        ),
        (
            "q",
            "Quit when idle; cancel active work first and keep the room open",
        ),
        (
            "Ctrl+C",
            "Quit when idle; cancel active work first and keep the room open",
        ),
        (
            "b",
            "Back to the room, saved result and recovery; quota stays in force",
        ),
        ("Up", "Scroll the quote up"),
        ("Down", "Scroll the quote down"),
        ("PgUp", "Read the previous quote page"),
        ("PgDn", "Read the next quote page"),
        ("Home", "Start of quote"),
        ("End", "End of quote; skipped pages still need reading"),
        ("F1", "Open or close quota help"),
    ],
    commands: &[],
    tips: &[
        "If work is still active, Enter also cancels it first and keeps the room open. Unsaved text uses the normal discard confirmation.",
        "Reviewing a quote does not spend money. Paid approval is checked against that exact quote and the session spending limit.",
        "Esc never quits, changes the saved session, or approves paid switching.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Confirm],
};
