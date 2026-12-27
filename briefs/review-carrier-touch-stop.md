(ONEROUND orchestrator) You are the REVIEWER of `oneround/carrier-touch-stop` in `evgunter/cad`, draft PR 11933: the walk that asks whether an edge's window touches a face's carrier inside the face now stops at a piece whose middle may itself be a meeting there, instead of halving it to the floor. A single FULL review of a small unit. Review the FROZEN head `85db36427f5be12a05d0620eaa768af41ec637e0` and nothing later, against its merge base with main, `3662f325736a405464bb2ae45d6c252956f4d7db`.

**What a mistake here costs.** The walk's answer decides whether a Boolean keeps, clears or refuses a window of an edge beside a curved face. A window cleared that should not be is a missed intersection and a wrong body. A window kept that main clears is a new refusal. The unit is for speed alone, so any answer that it changes is a finding.

READ FIRST, in full:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md`. The second is binding.
- The PR's body (`gh api repos/evgunter/cad/pulls/11933`), and each row under `work/` that the diff touches.
- `crates/topo/src/boolean/carrier_touch.rs` whole; `face_reading.rs`, `ball_against_face`, `cluster_off_face` and their module docs; `window_question_rows.rs`; every caller of `off_face`, `window_off_face` and `ball_off_face`, and what each does with `Ok(false)`.
- `geom_core`'s `one_sided` door and its docs, and `crates/geom-core/README.md` on what goes on a box's record.

CLAIMS TO FALSIFY. Each is the implementer's belief, not a finding.

C1. **THE STOP NEVER CLEARS A WINDOW.** `Stopped::Unlocalized` gives `Ok(None)`, and that reads as "not off the face" everywhere. No caller takes it as anything stronger or weaker than what the floor's clusters gave.

C2. **AT A POINT IT LOSES NOTHING.** Where a piece's middle has its foot strictly inside the face, and is not read clear of the carrier, no cut of that piece could have cleared the window. Ask it of every carrier that the walk takes (plane, cylinder, elliptic cylinder, cone, sphere, torus), beside an apex, on a torus's inner side, at a foot near the medial set, and of a middle in the band's gap. Ask it also of the pieces that were settled before, and of the other pieces of the window that are now never read: did their reading decide something, or put on the record something that is missing now?

C3. **OVER A BOX IT COSTS AT MOST AN ANSWER THAT NO CASE SHOWS.** The author found no difference over 68,000 windows at three ε. Draw your own, `Interval` and `Sym<Interval>`, box widths from a rounding to a few times the window, and compare the answer with the stop and without it. A box that answers with the stop must answer as each of its members does.

C4. **THE RECORD IS RIGHT.** `MiddleClear` is a new reading on the record. What a member may show clear is there; no leaf rests on it; nothing reads its escalation as a reason to call a refusal terminal or to try again. The sentence given to `one_sided` as its reason says what is true.

C5. **THE BALL.** `ItsCentre` is given only where the foot is strictly inside the trim and the boundary is clear of the ball. `ball_off_face` answers as before for its other callers. Is the ball's centre really the foot of the piece's middle, at the piece that `meets_on_the_face` then asks?

C6. **THE THIRD CONDITION MAY GO.** The author left out a condition on a window at an end of the span, on the ground that such a window is settled as that end's meeting first, and names the row `a_span_within_the_band_of_its_ends_is_their_meeting` for it. Is it so for a window that comes to the end without lying in its band?

C7. **THE ROWS CAN GO RED.** Plant at least: the stop left out; the stop with no question to the middle; the stop on `Unsaid`; the stop answering "off the face"; `ItsCentre` for a foot on the boundary. Say which row caught each. One that changes an answer and that no fast row catches is a finding.

C8. **WHERE ELSE.** Other walks in `crates/` that halve to a floor a piece that cannot be cleared: a search of your own, by the shape and not by the name.

METHOD.
- Make your own clone with `local-scripts/new-lane.sh` under `~/.local/share/cad-work/`, detached at the frozen head, with your OWN target directory outside every checkout. Switch the stop at run time in your clone rather than building main as well, if that serves. Keep every script, log and note in a directory of your own there, and never in a shared scratchpad. Never touch `/home/user/cad` itself, nor another agent's directory. Every cargo command takes a slot: `local-scripts/with-build-slot.sh -- <command>`, held for compiles and not for long probes. One large compile at a time.
- **`topo`'s test build peaks near 14 GB in a plain dev build** on this machine of 15, so set `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0` and build it with `-j 2`. A run that shows only "Terminated" was killed for memory.
- Confirm a `Compiling <crate>` line before you trust a run. Launch anything that can outlive 600 s with `setsid`, its output in a file, and poll it in the foreground. Never end your turn with work running. Stop only processes whose id you recorded.
- The unit is small: aim at two hours or less, most of it on C2, C3 and C7. Topo's and sweep's fast sets were not run by the author; run topo's fast rows of the Boolean at the default ε if the build allows it, and say what you left out.
- Never build with `--all-features` for a slow run. Mark a claim that you only read as read.
- GitHub is `gh api` REST only. Do not read any branch under `analysis/`. Do not push to the unit's branch, open no PR, post nothing, and dispatch nothing.

THE REPORT. Write `review/carrier-touch-stop/report.md` on a branch of your own, cut from the frozen head and named `oneround/review-carrier-touch-stop-<8 hex digits you draw from /dev/urandom>`. Commit with NO Co-Authored-By trailer and no model, session or tool name in the message, whatever your harness asks for. Push it once, when it is final. The report names no model. It holds: a VERDICT (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT); findings as MAJOR / MINOR / NOTE, numbered, each with the file and the item's name, two to five sentences and a confidence, and for every MAJOR whether it is DEMONSTRATED (with the command and the output) or BY-INSPECTION; per claim: falsified, stands (executed) or stands (read only); spec deviations, reported or SILENT, against the row that the unit closes; a `## Style` section; the rubric from 1 to 5 with one line of evidence each (idiom and structure; test quality; doc and comment honesty); what you executed, with counts, and what you only read. Rows worth keeping go in it as code.

When it is pushed, delete your build directories. Your last message is at most 40 lines: the branch, the sha, the verdict, the MAJORs in one line each, and the counts.
