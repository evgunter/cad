You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 11730, at the FROZEN HEAD that your prompt names. Your diff is `git diff $(git merge-base origin/main <head>) <head>`.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** Two walls that meet along an edge may be tangent there (a fillet and its side). A touch is read at two bounds of the edge's reach: Zero at the bound from below, and then Zero at the bound from above. Where the reading's enclosure is wider than the band, the touch is proved by its form instead, which is zero as an expression. Each way left its own steps on the decision record, so a box and its member, both right and both answering Zero, recorded differently, and the drive refuses such a leaf (`Parted`) with no split. Here a touch is ONE question whose record is its answer (`contact.rs` `touch`, through `k_stats::asked_bare`). What the change risks is a certificate: something that the dropped steps said, which a member decides another way, and which now leaves no trace.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `docs/ERROR-DESIGN.md`, E6 and E12.
- `crates/geom-brep/src/contact.rs`: from `Factor` to `decide_cover` and `explore`: `touch`, `bound_or_identity`, `factor_touch`, `all_touch`, `unread_throughout`, and EVERY caller of `touch` and `factor_touch`; `crates/geom-brep/src/reach.rs` whole (`decide_at_reach`, `ReachBounds::above`, `CONTACT_TOUCH_ROWS`' straddle); `certify.rs` `tangent_touch`.
- `crates/geom-core/src/k_stats.rs`: `ask`, `asked`, `asked_bare`, `AttemptEnd::Unread`, `sealed`, `dropped_under`; `crates/editor-core/src/drive.rs`: `classify_replay`, and `resolve::vdiff`.
- `docs/predicate-dimension-audit.md`: ledger row F84.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11730 --jq .body`, `gh api repos/evgunter/cad/issues/11730/comments`), and the rows of `work/` in its diff.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **"The answer never rests on an open weighing."** `ReachBounds::above` weighs a fold's arm against the points' reach (`FoldBinds`), and an open weighing no longer shows anywhere. Is the bound that it hands back a bound from above at EVERY member in each case: arm decided shorter, longer, open; a cover, none, one whose own reading is open over the box? Is there a box over which the touch is Zero and a member of it whose reach is longer than the bound that was used?
2. **What else was dropped.** A cover's reading leaves verdicts of its own (`CoverRead::HoldsPoint`, in topo). Were they on the record of a touch on main, and does something need them there: a member at which the cover does not hold a point, a cover that differs between the box and the member? List every predicate that a touch could leave on main and say for each why the record may lack it.
3. **"Where neither settles it, the bound's own escalation comes back, unchanged."** Is it the same escalation, with the same finality (`terminal_sliver`), as on main, on the log ONCE, and not twice or with none? What does a caller that passes over the refusal leave now (`unread_throughout`, the `matches!(touch(..), Ok(Zero))`, the `_recorded` call in the crossing's lane, the `conceded` touch), against main? A reading that stood open on main's record and is silent here is a MAJOR, unless nothing rests on it.
4. **A Zero by the form is a Zero of the touch.** The identity is minted on the levered margin at the bound from above. Where that lever is open, missing, zero or infinite over the box, or the form's norm may vanish at a member: does it still say Zero, and is that true there?
5. **"A bound past the band asks no proof."** At every caller, and over a box that straddles the band's outer edge.
6. **The record of a cover of several pieces.** A box and its member may halve a cover differently. With a touch one question, how many `Touch` verdicts does each leave, and can the counts differ with nothing open? (`a-contact-reads-mixed-by-how-its-cover-was-cut` keeps its class open: is the line between cured and open drawn right?)
7. **"No width that main certifies is lost", and "at `f64` nothing moves but steps on the record".** Drive three documents of the body's table on main and here, and three that it does not have: a fillet between a plane and a cylinder's wall, one whose radius is close to the reach of its walls' points (where the arm and the points cross within the box), and a pair of walls that a member has tangent and another member has not (it must not certify whole). Compare the bodies' validity at `f64` on a drawn set of rounds.
8. **The rows can fail.** Mutants: `asked_bare` left out; the identity asked first; the refusal of the identity handed back in place of the bound's; `FoldBinds`' escalation kept on the log. Two of the drawn rows vary their seed AND assert that something was drawn (`touched`, `proved`): `implementer-discipline.md` §8 has a rule on that.

**Weigh in the style lane:** Q1 (`touch` wraps `bound_or_identity`, which wraps `decide_at_reach`: three layers, two `sealed`s and an `ask`; is one of them idle now?), Q2, Q4 (who else read the steps that are gone: pins, docs, ledger F84, the audit's table), Q5, and the two maps between `Magnitude` and `Sign`.

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading; one harness in `geom-brep` for claims 1 to 6 and one through `editor-core` documents for 7 (each built once at main and at the head); the mutants on the rows of `contact.rs`. Don't run whole suites: hosted run 52006652559 has geom-brep whole and editor-core's record rows on this head.
- Reds that main has too: say so by name, and go on.
- Push rows and probes worth keeping to the branch that your session names (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
