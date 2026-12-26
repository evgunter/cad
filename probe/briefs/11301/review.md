You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 11301, at the FROZEN HEAD that your prompt names. Your diff is `git diff $(git merge-base origin/main <head>) <head>`.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** The kernel certifies a document over a box of parameters. It runs once on numbers (a member, `f64`) and once on enclosures (`Sym<Interval>`: an interval beside the expression that made it), and certifies the box only where the two leave the same record of decisions and nothing undecided. An undecided reading has the box split; a leaf whose record differs with nothing undecided is `Parted`, refused and not split. A sketch's tangent arc (`tangent_arc` in `crates/profile/src/path.rs`) is built from a departure and a target, whose side of the departure is decided first. Its bulge was read by `split_half_tan` over a root in which nothing says that the across part is positive. This PR reads it over `σ·across`, which the decision makes positive (`split_half_tan_held` in `sugar.rs`), so later proofs find the form.

**It does not land alone.** By itself it takes a width from main (the body says which): another reading, the touch in `crates/geom-brep/src/contact.rs`, is cured first in a PR of its own, and the table of widths is made again on the two together. That is known. What is asked of you is whether THIS change is right.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `docs/ERROR-DESIGN.md`, E6 and E12.
- `crates/profile/src/sugar.rs`: `split_half_tan`, `split_half_tan_near`, the new function, and every other caller of them; `crates/profile/src/path.rs`: `tangent_arc` whole, where its `side` is decided and by what gate, `via_arc`, and the other arcs' constructions.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11301 --jq .body`, `gh api repos/evgunter/cad/issues/11301/comments`), and the rows of `work/` in its diff.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **The value is the same one.** Over the reals, and at `f64` to a few ulps: chords from 1e-6 m to 1e6 m, the across part from the chord's own size down to the least that the decision lets through at ε 1e-9 and 1e-6, the target ahead and behind (an arc near a full turn, where `len + along` cancels), both sides. Main against head, both ways: which of the two is nearer to the truth, and by how much at worst? Is there an overflow, an underflow or a division by zero that main did not have, at sizes that a user can type (`held²`)?
2. **`held` is positive at every member.** The decision that is named in the text is really taken before every way into `tangent_arc`, over a box as at a point, and of the same quantity (`perp_dot` of the same two vectors, no other rounding). If a caller can come with an undecided side, or with the sign of something else, that is a MAJOR.
3. **Width.** Over plain `Interval`, and over `Sym<Interval>`: is any enclosure of the arc's bulge, radius or centre WIDER than main's, by how much, and where? A quotient by an enclosure of `held²` may be wide where `across` is wide against itself. Draw boxes; a table, not one pose.
4. **The members lie in the box's arc**: drawn boxes, the box's arc against each member's own.
5. **Nothing else moves**: which pinned text, digest, golden or symbolic hash follows from a tangent arc's form? Those that moved are in the diff, and those that did not are right not to have.
6. **The body's table of times and widths** can be made again: two rows of it, at the head and on main.
7. **The rows can fail**: two or three mutants that the body does not list (the sense dropped, `held` for `held²`, the near arm).
8. **The siblings.** The other constructions that decide a side and then read a root which does not say so (fillets, `via_arc`, arcs by a radius): are they listed, and is the reason given for each that stays?

**Weigh in the style lane:** Q1 (three splits of one half angle beside each other: does each earn its name?), Q2 (the doc of the new function argues at length for a spelling), Q5, Q7 (would the type of a decided side carry this better than an argument named `held`?).

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading; one randomized hunt in `profile` alone for claims 1 to 4, at ε 1e-9 and 1e-6; two documents driven for claim 6 (editor-core's test binary is large: build it once, `-j 2`); the mutants. Don't run whole suites.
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
