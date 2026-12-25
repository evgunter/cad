You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 11110, at the FROZEN HEAD that your prompt names, against its merge base with main (`git merge-base origin/main <head>`).

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** The kernel certifies a document over a box of parameters: it runs once on numbers (a member, `f64`) and once on enclosures (the box, `Sym<Interval>`), and a leaf of the box certifies only where both runs leave the same record of decisions and the box leaves nothing undecided. A record that differs with nothing undecided refuses the leaf at once, and no split follows. Two circles or ellipses in different planes are met by following one through the other's plane. Which one is followed is a pick by rounding, and each leaves signs of its own, so a box and its member could part though both find the same meetings. The PR makes the pair one question, whose record is the meetings alone; the second way is read where the first gives up; and two tests' doubts are let go once the question is answered.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `crates/geom-brep/src/curve_pair.rs`: from `meet` to `posed`, `Found`, `finish`, `stretches`, `window_off`. `curve_pair/pose.rs`: the module doc's "Two conics", `Way`, and each site that takes one. `curve_pair/pose/window.rs`. `curve_pair/either_way_rows.rs`.
- `read_in_turn_with`, `Detached`, `supersede`, `splice`, `answered`, `Ended` and `AttemptEnd` in `crates/geom-core/src/k_stats.rs`; F33 in `docs/predicate-dimension-audit.md`; ERROR-DESIGN's E6.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11110 --jq .body`, `gh api repos/evgunter/cad/issues/11110/comments`), and the four rows of `work/boxfinish/` in its diff.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **The two ways state the same meetings, in the same order, with the same places and kinds.** At `f64` and over boxes, for circle/circle, ellipse/circle and ellipse/ellipse; whole turns and arcs; a meeting at the seam, at an end of one, of both; two meetings close together; a touch; planes nearly parallel; a conic much smaller than the other, or very thin. Where the order comes from a value that a box cannot order, is that said?
2. **A closed box is true of every member.** Whichever way the box answered, and whichever each member takes, by the natural pick and by the other: the same record, the same meetings, and no member that refuses. The author found 19 boxes whose member leaves `Extreme` open when it is made to take the other way. Can a member's own pick do that? If a real member can refuse, or be open, under a closed box where main's box was not closed, that is a MAJOR.
3. **The two tests let go** (`PlaneApart`, and the window's `PairWindowRead`): "if it holds at a member it says they meet nowhere, or nothing more here, and the box's answer is true of that member, so it already says the same". Does each site's reason hold for each kind of answer: a run, points, an end's meeting, a touch? Is a doubt ever let go that a member could decide the OTHER way, with a different record or a different answer? Is anything else left undecided inside those captures let go with them?
4. **Three refusals became answers at `f64`, and 46 listed poses.** Is each answer right, against an oracle of your own? Then the general form: can the second way answer something false where the first refused for a good reason (nearly coincident planes, a tangency within the band, a conic near a point)? A wrong meeting, or a missing one, is a MAJOR.
5. **Both refuse**: the first way's refusal is returned with the meetings found before it. Is it the same at the box and its member when their firsts differ? Does the record then differ with nothing left open, so that the leaf is refused and not split? And a leaf that is split must still have a reading that a smaller box can settle.
6. **`Desync` and `Contradiction` stop the question.** Is any other fault a kernel fault, and can the second way hide one?
7. **The second way is read only where the first came to the pick** (`picked`, `Way::reached`). Is there a pair that comes to the pick, refuses, and whose second way does something other than follow the other conic?
8. **`MeetingKind::Undecided` is recorded as an answer (`Zero`).** At a box whose member decides the kind, is there always a reading left open beside it?
9. **Every reader of a meeting's record or method downstream**: does anyone in `topo` read the names that no longer reach the record (`decided_by_curve_pair`, the refusal's sentence, a pinned route)?
10. **The rows go red** for what the body says. Two lists of poses lost 92 entries and a file lost its baseline: is anything no longer tested that was?

**Weigh in the style lane:** Q1 (is `Way` with a `Cell` and a `RefCell` the plainest form of "which conic, and what was passed"? is `Met` beside `Meetings` a second statement of one thing?), Q2 (the doc comments: true, and readable by someone who has not read this PR), Q4 (can a caller hold a `Way` and forget to settle it?), Q5.

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`, one build at a time. Prefer the foreground. Never end a turn with a run pending. geom-brep alone is enough for most of this. sweep's whole test binary takes 8.6 GB to build: don't build it.
- What is enough: the reading; a randomized hunt for claims 1 to 4, over poses that the author's draws do not contain; the reading for the rest; the mutants that you find worth it. The author's draws are in `curve_pair/either_way_rows.rs`: say first what they leave out. Don't run whole suites: the author runs them.
- Reds that main has too: say so by name, and go on.
- Push rows and probes worth keeping to `review/either-conic` (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
