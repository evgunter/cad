# The problem: how coarse a round thing gets when δ asks for nothing, and what says so

You are a designer. Read `docs/prompts/designer.md` in full first; it binds you. This is the statement of the PROBLEM. The options are yours to find.

## Where to read

A checkout is at `/root/.local/share/cad-work/tesslane-fork8` (detached at `b2b87420578`: main with the angular cap landed, plus the measurement below written into its row). Read it; do not edit it, build in it, or push from it. Read no branch under `analysis/`, no pull request's comment thread, and nothing else under `/root/.local/share/cad-work/`. You may run `git log`, `git show` and `rg` there.

- `work/tesslane/how-few-pieces-a-turn-the-angular-cap-can-allow.md`: the row. Its last section is the measurement at N = 6, 5, 4 and 3; its earlier sections are a first pass on an older tree and a list, by reading, of what in `crates/mesh/src` needs a piece narrower than some width.
- `crates/mesh/README.md` `[mesh.sizing]` (the clause on the coarsest mesh the bound allows, and its structural line on `MAX_ANGULAR_TURNS`), `[tolerance.chordal]` in `docs/DESIGN.md`.
- `crates/mesh/src/sizing.rs`: `PIECES_PER_TURN`, `MAX_ANGULAR_TURNS` and its doc, `turn_step`, `turn_count`, `ceil_count`; `crates/mesh/src/chart_table.rs`: `AnalyticRow::width`, `axis_count`; `crates/mesh/src/chords.rs`: `carrier_count`.
- The rows the measurement names, under `crates/mesh/tests/` and `crates/sweep/tests/` (`split_rulings.rs`, `the_one_slit_band.rs`, `spheres_crossing_off_every_edge.rs`, `snowman.rs`, `the_football_revolves.rs`) and `crates/mesh/src/join.rs`'s tests; `crates/mesh/src/cert.rs` for what a certificate promises.
- `work/tesslane/a-body-thinner-than-delta-meshes-inside-out-and-nothing-refuses-it.md`, a filed row on neighbouring ground (a mesh of a body thinner than δ), waiting on its own question to the owner.

## What exists

The mesher never cuts an angular window (a circle's parameter, a revolved face's azimuth) into pieces wider than a cap. Since the unit that just landed, the cap is derived from one constant: `PIECES_PER_TURN` (N = 8) gives a cap of (N + 1)/N² of a turn, 50.6°, so a whole turn is at least 8 pieces. The cap is the step only where δ's own step is wider: for a circle of radius r, where δ > r·(1 − cos(cap/2)), which is 0.096·r at N = 8 (the row tabulates the other N). Below that δ the count is the chordal theorem's and N is not read.

So N says one thing: what a round thing looks like when δ is so coarse that the chordal bound asks for almost nothing. At 8 a cylinder under a huge δ is an octagonal prism.

## Where 8 came from (read from `git log` by the orchestrator)

The mesh crate's first commit (`b525c4e8bbf`, 2026-07-20) capped the step at π/4 with no reason given. A doc a month later (`f9b4b4efe5a`) gave two: unwrapping a periodic chart by continuity along a boundary walk (that walk is since deleted), and a closed rim of at least 8 chords. The number was never put to the owner. When the cap moved off an eighth of a turn (an `[ev]` PR, 2026-12-07), the owner asked "what was the reason for 8?", was told none was derived, and answered: "merging now and then looking to decrease N sounds good!"

## What was measured

The row's last section, in full. In short: hosted runs of the `mesh` and `sweep` suites with their slow sets at N = 6, 5, 4 and 3, each tree one commit changing only the constant. Most reds are counts moving or pins that spell 8. What is not a count: at 6, one refusal (`FoldedTriangle` on a sphere face with a circle 1e-7 from its pole, δ 0.2) and two rows where a body thinner than δ meshes to a volume far from its own (bounds their docs call measured relations, not promises); at 5, a further `FoldedTriangle` on a bored ball at δ 1e9 (5's `sweep` run is not in yet); at 4 and 3, a face that lays no lattice and a split that makes no pieces. No cause is traced past its panic message. The tour's exported meshes barely move at 6 (one STL of 83, by four triangles).

The row's first pass also lists, by reading, what the code needs of a piece's width: three or four pieces a turn, as far as read; two sites read a quarter turn.

## What needs deciding

What should decide how coarse an angular window may be cut when the chordal bound does not, and what is its value? Say what the measurement is evidence of: a number that is too high, lanes that hold premises at 8 nobody wrote down, tests whose bodies are only meaningful at δ far past the body, a promise the mesher makes at coarse δ that no clause states, or something beneath those. `[mesh.sizing]` asks for the coarsest mesh the promises allow: say what the promise is at a δ larger than the body, for whom (an STL export, a viewer's picture, a pick), and whether a constant count per turn is the right thing to hold it. If the value should move, say what has to be true of the lanes first, and what the measurement still owes before anyone could say so; if it should stay, say what its reason is, since today it has none.

State the design you recommend as a final state of the code and of the text, say what in the ratified text you would change, and say what is the owner's to decide and what is not a question.
