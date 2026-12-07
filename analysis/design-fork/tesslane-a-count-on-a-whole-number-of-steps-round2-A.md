## For Ev

**Decision: one state. The cap is a width, 9/64 of a turn, derived from 8 pieces per turn and rounded by the ceiling. It is applied once, in the one function that counts an angular window, not inside each step function.** On the rounding and the value the two of us now agree. On where the cap is applied we had not yet met when the other reply was written.

**(2) Rounding: the ceiling over `turn·(N + 1)/N²`. Plainly right, not yours to decide** (`likely`, close to `sure`). I withdraw my lean to the nearest eighth.
- I argued that the ceiling is the rounding of a bound and the cap bounds nothing. That was wrong. The structural claim is "a closed rim is a polygon of at least eight chords", and a rim is often several edges, each counted alone.
- Under the ceiling every edge takes at least `span/cap` chords, so a whole rim takes at least `2π/cap = 7.11`, hence 8, however it is divided. Under the nearest eighth six 60° edges make a hexagon.
- Only an upper bound on a piece's width survives being split, and the ceiling is what gives one.
- The other reply's reasons also stand: the only edge on a round fraction of a turn is at 202.5°, against every odd sixteenth from 67.5° up, and pieces stay under 50.6°, so the coarse picture stays close to today's.

**(1) Structure: the cap applied once, at the count. A plainly better final state, not yours to decide** (`likely`). The meshes are the same either way, because `ceil(span / min(h, cap))` is the same number wherever the `min` is taken. What differs is the code.
- Today the cap is applied inside the step functions, at about seven sites: `sagitta_step`'s vacuous branch, `ellipse_step`, `spiric_step`, three places in `sphere_grid_steps`, and `chart_table::lattice_steps`. The tree pays for that three times.
  - `torus_grid_steps` carries a long "Uncapped here, and the two consumers differ" argument, and a pin test (`torus_cap_regime_is_sagitta_capped`), only to show that a capped and an uncapped requirement coincide.
  - `cap_angular` turns a NaN step into the cap (`cap_angular_is_total`), a swallowed poison in a fail-loud kernel.
  - `sagitta_step` returns the cap where its own theorem says nothing, so a function named for a theorem answers with something no theorem gave.
- Applied once, a step function returns its theorem's step and nothing else, a NaN reaches `ceil_count` and refuses typed, and the torus argument and its pin are deleted, not re-derived.
- One consequence beyond renaming: the cone's row step reads the capped column step as a width today. It would read the realized column width instead, which is what its doc means by "square in 3-D". That moves cone-lattice bytes (`likely`).

**The final state.**
- *Code, `sizing.rs`.*
  - `PIECES_PER_TURN = 8` and `MAX_ANGULAR_STEP = TAU·(N + 1)/N²` (9π/32), with the margin derivation beside it.
  - One function, `turn_count(span, h)`: `ceil_count`'s refusals first, then `ceil(span / min(h, MAX_ANGULAR_STEP))`.
  - `cap_angular` goes. The step functions return theorem steps; a vacuous one is `+∞`.
  - Every angular count goes through `turn_count`: the sphere, torus and spindle rows; the column count; the circle, ellipse and spiric chord counts; `chords::tighten`.
  - NURBS counts and the rest keep `ceil_count`.
  - `torus_grid_steps`' capped-regime paragraph and its pin go.
- *Worked.* The hemisphere's window of π/2 + 1 ulp is 1.78 caps: 2 rows and 26 triangles, the same as a build that stores π/2 exactly.
- *Mesh README, the cap's line* (yours): "structural: `MAX_ANGULAR_STEP`, 9/64 of a turn, derived from `PIECES_PER_TURN` (8). No piece of an angular window is wider. So a closed rim, however its edges divide it, is a polygon of at least eight chords, and a vertex seen at both ends of a period has lattice lines between its copies. Among the widths that keep a whole turn at eight, it is the one that puts every whole eighth of a turn furthest from a count's edge."
- *`[mesh.sizing]`, one bullet* (yours): "A count is the ceiling of window over step, with nothing added. A constant that a window is compared with sits off the round fractions of a turn. Elsewhere two builds of one geometry may differ by one piece, and both keep the promise."
- *Unchanged:* `[tolerance.chordal]`, and unit 6's acceptance sentence.

**Yours to decide:** the two pieces of text above, and whether 8 pieces per turn stays. Nothing on the page fixes it at 8. Changing it is a density choice the code now takes as one number.

## For the orchestrator

- **Convergence.** Rounding and value: both replies land on the ceiling over 9π/32, spelled `TAU·(N + 1)/N²` from `PIECES_PER_TURN = 8`. Structure: the other reply keeps `cap_angular` in the step functions and had not seen the identity or the three sites; I recommend applying the cap once. The text Ev signs is the same under either structure, so the `[ev]` PR does not wait on it. If the other designer does not move, it is an implementation choice for the unit that lands the cap, not a fork for Ev.
- **What I changed my mind on, and why.** The nearest eighth breaks "at least eight chords round a closed rim" once the rim is several edges: the sum of the ceilings is at least the ceiling of the sum, and the nearest has no such property. My round-1 reply stated the split-rim fact but drew the wrong conclusion from it.
- **Implementation notes for the applied-once structure.**
  - `f64::min` returns the other operand on a NaN, so `turn_count` must refuse before it takes the `min`, or it re-creates `cap_angular`'s swallowed poison.
  - `sagitta_step`'s branch for `target ≥ ρ` returns `+∞` (or the true angle up to 2π), not the cap.
  - `sphere_grid_steps`' aspect branch then runs on theorem steps. Read, not run: both vacuous gives `(∞, ∞)` through the first branch; only `hu` vacuous takes the curvature branch and sets `hu = √2·hv`.
  - The cone row step with `hu = +∞` would make `widest = hv/(hu·sin α)` a NaN, so its move to the realized column width is required, not optional.
  - `correction::first_guess_target`'s doc ("every structural cap the step functions carry") and `repeat_columns`' "caps at π/4" are re-worded.
- **Owed before landing, either structure.**
  - A read of `cert.rs`'s bounds for an implicit premise on angular width. Pieces reach 50.6°; grep finds no reference to the cap.
  - Unit 6's base-against-head table re-run with the cap moved on both sides.
- **Its own row:** `trimmed::reach_graded`'s `span <= FRAC_PI_2`. `GAP_TURNS`'s funnel measurement has to be redone for a threshold between a quarter and a half turn. Both designers now name it.
- **Unchecked:** the spindle totals, the lemon wedge, and whether any test asserts a chord count on an arc between 45° and 50.6°.
