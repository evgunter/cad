# A stored direction is one type, read as a unit vector

You are the implementer. **Read first, in full:** `CLAUDE.md`, `docs/prompts/implementer-discipline.md`, `docs/prompts/ci-and-merging.md`. They bind you, and this brief has only what is particular to the unit. No commit carries a Co-Authored-By trailer, and no report names a model.

**The unit:** `work/oneround/a-directions-image-is-kept-squared-or-refuted-on-a-rounding-charge.md`, whose section "Decided" says what the build owes. **The rule:** `crates/geom-core/README.md`, "A stored direction" (Ev, PR 9965; read its body and comments too). Branch `oneround/stored-direction`, from the newest `origin/main`, which since PR 10790 has the stepped rotations that the row waited for.

## In short

At `f64` nothing holds, combines or decides a rounding bound (Ev, PR 8299). A stored direction still does both: `UnitVec3::measured` chooses by a rounding charge whether an image is kept, divided or poisoned, and the length it divided by is handed on to rescale a moved line's parameter. The end state is one type that holds its vector as made, with one read that returns the unit vector. A line's point at `t` is its origin plus `t` times that read, and a rigid motion changes no parameter.

## How to work

1. **A sheet first, before the code.** List every door and reader that changes, with the row's names checked against the tree, and what each becomes. Then the plan in commits that each compile. Send me the sheet, and go on without waiting unless something in it needs an answer.
2. **The measurement that the row asks for comes early**, since it can change the build: the `Interval` and `Sym` rows over the other stored directions (mates first, then the revolve's and the sweep's axes, `Seat::turn`). If a verdict is lost there for good, the type divides when a direction is made, the rule stands, and you tell me at once.
3. **Compare base and head** on bodies moved once and many times, at 1e-9, 1e-6 and `test_utils::least_eps()`: what refuses, what answers differently, how far a line's end stands from its vertex. A body that main builds and yours refuses comes to me before it lands.
4. **`UnitVec2`** is weighed by the same rule. If it is a second unit's worth, say so and file it.

## Neighbours

- `oneround/twelve-numbers` (another lane, live) takes the doors from twelve numbers away in STEP import and the editor. You meet in `rigid_motion.rs` and `step-import/src/entities.rs`. Leave `check_rigid` and what calls it to that lane.
- Where on itself a carrier is held (a line's origin included) is with designers. Change no origin.
- `oneround/world-differences` and `oneround/rim-near-a-node` land soon, in geom-brep and topo. Expect textual merges.

## Done

Your rows at the three ε. The fast sets of every crate you touch at the default ε, and the slow tests of what reads a moved line. Clippy, the gates with `GATE_BASE=origin/main`, and `python3 scripts/check-gate-features.py --members`. The two demo roots compile if a public signature moved. Never build slow runs with `--all-features`. Then freeze, push, and send me the head, what went, what moved, and a draft PR body. One full review follows. Open no PR before I ask.

Push as you go. End your turn when you wait, and send a question as soon as you have one.
