## For Ev

**Decision (`likely`): make the cap a count applied once, and round it up, not to the nearest.**
- Every angular count is `max(ceil(span / h), ceil(span / PIECE), 1)`.
  - `h` is the theorem's own step, uncapped.
  - `PIECE = turn · (N + 1) / N²` with `PIECES_PER_TURN` N = 8, which is 9π/32 or 50.625°.
- One rounding rule then covers the whole crate: a count is the ceiling of window over width.

**(1) Structure: the cap as a count applied once. This has a plainly right answer, so it is not a question for you.** The other report's three sites settle it; I checked them in the tree.
- `cap_angular` turns a NaN step into the cap. In a kernel meant to fail loudly, that swallows a defect, and `torus_grid_steps`' own doc warns about it.
- `sagitta_step` answers with the cap where its theorem is vacuous, so a function named for a theorem returns a number no theorem gave.
- `torus_grid_steps` carries a whole argument, with a pin test (`torus_cap_regime_is_sagitta_capped`), only to show that the capped and uncapped requirements coincide.

Applied once, at the count, all three go:
- A vacuous step becomes `+∞`, which `ceil_count` already reads as one piece.
- A NaN reaches `ceil_count` and refuses with a typed error.
- The step functions return theorem steps only, which is what `sizing.rs`'s own vocabulary says a step is.

The identity `ceil(span/min(h, c)) = max(ceil(span/h), ceil(span/c))` means the two forms count the same on ordinary values. They differ in what the code claims, and in where poisoned values go. `sure` that applying it once is the better final state.

**(2) Rounding the structural term: the ceiling over `PIECE`.** This one is close to plainly right. What stays yours is only the density, N = 8.
- **The dependents read a width per piece, not a total per turn.**
  - `join`'s foot read needs every side under half a turn.
  - `repeat_columns` needs columns between seam copies.
  - The cone's row step and the sphere's aspect lemma both read the width of the cells actually laid.
  - The ceiling gives one invariant: no piece is wider than 50.6°, so any rim, however it is split into edges, has at least 7.1 pieces per turn.
  - Rounding to the nearest gives only "at most 3/16 of a turn per piece" (67.5°). A rim split into edges of about 67° falls to 5.3 pieces per turn. The other report found nothing that breaks there today. Even so, the invariant has to be stated per window, which is a weaker thing for the next reader to rely on. `likely`
- **The ceiling leaves fewer edges on windows people design.**
  - With the ceiling, a whole-number multiple of 50.625° lands on a round fraction of a turn only at 202.5°.
  - With the nearest, every odd sixteenth is an edge: 67.5°, 112.5°, 157.5° and so on. `sure`
- **One rounding rule instead of two.** The `[mesh.sizing]` bullet then reads as one sentence, not as a rule for theorems plus a rule for densities. `sure`
- **The nearest is coarser,** and that is its real advantage: a 60° arc at a coarse δ takes one chord instead of two. But `PIECES_PER_TURN` is a structural density, not a sizing step, so "as coarse as possible" binds the theorem term, not this one. If you want it coarser, lower N; do not change the rounding.

**Final state.**
- **Code.**
  - `sizing.rs` gets `PIECES_PER_TURN = 8`, a derived `PIECE = TAU * (N + 1) / (N * N)`, and `turn_count(span, h) = ceil_count(span, h)?.max(ceil_count(span, PIECE)?)`.
  - `MAX_ANGULAR_STEP` and `cap_angular` go.
  - `sagitta_step`, `ellipse_step`, `spiric_step`, `sphere_grid_steps` and `chart_table::lattice_steps` return theorem steps only.
  - Every angular count goes through `turn_count`: the rows, the columns, the circle, ellipse and spiric chord arms, and `chords::tighten`.
  - NURBS counts keep `ceil_count`.
  - The cone's row step reads the width of the realized column. With an infinite `hu`, the present `lever * hu` would be NaN.
  - `torus_grid_steps`' capped-regime paragraph and its pin go.
- **Mesh README, the constants list.** Proposed line: "structural: `PIECES_PER_TURN` (8). An angle's window is cut into at least ⌈window / piece⌉ pieces, the piece being turn·(N + 1)/N², and more where δ asks. A whole turn is eight, so a closed rim is a polygon and a vertex seen at both ends of a period has lattice lines between its copies. The piece is derived to keep every whole eighth of a turn furthest from its count's edge."
- **`[mesh.sizing]`, one new bullet.** Proposed text: "A count is the ceiling of a window over a width, with nothing added. A constant that a window is compared with sits off the round fractions of a turn. Elsewhere two builds of one geometry may differ by one piece, and both keep the promise."
- **Unchanged:** `[tolerance.chordal]`, and unit 6's acceptance sentence.
- **Yours to decide:** the README line, the bullet, and N.

## For the orchestrator

- **Where the two designers stand:**
  - Agreed on everything except the floor's rounding.
  - The other report named the ceiling as an acceptable alternative "in the same code", and either rounding removes the defect.
  - If it does not move to the ceiling, put that one choice to Ev with both arguments: per-piece width and fewer designed edges for the ceiling; coarseness for the nearest.
- **Shared knock-ons:**
  - `trimmed::reach_graded`'s `span <= FRAC_PI_2` is a threshold sitting on exactly a quarter-turn window. It needs its own row, because `GAP_TURNS` has to be re-measured there.
  - Unit 6's base-against-head table has to be re-run with the new rule on both sides.
- **Not checked, by either designer:**
  - Whether the bounds in `cert.rs` assume anything about angular width. The ceiling keeps pieces at 50.6° at most, which narrows that exposure against the nearest.
  - Whether any test asserts chord counts on arcs between 45° and 50.6°.
