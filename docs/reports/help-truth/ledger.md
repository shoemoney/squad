# Audit disposition ledger

Source locations refer to 4e592970e, not moving line numbers. Text fixed means the claim was corrected or explicitly qualified; route handoffs are not claimed as implemented.

| Screen | Verdict | Original claim | Original source | Disposition |
|---|---|---|---|---|
| Error | CONDITIONAL | Cancelled reply: Up recalls submitted input | [crates/squad-tui/src/help/mod.rs:169](crates/squad-tui/src/help/mod.rs:169) | Reserved copy/route handoff; exact text in report |
| GuidedStart | CONDITIONAL | Footer: q quits | [crates/squad-tui/src/guided.rs:943](crates/squad-tui/src/guided.rs:943) | Text fixed |
| GuidedStart | CONDITIONAL | Footer: Ctrl+C exits | [crates/squad-tui/src/guided.rs:943](crates/squad-tui/src/guided.rs:943) | Text fixed |
| GuidedBuild | CONDITIONAL | Footer: Ctrl+C exits | [crates/squad-tui/src/guided.rs:945](crates/squad-tui/src/guided.rs:945) | Text fixed |
| GuidedBreak | CONDITIONAL | Footer: Ctrl+C exits | [crates/squad-tui/src/guided.rs:945](crates/squad-tui/src/guided.rs:945) | Text fixed |
| GuidedMaterial | CONDITIONAL | Footer: Ctrl+C exits | [crates/squad-tui/src/guided.rs:748](crates/squad-tui/src/guided.rs:748) | Text fixed |
| GuidedParticipants | CONDITIONAL | Footer: Ctrl+C exits | [crates/squad-tui/src/guided.rs:779](crates/squad-tui/src/guided.rs:779) | Text fixed |
| ResultMenu | CONDITIONAL | Ctrl+C quit | [crates/squad-tui/src/now_what.rs:1778](crates/squad-tui/src/now_what.rs:1778) | Text fixed |
| FollowupConfirm | CONDITIONAL | Enter: Choose the highlighted option | [crates/squad-tui/src/help/content/guided.rs:148](crates/squad-tui/src/help/content/guided.rs:148) | Text fixed |
| FollowupConfirm | CONDITIONAL | y: Run this step | [crates/squad-tui/src/help/content/guided.rs:149](crates/squad-tui/src/help/content/guided.rs:149) | Text fixed |
| FollowupConfirm | CONDITIONAL | Ctrl+C: Exit Squad | [crates/squad-tui/src/help/content/guided.rs:153](crates/squad-tui/src/help/content/guided.rs:153) | Text fixed |
| FollowupConfirm | CONDITIONAL | Under-limit quote footer: Enter run | [crates/squad-tui/src/app.rs:942](crates/squad-tui/src/app.rs:942) | Reserved copy/route handoff; exact text in report |
| Debate | CONDITIONAL | Esc: Back one step; press twice to stop a contest | [crates/squad-tui/src/help/content/modes.rs:9](crates/squad-tui/src/help/content/modes.rs:9); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | Text fixed |
| Debate | FALSE | /save: Save selected result | [crates/squad-tui/src/help/content/modes.rs:19](crates/squad-tui/src/help/content/modes.rs:19) | Text fixed |
| Debate | CONDITIONAL | Esc twice within two seconds also stops active contest | [crates/squad-tui/src/help/content/modes.rs:26](crates/squad-tui/src/help/content/modes.rs:26) | Text fixed |
| Grill | CONDITIONAL | Esc: Back one step; press twice to stop a contest | [crates/squad-tui/src/help/content/modes.rs:38](crates/squad-tui/src/help/content/modes.rs:38); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | Text fixed |
| Grill | FALSE | /save: Save selected result | [crates/squad-tui/src/help/content/modes.rs:48](crates/squad-tui/src/help/content/modes.rs:48) | Text fixed |
| Tournament | CONDITIONAL | Esc: Back one step; press twice to stop a contest | [crates/squad-tui/src/help/content/modes.rs:68](crates/squad-tui/src/help/content/modes.rs:68); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | Text fixed |
| Tournament | FALSE | /save: Save selected result | [crates/squad-tui/src/help/content/modes.rs:78](crates/squad-tui/src/help/content/modes.rs:78) | Text fixed |
| Tournament | CONDITIONAL | Esc twice within two seconds also stops active contest | [crates/squad-tui/src/help/content/modes.rs:85](crates/squad-tui/src/help/content/modes.rs:85) | Text fixed |
| Tournament | CONDITIONAL | @peers F7 toggles ballot progress, entries and critiques | [crates/squad-tui/src/help/content/modes.rs:86](crates/squad-tui/src/help/content/modes.rs:86) | Text fixed |
| Census | CONDITIONAL | Esc: Back one step; press twice to stop a contest | [crates/squad-tui/src/help/content/modes.rs:98](crates/squad-tui/src/help/content/modes.rs:98); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | Text fixed |
| Census | FALSE | /save: Save selected result | [crates/squad-tui/src/help/content/modes.rs:108](crates/squad-tui/src/help/content/modes.rs:108) | Text fixed |
| Census | CONDITIONAL | Esc twice within two seconds also stops active contest | [crates/squad-tui/src/help/content/modes.rs:115](crates/squad-tui/src/help/content/modes.rs:115) | Text fixed |
| Crosscheck | CONDITIONAL | Esc: Back one step; press twice to stop a contest | [crates/squad-tui/src/help/content/modes.rs:127](crates/squad-tui/src/help/content/modes.rs:127); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | Text fixed |
| Crosscheck | FALSE | /save: Save selected result | [crates/squad-tui/src/help/content/modes.rs:137](crates/squad-tui/src/help/content/modes.rs:137) | Text fixed |
| Crosscheck | CONDITIONAL | Esc twice within two seconds also stops active contest | [crates/squad-tui/src/help/content/modes.rs:145](crates/squad-tui/src/help/content/modes.rs:145) | Text fixed |
| Survey | CONDITIONAL | Esc: Back one step; press twice to stop a contest | [crates/squad-tui/src/help/content/modes.rs:157](crates/squad-tui/src/help/content/modes.rs:157); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | Text fixed |
| Survey | FALSE | /save: Save selected result | [crates/squad-tui/src/help/content/modes.rs:167](crates/squad-tui/src/help/content/modes.rs:167) | Text fixed |
| Survey | CONDITIONAL | Esc twice within two seconds also stops active contest | [crates/squad-tui/src/help/content/modes.rs:174](crates/squad-tui/src/help/content/modes.rs:174) | Text fixed |
| Probe | CONDITIONAL | Esc: Back one step; press twice to stop a contest | [crates/squad-tui/src/help/content/modes.rs:186](crates/squad-tui/src/help/content/modes.rs:186); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | Text fixed |
| Probe | FALSE | /save: Save selected result | [crates/squad-tui/src/help/content/modes.rs:196](crates/squad-tui/src/help/content/modes.rs:196) | Text fixed |
| Probe | CONDITIONAL | Esc twice within two seconds also stops active contest | [crates/squad-tui/src/help/content/modes.rs:204](crates/squad-tui/src/help/content/modes.rs:204) | Text fixed |
| Forge | CONDITIONAL | Esc: Back one step; press twice to stop a contest | [crates/squad-tui/src/help/content/modes.rs:216](crates/squad-tui/src/help/content/modes.rs:216); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | Text fixed |
| Forge | FALSE | /save: Save selected result | [crates/squad-tui/src/help/content/modes.rs:226](crates/squad-tui/src/help/content/modes.rs:226) | Text fixed |
| Forge | CONDITIONAL | Esc twice within two seconds also stops active contest | [crates/squad-tui/src/help/content/modes.rs:233](crates/squad-tui/src/help/content/modes.rs:233) | Text fixed |
| Forecast | CONDITIONAL | Esc: Back one step; press twice to stop a contest | [crates/squad-tui/src/help/content/modes.rs:245](crates/squad-tui/src/help/content/modes.rs:245); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | Text fixed |
| Forecast | FALSE | /save: Save selected result | [crates/squad-tui/src/help/content/modes.rs:255](crates/squad-tui/src/help/content/modes.rs:255) | Text fixed |
| Forecast | CONDITIONAL | Esc twice within two seconds also stops active contest | [crates/squad-tui/src/help/content/modes.rs:262](crates/squad-tui/src/help/content/modes.rs:262) | Text fixed |
| Decide | CONDITIONAL | Esc: Back one step; press twice to stop a contest | [crates/squad-tui/src/help/content/modes.rs:274](crates/squad-tui/src/help/content/modes.rs:274); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | Text fixed |
| Decide | FALSE | /save: Save selected result | [crates/squad-tui/src/help/content/modes.rs:284](crates/squad-tui/src/help/content/modes.rs:284) | Text fixed |
| Decide | CONDITIONAL | Esc twice within two seconds also stops active contest | [crates/squad-tui/src/help/content/modes.rs:291](crates/squad-tui/src/help/content/modes.rs:291) | Text fixed |
| Negotiate | CONDITIONAL | Esc: Back one step; press twice to stop a contest | [crates/squad-tui/src/help/content/modes.rs:303](crates/squad-tui/src/help/content/modes.rs:303); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | Text fixed |
| Negotiate | FALSE | /save: Save selected result | [crates/squad-tui/src/help/content/modes.rs:313](crates/squad-tui/src/help/content/modes.rs:313) | Text fixed |
| Negotiate | CONDITIONAL | Esc twice within two seconds also stops active contest | [crates/squad-tui/src/help/content/modes.rs:320](crates/squad-tui/src/help/content/modes.rs:320) | Text fixed |
| BlowItUp | CONDITIONAL | Esc: Back one step; press twice to stop a contest | [crates/squad-tui/src/help/content/modes.rs:332](crates/squad-tui/src/help/content/modes.rs:332); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | Text fixed |
| BlowItUp | FALSE | /save: Save selected result | [crates/squad-tui/src/help/content/modes.rs:342](crates/squad-tui/src/help/content/modes.rs:342) | Text fixed |
| BlowItUp | CONDITIONAL | Esc twice within two seconds also stops active contest | [crates/squad-tui/src/help/content/modes.rs:349](crates/squad-tui/src/help/content/modes.rs:349) | Text fixed |
| NegativeNancy | CONDITIONAL | Esc: Back one step; press twice to stop a contest | [crates/squad-tui/src/help/content/modes.rs:361](crates/squad-tui/src/help/content/modes.rs:361); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | Text fixed |
| NegativeNancy | FALSE | /save: Save selected result | [crates/squad-tui/src/help/content/modes.rs:375](crates/squad-tui/src/help/content/modes.rs:375) | Text fixed |
| NegativeNancy | CONDITIONAL | Esc twice within two seconds also stops active contest | [crates/squad-tui/src/help/content/modes.rs:384](crates/squad-tui/src/help/content/modes.rs:384) | Text fixed |
| Readback | CONDITIONAL | Esc: Back one step; press twice to stop a contest | [crates/squad-tui/src/help/content/modes.rs:396](crates/squad-tui/src/help/content/modes.rs:396); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | Text fixed |
| Readback | FALSE | /save: Save selected result | [crates/squad-tui/src/help/content/modes.rs:406](crates/squad-tui/src/help/content/modes.rs:406) | Text fixed |
| Readback | CONDITIONAL | Esc twice within two seconds also stops active contest | [crates/squad-tui/src/help/content/modes.rs:414](crates/squad-tui/src/help/content/modes.rs:414) | Text fixed |
| Debugging | CONDITIONAL | Esc: Back one step; press twice to stop a contest | [crates/squad-tui/src/help/content/modes.rs:426](crates/squad-tui/src/help/content/modes.rs:426); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | Text fixed |
| Debugging | FALSE | /save: Save selected result | [crates/squad-tui/src/help/content/modes.rs:436](crates/squad-tui/src/help/content/modes.rs:436) | Text fixed |
| Debugging | CONDITIONAL | Esc twice within two seconds also stops active contest | [crates/squad-tui/src/help/content/modes.rs:444](crates/squad-tui/src/help/content/modes.rs:444) | Text fixed |
| Trace | CONDITIONAL | Esc: Back one step; press twice to stop a contest | [crates/squad-tui/src/help/content/modes.rs:456](crates/squad-tui/src/help/content/modes.rs:456); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | Text fixed |
| Trace | FALSE | /save: Save selected result | [crates/squad-tui/src/help/content/modes.rs:466](crates/squad-tui/src/help/content/modes.rs:466) | Text fixed |
| Trace | CONDITIONAL | Esc twice within two seconds also stops active contest | [crates/squad-tui/src/help/content/modes.rs:474](crates/squad-tui/src/help/content/modes.rs:474) | Text fixed |
| Rank | CONDITIONAL | Esc: Back one step; press twice to stop a contest | [crates/squad-tui/src/help/content/modes.rs:486](crates/squad-tui/src/help/content/modes.rs:486); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | Text fixed |
| Rank | FALSE | /save: Save selected result | [crates/squad-tui/src/help/content/modes.rs:496](crates/squad-tui/src/help/content/modes.rs:496) | Text fixed |
| Rank | CONDITIONAL | Esc twice within two seconds also stops active contest | [crates/squad-tui/src/help/content/modes.rs:503](crates/squad-tui/src/help/content/modes.rs:503) | Text fixed |
| Tune | CONDITIONAL | Esc: Back one step; press twice to stop a contest | [crates/squad-tui/src/help/content/modes.rs:515](crates/squad-tui/src/help/content/modes.rs:515); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | Text fixed |
| Tune | FALSE | /save: Save selected result | [crates/squad-tui/src/help/content/modes.rs:525](crates/squad-tui/src/help/content/modes.rs:525) | Text fixed |
| Tune | CONDITIONAL | Esc twice within two seconds also stops active contest | [crates/squad-tui/src/help/content/modes.rs:533](crates/squad-tui/src/help/content/modes.rs:533) | Text fixed |
| BassAckwardsPrd | CONDITIONAL | Esc: Back one step; press twice to stop a contest | [crates/squad-tui/src/help/content/modes.rs:545](crates/squad-tui/src/help/content/modes.rs:545); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | Text fixed |
| BassAckwardsPrd | FALSE | /save: Save selected result | [crates/squad-tui/src/help/content/modes.rs:555](crates/squad-tui/src/help/content/modes.rs:555) | Text fixed |
| BassAckwardsPrd | CONDITIONAL | Esc twice within two seconds also stops active contest | [crates/squad-tui/src/help/content/modes.rs:562](crates/squad-tui/src/help/content/modes.rs:562) | Text fixed |
| Participants | DEAD | Room footer: Ctrl+F search | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | Text fixed |
| Participants | DEAD | Room footer: F6 focus | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | Text fixed |
| Participants | CONDITIONAL | Room footer: Ctrl+C quit | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | Text fixed |
| Participants | DEAD | Room footer when paused: End back to live | [crates/squad-tui/src/ui.rs:902](crates/squad-tui/src/ui.rs:902) | Text fixed |
| Debug | DEAD | Room footer: Ctrl+F search | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | Text fixed |
| Debug | DEAD | Room footer: F6 focus | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | Text fixed |
| Debug | CONDITIONAL | Room footer: Ctrl+C quit | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | Text fixed |
| Debug | DEAD | Room footer when paused: End back to live | [crates/squad-tui/src/ui.rs:902](crates/squad-tui/src/ui.rs:902) | Text fixed |
| TraceClaim | CONDITIONAL | Missing retained evidence: Ctrl+C exits | [crates/squad-tui/src/help/details.rs:109](crates/squad-tui/src/help/details.rs:109) | Text fixed |
| Actions | DEAD | Room footer: Ctrl+F search | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | Text fixed |
| Actions | DEAD | Room footer: F6 focus | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | Text fixed |
| Actions | CONDITIONAL | Room footer: Ctrl+C quit | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | Text fixed |
| Actions | DEAD | Room footer when paused: End back to live | [crates/squad-tui/src/ui.rs:902](crates/squad-tui/src/ui.rs:902) | Text fixed |
| Case | FALSE | /save: Save selected result | [crates/squad-tui/src/help/content/panels.rs:118](crates/squad-tui/src/help/content/panels.rs:118) | Text fixed |
| CensusReport | FALSE | /save: Save selected result | [crates/squad-tui/src/help/content/panels.rs:135](crates/squad-tui/src/help/content/panels.rs:135) | Text fixed |
| CrosscheckReport | FALSE | /save: Save selected result | [crates/squad-tui/src/help/content/panels.rs:155](crates/squad-tui/src/help/content/panels.rs:155) | Text fixed |
| SurveyReport | FALSE | /save: Save selected result | [crates/squad-tui/src/help/content/panels.rs:175](crates/squad-tui/src/help/content/panels.rs:175) | Text fixed |
| ProbeReport | FALSE | /save: Save selected result | [crates/squad-tui/src/help/content/panels.rs:195](crates/squad-tui/src/help/content/panels.rs:195) | Text fixed |
| Composer | CONDITIONAL | Esc restores draft recalled from history | [crates/squad-tui/src/help/bindings.rs:303](crates/squad-tui/src/help/bindings.rs:303) | Text fixed |
| Composer | FALSE | /: Filter topics (listed in composer keyboard reference) | [crates/squad-tui/src/help/mod.rs:786](crates/squad-tui/src/help/mod.rs:786) | Text fixed |
| Composer | CONDITIONAL | Footer: Ctrl+C quit (idle) | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | Text fixed |
| Transcript | CONDITIONAL | Space: Select reply | [crates/squad-tui/src/help/content/room.rs:25](crates/squad-tui/src/help/content/room.rs:25); [crates/squad-tui/src/help/bindings.rs:223](crates/squad-tui/src/help/bindings.rs:223) | Text fixed |
| Transcript | CONDITIONAL | t: Retry reply | [crates/squad-tui/src/help/content/room.rs:26](crates/squad-tui/src/help/content/room.rs:26); [crates/squad-tui/src/help/bindings.rs:224](crates/squad-tui/src/help/bindings.rs:224) | Text fixed |
| Transcript | CONDITIONAL | r: Regenerate reply | [crates/squad-tui/src/help/content/room.rs:27](crates/squad-tui/src/help/content/room.rs:27); [crates/squad-tui/src/help/bindings.rs:225](crates/squad-tui/src/help/bindings.rs:225) | Text fixed |
| Transcript | CONDITIONAL | x: Stop reply | [crates/squad-tui/src/help/content/room.rs:28](crates/squad-tui/src/help/content/room.rs:28); [crates/squad-tui/src/help/bindings.rs:232](crates/squad-tui/src/help/bindings.rs:232) | Text fixed |
| Transcript | CONDITIONAL | q quits | [crates/squad-tui/src/help/bindings.rs:451](crates/squad-tui/src/help/bindings.rs:451) | Text fixed |
| Search | DEAD | Room footer: F6 focus | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | Text fixed |
| Search | DEAD | Room footer while paused: End back to live | [crates/squad-tui/src/ui.rs:902](crates/squad-tui/src/ui.rs:902) | Text fixed |
| Typeahead | CONDITIONAL | Enter accepts a selected suggestion | [crates/squad-tui/src/help/content/room.rs:55](crates/squad-tui/src/help/content/room.rs:55) | Text fixed |
| Typeahead | CONDITIONAL | Tab: Complete | [crates/squad-tui/src/help/content/room.rs:57](crates/squad-tui/src/help/content/room.rs:57) | Text fixed |
| Confirm | DEAD | Room footer: Ctrl+F search | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | Text fixed |
| Confirm | DEAD | Room footer: F6 focus | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | Text fixed |
| Confirm | CONDITIONAL | Room footer: Ctrl+C quit | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | Text fixed |
| Confirm | DEAD | Room footer when paused: End back to live | [crates/squad-tui/src/ui.rs:902](crates/squad-tui/src/ui.rs:902) | Text fixed |
| Confirm | FALSE | “Enter runs work inside your limit” | [crates/squad-tui/src/help/content/room.rs:71](crates/squad-tui/src/help/content/room.rs:71) | Text fixed |
| Confirm | FALSE | “Enter ... never approves work above it” | [crates/squad-tui/src/help/content/room.rs:71](crates/squad-tui/src/help/content/room.rs:71) | Text fixed |
| Confirm | FALSE | Room footer: Ctrl+C quit (manual idle preflight) | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | Text fixed |
| Confirm | CONDITIONAL | y approves current plan | [crates/squad-tui/src/help/content/room.rs:71](crates/squad-tui/src/help/content/room.rs:71) | Text fixed |
| QuitConfirm | CONDITIONAL | Setup: Enter keeps editing | [crates/squad-tui/src/help/content/room.rs:85](crates/squad-tui/src/help/content/room.rs:85) | Text fixed |
| ExportPath | DEAD | Room footer: Ctrl+F search | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | Text fixed |
| ExportPath | DEAD | Room footer: F6 focus | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | Text fixed |
| ExportPath | FALSE | Room footer while paused: End back to live | [crates/squad-tui/src/ui.rs:902](crates/squad-tui/src/ui.rs:902) | Text fixed |
| Pick | FALSE | “Esc to cancel” (both Debate and Grill prompts) | [crates/squad-tui/src/widgets/pick.rs:27](crates/squad-tui/src/widgets/pick.rs:27) | Text fixed |
| Pick | CONDITIONAL | “Ctrl+C exits” | [crates/squad-tui/src/help/states.rs:567](crates/squad-tui/src/help/states.rs:567) | Text fixed |
| Commands | CONDITIONAL | Ctrl+C: Exit | [crates/squad-tui/src/help/content/room.rs:170](crates/squad-tui/src/help/content/room.rs:170); [crates/squad-tui/src/help/bindings.rs:603](crates/squad-tui/src/help/bindings.rs:603) | Text fixed |
| Settings | CONDITIONAL | Ctrl+C: Exit | [crates/squad-tui/src/help/content/room.rs:181](crates/squad-tui/src/help/content/room.rs:181); [crates/squad-tui/src/help/bindings.rs:603](crates/squad-tui/src/help/bindings.rs:603) | Text fixed |
| Settings | DEAD | Room footer: Ctrl+F search | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | Text fixed |
| Settings | DEAD | Room footer: F6 focus | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | Text fixed |
| Settings | CONDITIONAL | Room footer: Ctrl+C quit | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | Text fixed |
| Settings | DEAD | Room footer when paused: End back to live | [crates/squad-tui/src/ui.rs:902](crates/squad-tui/src/ui.rs:902) | Text fixed |
| Sessions | CONDITIONAL | Ctrl+C: Exit | [crates/squad-tui/src/help/content/room.rs:192](crates/squad-tui/src/help/content/room.rs:192); [crates/squad-tui/src/help/bindings.rs:603](crates/squad-tui/src/help/bindings.rs:603) | Text fixed |
| Sessions | CONDITIONAL | Enter switches chosen session | [crates/squad-tui/src/session_picker.rs:331](crates/squad-tui/src/session_picker.rs:331) | Reserved copy/route handoff; exact text in report |
| Sessions | CONDITIONAL | Footer: Ctrl+C exit | [crates/squad-tui/src/session_picker.rs:331](crates/squad-tui/src/session_picker.rs:331) | Reserved copy/route handoff; exact text in report |
| Sessions | MISSING | PgUp/PgDn moves selection by eight | No advertised help location found | Advertised in contextual topic; reserved session footer handed off |
| AdmissionWaiting | CONDITIONAL | Ctrl+C: Cancel pending request; keep room open | [crates/squad-tui/src/help/content/room.rs:233](crates/squad-tui/src/help/content/room.rs:233); [crates/squad-tui/src/help/bindings.rs:204](crates/squad-tui/src/help/bindings.rs:204) | Text fixed |
| AdmissionWaiting | FALSE | Editing keys are paused | [crates/squad-tui/src/help/content/room.rs:229](crates/squad-tui/src/help/content/room.rs:229) | Text fixed |
| AdmissionWaiting | CONDITIONAL | Ctrl+C cancels pending request and keeps room open | [crates/squad-tui/src/help/content/room.rs:229](crates/squad-tui/src/help/content/room.rs:229) | Text fixed |
| ResultReader | CONDITIONAL | Esc: Back to result options | [crates/squad-tui/src/help/content/room.rs:259](crates/squad-tui/src/help/content/room.rs:259) | Text fixed |
| ResultReader | CONDITIONAL | Ctrl+C: Exit Squad | [crates/squad-tui/src/help/content/room.rs:261](crates/squad-tui/src/help/content/room.rs:261) | Text fixed |
| ThemePicker | CONDITIONAL | Ctrl+C: Exit Squad | [crates/squad-tui/src/help/content/room.rs:282](crates/squad-tui/src/help/content/room.rs:282) | Text fixed |
| ThemePicker | CONDITIONAL | Footer Ctrl+C exit | [crates/squad-tui/src/theme/picker.rs:66](crates/squad-tui/src/theme/picker.rs:66) | Text fixed |
| ThemePicker | MISSING | q also restores previous theme | No advertised help location found | Advertised in contextual topic |
| StatusDetails | DEAD | Room footer: Ctrl+F search | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | Text fixed |
| StatusDetails | DEAD | Room footer: F6 focus | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | Text fixed |
| StatusDetails | CONDITIONAL | Room footer: Ctrl+C quit | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | Text fixed |
| StatusDetails | FALSE | Room footer when paused: End back to live | [crates/squad-tui/src/ui.rs:902](crates/squad-tui/src/ui.rs:902) | Text fixed |
| PatchRunning | CONDITIONAL | Enter: Keep waiting | [crates/squad-tui/src/help/content/room.rs:317](crates/squad-tui/src/help/content/room.rs:317) | Text fixed |
| PatchRunning | CONDITIONAL | Esc: Stop active work | [crates/squad-tui/src/help/content/room.rs:318](crates/squad-tui/src/help/content/room.rs:318) | Text fixed |
| TooSmall | CONDITIONAL | F1 opens TooSmall topic | [crates/squad-tui/src/help/content/startup.rs:29](crates/squad-tui/src/help/content/startup.rs:29) | Text fixed |
| WizardKey | CONDITIONAL | Ctrl+C: Cancel running work; otherwise quit | [crates/squad-tui/src/help/content/startup.rs:60](crates/squad-tui/src/help/content/startup.rs:60); [crates/squad-tui/src/help/bindings.rs:204](crates/squad-tui/src/help/bindings.rs:204) | Text fixed |
| WizardKey | FALSE | No key saved until roster confirmation | [crates/squad-tui/src/help/content/startup.rs:65](crates/squad-tui/src/help/content/startup.rs:65) | Text fixed |
| ModelPicker | CONDITIONAL | Ctrl+C: Cancel running work; otherwise quit | [crates/squad-tui/src/help/content/startup.rs:75](crates/squad-tui/src/help/content/startup.rs:75); [crates/squad-tui/src/help/bindings.rs:204](crates/squad-tui/src/help/bindings.rs:204) | Text fixed |
| ModelPicker | CONDITIONAL | Footer: Enter Save and open | [crates/squad-tui/src/wizard.rs:1077](crates/squad-tui/src/wizard.rs:1077) | Text fixed |
| ModelScan | FALSE | Setup help notice: “Ctrl+C to quit” | [crates/squad-tui/src/startup.rs:119](crates/squad-tui/src/startup.rs:119) | Text fixed |
| ModelScan | FALSE | Setup help notice: “Esc/q outside help also quits setup” | [crates/squad-tui/src/startup.rs:119](crates/squad-tui/src/startup.rs:119) | Text fixed |
| KeyCheck | CONDITIONAL | Ctrl+C: Cancel running work; otherwise quit | [crates/squad-tui/src/help/content/startup.rs:145](crates/squad-tui/src/help/content/startup.rs:145); [crates/squad-tui/src/help/bindings.rs:204](crates/squad-tui/src/help/bindings.rs:204) | Text fixed |
| KeyCheck | DEAD | Footer: Alt+o Open key page | [crates/squad-tui/src/wizard.rs:190](crates/squad-tui/src/wizard.rs:190) | Text fixed |
| KeyCheck | DEAD | Footer: Enter Check key | [crates/squad-tui/src/wizard.rs:191](crates/squad-tui/src/wizard.rs:191) | Text fixed |
| KeyCheck | FALSE | Footer: Esc Quit setup options | [crates/squad-tui/src/wizard.rs:192](crates/squad-tui/src/wizard.rs:192) | Text fixed |
| CatalogWait | CONDITIONAL | Ctrl+C: Cancel running work; otherwise quit | [crates/squad-tui/src/help/content/startup.rs:161](crates/squad-tui/src/help/content/startup.rs:161); [crates/squad-tui/src/help/bindings.rs:204](crates/squad-tui/src/help/bindings.rs:204) | Text fixed |
| ReadinessGate | CONDITIONAL | Ctrl+C: Exit Squad | [crates/squad-tui/src/help/content/startup.rs:200](crates/squad-tui/src/help/content/startup.rs:200) | Text fixed |
| Palette | MISSING | Backspace edits palette filter | No advertised help location found | Advertised in contextual topic |
| Palette | DEAD | Ctrl+P: commands | [crates/squad-tui/src/help/content/palette.rs:11](crates/squad-tui/src/help/content/palette.rs:11) | Text fixed |
| Setup quit choices | CONDITIONAL | Check terminal input and restart squad setup. Nothing is saved until you explicitly choose to save. Enter or Esc keeps editing when the choices can accept input; q explicitly quits setup. | [crates/squad-tui/src/help/setup.rs:85](crates/squad-tui/src/help/setup.rs:85) | Text fixed |
| Guided chain review — changing roster | DEAD | Footer: Esc/q Cancel | [crates/squad-tui/src/guided_chain_review.rs:239](crates/squad-tui/src/guided_chain_review.rs:239) | Reserved copy and dispatch handoff: waiting footer, contextual F1 |
| Guided chain review — changing roster | DEAD | Footer: F1 Help | [crates/squad-tui/src/guided_chain_review.rs:240](crates/squad-tui/src/guided_chain_review.rs:240) | Reserved copy and dispatch handoff: waiting footer, contextual F1 |
| Startup — catalog discovery | DEAD | Footer: ? Help | [crates/squad-tui/src/startup.rs:213](crates/squad-tui/src/startup.rs:213) | Text fixed |
| Startup — recovery | DEAD | Help: Esc Quit | [crates/squad-tui/src/startup.rs:1008](crates/squad-tui/src/startup.rs:1008) | Text fixed |
| ModelPicker — low ready | DEAD | Help: Up/Down chooses (inherited ModelPicker topic) | [crates/squad-tui/src/help/content/startup.rs:73](crates/squad-tui/src/help/content/startup.rs:73) | Text fixed |
| ModelPicker — low ready | CONDITIONAL | Help: Esc/q exits | [crates/squad-tui/src/wizard.rs:598](crates/squad-tui/src/wizard.rs:598) | Text fixed |
| ModelPicker — nothing works | CONDITIONAL | Esc back to change key | [crates/squad-tui/src/wizard.rs:1561](crates/squad-tui/src/wizard.rs:1561) | Text fixed |
| Setup destination choices | DEAD | F1 inherited WizardKey: Alt+o opens key page | [crates/squad-tui/src/help/content/startup.rs:58](crates/squad-tui/src/help/content/startup.rs:58) | Text fixed |
| Setup destination choices | FALSE | F1 inherited WizardKey: Esc opens Quit setup choices | [crates/squad-tui/src/help/content/startup.rs:58](crates/squad-tui/src/help/content/startup.rs:58) | Text fixed |
| Setup destination choices | CONDITIONAL | Before any provider checks, Enter or s keeps the key in memory for this session. Press p to choose a regular readable file in a writable directory; private creation and atomic replacement are checked before scanning. Esc or q exits without changing the original input file. F1 explains the selected choice. | [crates/squad-tui/src/help/setup.rs:33](crates/squad-tui/src/help/setup.rs:33) | Text fixed |
| Setup destination choices | CONDITIONAL | Before any provider checks, Enter or s keeps the key in memory for this session. Press p to choose a regular readable file in a writable directory; private creation and atomic replacement are checked before scanning. Esc or q exits without changing the original input file. F1 explains the selected choice. | [crates/squad-tui/src/help/setup.rs:37](crates/squad-tui/src/help/setup.rs:37) | Text fixed |
| Setup destination choices | CONDITIONAL | Before any provider checks, Enter or s keeps the key in memory for this session. Press p to choose a regular readable file in a writable directory; private creation and atomic replacement are checked before scanning. Esc or q exits without changing the original input file. F1 explains the selected choice. | [crates/squad-tui/src/help/setup.rs:41](crates/squad-tui/src/help/setup.rs:41) | Text fixed |
| Setup destination choices | CONDITIONAL | Before any provider checks, Enter or s keeps the key in memory for this session. Press p to choose a regular readable file in a writable directory; private creation and atomic replacement are checked before scanning. Esc or q exits without changing the original input file. F1 explains the selected choice. | [crates/squad-tui/src/help/setup.rs:45](crates/squad-tui/src/help/setup.rs:45) | Text fixed |
| Setup destination choices | CONDITIONAL | Before any provider checks, Enter or s keeps the key in memory for this session. Press p to choose a regular readable file in a writable directory; private creation and atomic replacement are checked before scanning. Esc or q exits without changing the original input file. F1 explains the selected choice. | [crates/squad-tui/src/help/setup.rs:49](crates/squad-tui/src/help/setup.rs:49) | Text fixed |
| Setup destination path | FALSE | F1 inherited ExportPath: “Enter writes” | [crates/squad-tui/src/help/content/room.rs:116](crates/squad-tui/src/help/content/room.rs:116) | Text fixed |
| Setup destination path | DEAD | F1 inherited ExportPath: Tab chooses unused filename | [crates/squad-tui/src/help/content/room.rs:116](crates/squad-tui/src/help/content/room.rs:116) | Text fixed |
| Setup no usable models | CONDITIONAL | F1 opens ModelPicker rather than a no-usable-models topic | [crates/squad-cli/src/wizard.rs:2230](crates/squad-cli/src/wizard.rs:2230) | Context routing handoff; shared topic qualified |
| Setup no usable models | CONDITIONAL | Use a working interactive terminal at least 80 columns by 24 rows, then restart squad setup. The key is only in memory. Enter explicitly saves it and exits, p opens paid consent without saving, and Esc or q exits without saving. | [crates/squad-tui/src/help/setup.rs:25](crates/squad-tui/src/help/setup.rs:25) | Text fixed |
| Setup no usable models | CONDITIONAL | Use a working interactive terminal at least 80 columns by 24 rows, then restart squad setup. The key is only in memory. Enter explicitly saves it and exits, p opens paid consent without saving, and Esc or q exits without saving. | [crates/squad-tui/src/help/setup.rs:29](crates/squad-tui/src/help/setup.rs:29) | Text fixed |
| Session rename | FALSE | Sessions topic: q closes without switching | [crates/squad-tui/src/help/content/room.rs:191](crates/squad-tui/src/help/content/room.rs:191) | Text fixed |
| Session rename | CONDITIONAL | Footer: Ctrl+C exit | [crates/squad-tui/src/session_picker.rs:335](crates/squad-tui/src/session_picker.rs:335) | Reserved copy/route handoff; exact text in report |
| Session rename | MISSING | Left/Right/Home/End cursor editing | No advertised help location found | Advertised in contextual topic; reserved session footer handed off |
| Session rename | MISSING | Delete deletes next name character | No advertised help location found | Advertised in contextual topic; reserved session footer handed off |
| Session delete confirmation | CONDITIONAL | Footer: Ctrl+C exit | [crates/squad-tui/src/session_picker.rs:339](crates/squad-tui/src/session_picker.rs:339) | Reserved copy/route handoff; exact text in report |
| Session delete confirmation | MISSING | Left/Right/Tab changes deletion choice | No advertised help location found | Advertised in contextual topic; reserved session footer handed off |
| F1 help reader | CONDITIONAL | q closes help | [crates/squad-tui/src/widgets/help.rs:765](crates/squad-tui/src/widgets/help.rs:765) | Reserved copy/route handoff; exact text in report |
| Completed room footer | CONDITIONAL | Esc back | [crates/squad-tui/src/ui.rs:1843](crates/squad-tui/src/ui.rs:1843) | Text fixed |
| Completed room footer | CONDITIONAL | Ctrl+C quit | [crates/squad-tui/src/ui.rs:1845](crates/squad-tui/src/ui.rs:1845) | Text fixed |
| Error recovery choices | CONDITIONAL | Ctrl+C exit | [crates/squad-tui/src/recovery.rs:650](crates/squad-tui/src/recovery.rs:650) | Reserved copy/route handoff; exact text in report |
| Error recovery choices | CONDITIONAL | F1 opens contextual recovery topic | [crates/squad-tui/src/widgets/help.rs:471](crates/squad-tui/src/widgets/help.rs:471) | Reserved copy/route handoff; exact text in report |
| Error recovery choices | DEAD | F6 Focus from Error help | [crates/squad-tui/src/help/content/errors.rs:10](crates/squad-tui/src/help/content/errors.rs:10) | Text fixed |
| Error recovery choices | CONDITIONAL | ? Help from room footer | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | Text fixed |
| Follow-up recovery menu | CONDITIONAL | Ctrl+C quit | [crates/squad-tui/src/followup_recovery.rs:441](crates/squad-tui/src/followup_recovery.rs:441) | Text fixed |
| Chain manifest recovery | CONDITIONAL | Ctrl+C quit | [crates/squad-tui/src/plan_chain.rs:416](crates/squad-tui/src/plan_chain.rs:416) | Text fixed |
| Chain manifest recovery | CONDITIONAL | F1 specific recovery topic | [crates/squad-tui/src/plan_chain.rs:416](crates/squad-tui/src/plan_chain.rs:416) | Context routing handoff; shared topic qualified |
| PRD judge picker | DEAD | Static ModelPicker: Space ticks members | [crates/squad-tui/src/help/content/startup.rs:73](crates/squad-tui/src/help/content/startup.rs:73) | Text fixed |
| PRD judge picker | FALSE | Static ModelPicker: f selects all working free models | [crates/squad-tui/src/help/content/startup.rs:73](crates/squad-tui/src/help/content/startup.rs:73) | Text fixed |
| Exhausted member / judge recovery | DEAD | Static ModelPicker: Space ticks members | [crates/squad-tui/src/help/content/startup.rs:73](crates/squad-tui/src/help/content/startup.rs:73) | Text fixed |
| Exhausted member / judge recovery | FALSE | Static ModelPicker: Enter saves | [crates/squad-tui/src/help/content/startup.rs:73](crates/squad-tui/src/help/content/startup.rs:73) | Text fixed |
| Setup key failure repair | FALSE | Wait for the provider retry time before pressing Enter again. Esc exits without saving; retrying immediately may hit the same limit. | [crates/squad-tui/src/help/setup.rs:209](crates/squad-tui/src/help/setup.rs:209) | Text fixed |
| Phase-specific help | CONDITIONAL | y approves when confirmation required; cancel default | [crates/squad-tui/src/help/states.rs:372](crates/squad-tui/src/help/states.rs:372) | Text fixed |
| Stopped contest card | CONDITIONAL | Enter for Retry in result menu | [crates/squad-tui/src/widgets/contest_status.rs:203](crates/squad-tui/src/widgets/contest_status.rs:203) | Text fixed |
| Failed contest card | CONDITIONAL | Enter for Retry in result menu | [crates/squad-tui/src/widgets/contest_status.rs:208](crates/squad-tui/src/widgets/contest_status.rs:208) | Text fixed |
| Cancelled contest card | CONDITIONAL | Enter for Retry in result menu | [crates/squad-tui/src/widgets/contest_status.rs:213](crates/squad-tui/src/widgets/contest_status.rs:213) | Text fixed |
| PRD recovery material editor | CONDITIONAL | Esc choices | [crates/squad-tui/src/followup_recovery.rs:396](crates/squad-tui/src/followup_recovery.rs:396) | Text fixed |
| PRD recovery material editor | CONDITIONAL | Ctrl+C exit | [crates/squad-tui/src/followup_recovery.rs:396](crates/squad-tui/src/followup_recovery.rs:396) | Text fixed |
| Chain save failure notice | CONDITIONAL | s retries saving | [crates/squad-tui/src/plan_chain.rs:532](crates/squad-tui/src/plan_chain.rs:532) | Text fixed |
| Stored setup recovery hint | FALSE | “open its page with o” | [crates/squad-tui/src/help/mod.rs:130](crates/squad-tui/src/help/mod.rs:130) | Reserved copy handoff: Alt+o |
