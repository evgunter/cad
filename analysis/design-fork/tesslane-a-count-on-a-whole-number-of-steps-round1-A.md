## For Ev

**Decision: I move to the other report's structure, and lean to its rounding. The cap stops being a step. It becomes a count per turn, applied once, after the theorem's ceiling:** `count = max(ceil(span / h), nearest_whole(span / (turn/8)), 1)`, with `h` the theorem's own uncapped step. Confidence: **likely** on the structure, **likely, weaker** on nearest over the one alternative below.

**(1) What moved me, and what did not.**
- *Moved: the cap as a step is itself the flaw, and the tree shows it* (`sure`). I kept it a step to keep "one count rule". But my rule, `ceil(span / min(h, cap))`, is identically `max(ceil(span/h), ceil(span/cap))`: it was always the other report's structure with a different second term. Written as a step, the cap has to be applied at every step site, and the tree pays for that three times.
  - `torus_grid_steps` has a long "Uncapped here, and the two consumers differ" argument, with its own pin test (`torus_cap_regime_is_sagitta_capped`), to show capped and uncapped requirements coincide.
  - `cap_angular` turns a NaN step into the cap (`cap_angular_is_total`), a swallowed poison in a fail-loud kernel. The same doc warns the chord pass not to cap for that reason.
  - `sagitta_step` answers the cap where its own theorem is vacuous, so a function named for a theorem returns something no theorem gave.
  
  Applied once as a count, all three go.
- *Moved: ceiling is the rounding of a bound, and the cap bounds nothing* (`likely`). `ceil` is right for a theorem's step, which a cell must not exceed. Nothing needs a piece to be at most an eighth of a turn. Every dependent reads a whole-period window and needs eight there.
- *Not moved: "every dependent is a count-per-turn claim" is true per window, not per rim.* A rim split into several edges is rounded edge by edge. Six 60° edges give a hexagon; seven 51.4° edges give 7 chords. The rule's real guarantee is "a piece is at most 3/16 of a turn", so a split rim can fall to 5.33 pieces a turn. Nothing I found breaks there (`likely`): `repeat_columns` and the torus rows read the face's whole-period window, which still gives 8; `join`'s foot needs under half a turn. But the text must state the claim per window.
- *Not moved: the rule does not reach `trimmed::reach_graded`'s `span <= π/2`*, a threshold on exactly a quarter-turn window. It needs its own sentence and its own row.

**(2) The two arguments.**
- *"A typed number with no derivation"*: answered. My value is `turn·(N+1)/N²` for N = 8: the cap that puts every whole eighth as deep inside its count as the worst of them can be. One typed number, the same 8.
- *"A structural decision posing as a step"*: conceded, on the evidence above.
- *My "one piece reaches 67.5°"*: does not survive as a defect. The piece is wider than an eighth only where the theorem's step is wider still, because the theorem's ceiling is the other arm of the `max`. No promise moves. It survives as a density choice: at a coarse δ a 60° arc becomes one chord where today it is two.
- *My "a second count rule"*: does not survive. Mine was the same `max` of two terms.

**(3) The final state.**
- *Code.*
  - `sizing.rs`: `PIECES_PER_TURN = 8` and `turn_count(span, h)` as above. `MAX_ANGULAR_STEP` and `cap_angular` go.
  - `sagitta_step`, `ellipse_step`, `spiric_step`, `sphere_grid_steps` and `chart_table::lattice_steps` return theorem steps only. A vacuous one is `+∞`, which `ceil_count` already reads as one piece. A NaN reaches `ceil_count` and refuses typed.
  - Every angular count goes through `turn_count`: rows, columns, the three conic chord arms, and `chords::tighten` (floor applied once, to the count).
  - NURBS counts keep `ceil_count`.
  - `torus_grid_steps`' capped-regime paragraph and its pin go.
  - A reader that used a capped step as a width reads the realized cell instead. The cone's row step `lever * hu` must: with `hu = +∞` its `widest = hv/(hu·sin α)` is NaN.
- *Worked.* Hemisphere, window π/2 + 1 ulp: 2.0000000000000004 eighths, nearest 2, 26 triangles, the same as a build that stores π/2. The edges move to odd sixteenths of a turn from 67.5° up.
- *Mesh README, the constants list.* The cap's line becomes: "structural: `PIECES_PER_TURN` (8). A window in an angle is cut into its nearest whole number of eighths of a turn, or more where δ asks. A whole turn is eight, so a closed rim is a polygon and a vertex seen at both ends of a period has lattice lines between its copies. A piece spans at most 3/16 of a turn."
- *`[mesh.sizing]`, one bullet.* "A theorem's step is rounded up to a count; a structural density is rounded to the nearest. A constant a window is compared with sits off the round fractions of a turn. Elsewhere two builds of one geometry may differ by one piece, and both keep the promise."
- *Unchanged:* `[tolerance.chordal]`, and unit 6's acceptance sentence.

**Yours to decide.**
1. The README line and the bullet.
2. The floor's rounding, which is the one real choice left and a density choice. Nearest is coarser, as `[mesh.sizing]` asks where nothing needs finer; pieces reach 67.5°. The alternative in the same code, `ceil(span / (turn·9/64))`, keeps the coarse picture near today's (pieces to 50.6°, a 60° arc stays two chords) and keeps a split rim at 7.1 pieces a turn or more. I lean nearest; either removes the defect.

## For the orchestrator

- **Agreed between the two reports:** the diagnosis; that no window read can be exact; that the README's unwrapping reason is stale on the head; that ε and an ulp-tolerant ceiling are out; that unit 6's acceptance stands; that this lands as its own row ahead of unit 6, with the base-against-head table re-run with the rule on both sides.
- **Still open after this round:** only the floor's rounding (item 2 above). If the other report holds to nearest, I have no objection left to put to Ev beyond the split-rim sentence and the 60° arc, both stated above.
- **Knock-ons the other report listed and I confirm in the tree:** `chart_table::lattice_steps` (torus and spindle), the cone row step, `sphere_grid_steps`' aspect branch, `first_guess_target`'s doc, the viewer's prose.
- **Checked this round, by reading only:**
  - Sphere, both steps vacuous: `sphere_grid_steps` returns `(∞, ∞)` through its first branch.
  - Sphere, only `hu` vacuous: the aspect branch sets `hu = √2·hv` from the curvature step, so the floor can only narrow `u` cells.
  - Realized aspect where both windows are at least an eighth: at most 2, under the lemma's 2√2 (`likely`). For a window under an eighth the aspect is unbounded today as well; the certificate holds it there, as `SPHERE_CELL_ASPECT`'s doc already says for the chart lane.
- **Not checked:**
  - Whether any test builds a rim from edges of 45° to 67.5° and asserts a chord count.
  - `cert.rs`'s bounds for an implicit premise on angular width. Pieces now reach 67.5°. Grep finds no reference to the cap, and the docs treat "past half a turn" as a tested case, not an assumption.
- **A row to file whichever rounding lands:** `trimmed::reach_graded`'s quarter-turn threshold (my first report's off-question item). Neither report's count rule touches it.
- **Byte movement:** larger than under my first shape. Every capped window that is not a whole eighth can change count, and steps that were capped while their theorem was live (δ/ρ just above 0.076) become theorem-sized.
