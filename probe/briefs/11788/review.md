You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE unit, PR 11788, at the FROZEN HEAD that your prompt names. Your diff is `git diff $(git merge-base origin/main <head>) <head>`.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** Two walls touch along a curve (the *glued locus*), and an edge of one crosses it, so that the edge touches the other wall there. `first_landing` in `crates/topo/src/boolean/reduce.rs` asks the face where that touch is: inside, on its boundary, or outside. Over a parameter box it asked about the one place found, though each member's edge touches at a place of its own, perhaps past the end of the face. Now it asks about every place that a member's own touch can be, by `geom_brep::curve_pair::own_meeting` (from PR 11671: a proven Newton step from the place found). The risks: a member's touch that lies outside the places asked, so that a wrong box still closes; and a box or a member that answered rightly before and is refused now.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `docs/ERROR-DESIGN.md`, E6 and E12.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11788`, `.../issues/11788/comments`).
- `first_landing`, `touch_on_glued_locus`, `touch_inside`, `locus_meetings`, `span_on_locus`, `window`, `landing`, `settled_on_locus` and `Interior` in `boolean/reduce.rs`, with their callers up to the arms; `own_meeting` and `Meeting::point` with their docs (`crates/geom-brep/src/curve_pair`); `census/point.rs::own_place`, the other user.
- The tracker rows that the diff closes, changes and opens.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **Every member's own touch lies in the place asked.** `own_meeting` takes two spans, the edge over its own parameters and the locus over `window(..)`, and the meeting found. Which conditions does its proof need (a crossing and not a tangency, one root in the stretch, the step landing in the stretch), and does this caller meet them, at an edge that is nearly along the locus too? Extend the author's drive: other slopes down to a graze, edges that are arcs and splines, a locus that is a circle, boxes moved off centre.
2. **A member whose touch is at an END of the edge, or that has none.** `touches` is what `locus_meetings` called `inside`, read of the place found. Over a box some members' touches may lie past the edge's own end, or at it. Who asks that, with what left open?
3. **The place handed on is good for every member.** The doc says that it is within the band's zero of both curves at every member, and that the split certifies both halves against it. But the edge is then split at a place that is not the member's own, and the face was asked about the member's own. Can the two lie on different sides of a boundary of the face, with the answer decided? Follow `Pierce { at, .. }` to the split and to whoever reads the point again.
4. **No "unplaced" is taken for "no touch".** The body says that both callers refuse. Follow `Ok(None)` through `touch_on_glued_locus` (the deferral stands) and `touch_inside` to a refusal or an open reading, for the new roads: no window, `own_meeting` with none, no glued curve. Does each leave something open over a box and refuse at a point?
5. **At `f64` nothing is lost.** Which documents reach `first_landing` at a point, and does any answer change? The face is asked about the edge's own point now, and not the found one. Try touches within 10 ε of the face's end, at three ε.
6. **The cost over a box**: the body's table (4 to 8 slides). Is the widening that of `own_meeting`, or of the face's reading of its boundary? Find a document, driven through `editor-core`'s public doors, that reaches `first_landing` over a box: two walls declared tangent, with an edge that crosses the ruling. The author knows of none; one that certifies on main and not here is a MAJOR, one that certifies wrongly on main is worth as much.
7. **The other readers of a glued locus.** The PR's own search was for the shape "reads a meeting's point and asks a face". Is there another: in `census`, in `pierce`, in the rim lanes, in the fate of edges that lie along the locus?
8. **The rows can fail.** Mutants: `m.point` for `own` in `landing`; `own` for `m.point` in what is handed on; `None` from `own_meeting` read as the found place; the locus's window left at its whole length; the refusal swallowed. Which survive?

**Weigh in the style lane:** Q1 (`own_place` in the census and this loop do one thing), Q2 (the doc paragraphs of `first_landing`: is "and may be" clear?), Q3, Q4 (the paragraph of `Interior::Unseen` was rewritten: is all that it used to promise true or gone?), Q7 (`touch_inside` reads "Of no glued curve no touch was read").

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, one build at a time; optimise (`CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`) for the hunts and the timings. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading; one harness in topo's unit tests, grown from `locus_landing_rows.rs`, for claims 1 to 5 and the mutants; one document searched for with claim 6, for an hour at most. topo's unit-test binary takes 8 to 9 GB in rustc: `CARGO_BUILD_JOBS=2` and nothing beside it. Never build sweep's `all` test binary. Don't run whole suites: hosted runs have them.
- Reds that main has too: say so by name, and go on. Known in topo: `two_boundaries_that_share_a_run_record_what_every_member_records` (slow), and at 1e-6 `chord_join::wall_ring_rows::a_site_off_the_carrier_is_at_the_seat_its_foot_is`.
- Push rows and probes worth keeping to the branch that your session names (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
