## For Ev

**Recommendation, revised (`likely`): adopt the other report's shape.** Keep one count rule, `ceil(window / step)`, unchanged. Move the cap off the round fractions of a turn to 9π/32 (50.625°). Write that value as derived from the number of cells per turn, not typed in. I withdraw my round-to-nearest floor.

**What moved me.**
- **Its value is derived, and I checked the derivation.** The derivation runs on x = (π/4)/cap, the ratio of an eighth of a turn to the cap. The cap must keep a whole turn at 8 cells, which means x lies in (7/8, 1). For every k from 1 to 8, k eighths then take k cells. A window of k eighths sits k(1 − x) cells inside its count's edge, so the tightest of these is a single eighth, at 1 − x. A whole turn sits 8x − 7 above the edge below it. The cap that keeps all of them deepest balances the two: 1 − x = 8x − 7, so x = 8/9, the cap is 9π/32, and every margin is at least 1/9 of a cell. That is a theorem, not a tuning. My objection to a shifted cap ("η is typed, not derived") does not survive. `sure`
- **It has fewer edges where real windows sit.** Its edges up to a whole turn fall at multiples of 50.625°, and the only round fraction among them is 202.5° (9/16 of a turn). My rule put edges at every odd sixteenth of a turn (22.5°, 67.5°, 112.5°, …). `sure`
- **It keeps the cells narrower.** No cell exceeds 50.6°, against my 67.5°. That gives more room under the structural claims: 8 cells per turn, the seam copies in `repeat_columns`, the torus's v-period copies, and `join`'s "under half a turn". `sure`
- **It names a site mine missed.** `trimmed::reach_graded` compares the window with exactly a quarter turn (`span <= FRAC_PI_2`). Its general bullet, that a constant compared with a window sits off the round fractions, covers that site. My count-only rule did not. `likely` (I did not re-read that site.)

**Its argument against my shape, answered in part.**
- "A cell wider than its step" is wrong as stated. Under my rule every cell was at most the δ theorem's own step: the theorem's ceiling was one of the two terms. So every theorem stood under mine too. `sure`
- "A second count rule" is right. Mine ran two terms through a `max`, where one rule and one constant say the same thing. In the final state that is the weaker code.
- "67.5° cells" is right: they are wider than they need to be. That point and the one above decide it.

**What I keep from my report.**
The cap's real job is a count: a whole turn is cut into 8 cells. The constant should say so. Write `PIECES_PER_TURN = 8` and derive the cap from it:

`MAX_ANGULAR_STEP = TAU · (N + 1) / N²`, with N = 8, which gives 9π/32.

This follows from the margin derivation above: with N cells per turn, x = N/(N + 1). It meets `[mesh.sizing]`'s "derived numbers are written as derived", and the reason sits beside the number. The other report's single cap value is the same number. This only spells it as derived.

**Final state.**
- **Code.**
  - `sizing.rs` gets `PIECES_PER_TURN` and the derived `MAX_ANGULAR_STEP`. `ceil_count` and `cap_angular` stay as they are.
  - The thresholds in `torus_cap_regime_is_sagitta_capped` and the "Uncapped here" paragraph of `torus_grid_steps` are computed from the constant rather than typed (π²/64, 1 − cos(π/8)).
  - `reach_graded`'s quarter-turn threshold moves off the round fraction. It is its own row, because `GAP_TURNS` needs re-measuring.
- **Text (Ev's sign-off).**
  - The cap's line under the mesh README's "other constants" changes from "keeps angle unwrapping unambiguous" (a reason this unit deletes) to roughly: "a whole turn is `PIECES_PER_TURN` cells, so a closed rim is a polygon and a vertex seen at both ends of a period has lattice lines between its copies; the cap is derived to keep every whole eighth of a turn furthest from its count's edge."
  - Add the other report's bullet in `[mesh.sizing]`: a count is `ceil(window / step)` with nothing added, and a constant compared with a window sits off the round fractions of a turn.
  - `[tolerance.chordal]` is unchanged.
- **What stays true or possible.**
  - Two builds may still differ by one cell where a window falls within a rounding of a δ-solved step. Both meshes keep every promise there, and the page already puts rounding outside sizing.
  - A face and its edge agree on every window that is a whole eighth of a turn, because both read the one constant.
- **What changes.** Capped arcs between 45° and 50.6° take one cell fewer.
- **Yours to decide:** whether 8 cells per turn stays. Nothing on the page fixes it at 8.

## For the orchestrator

- **The designers have converged.** The diagnosis matches. The final state is the other report's shape, plus the derivation written as `PIECES_PER_TURN` and N. That spelling is a presentation choice, not a fork. Neither of us read every bound in `cert` for an implicit small-angle premise. Cells under this shape reach 50.6°, so that check is owed before landing either way.
- **Re-measure on both sides.** As the other report says, unit 6's base-against-head comparison has to be re-run with the cap moved on the base as well as the head. Otherwise the comparison mixes two causes.
- **`tighten`'s edge.** It counts `ceil(speed · span / step)` with a conservative speed bound. A bound of 1 + ulp sat on the edge under π/4. Under 9π/32 it sits 2/9 of a cell inside on a quarter arc. Nothing more is needed there.
- **Unchecked from my side:**
  - Whether `GAP_TURNS`'s clean cases (a quarter turn and one radian) survive a moved `reach_graded` threshold.
  - The spindle totals.
  - The lemon wedge, which stays unit 6's to trace.
