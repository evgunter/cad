## For Ev

**Recommendation (likely).** Every one of these readers reads the conic's distance from the surface's spine, at a point of the conic, in metres, plain at `f64`. The spine is a sphere's centre, a wall's axis, or the torus's core circle (the circle the tube runs round). The walk's bound over a cell (one piece of the turn it is deciding) is that distance's own second-derivative bound, **with its speed and bend read in the direction the distance measures**. No harmonic and no quartic decides anything.

- **Function**: `δ = D − r` on a sphere or wall (`D` the distance from the centre or the axis), `δ = hypot(ρ − R, z) − r` on a torus (`ρ` the distance from the axis, `z` the height). Value and slope at the cell's middle.
- **Bound over a cell**: `|δ″| ≤ speed²/ℓ + bend`, `ℓ` the least distance to the spine over the cell. The speed and bend are not the conic's speed in space. They are those of what the distance sees:
  - sphere or wall: the radial rate, `D′ = S′/2D`, with `S` the squared distance from the centre or the axis;
  - torus: the conic's image `(ρ, z)` in the half-plane through the axis, with `ρ′ = S′/2ρ`, `S` the squared distance from the axis.

  `S` and `z` are of degree 2 and 1 along the conic, so their rates over a cell are read from their own derivatives. Where the cell may reach the spine or the axis, it is decided on its value alone.
- **Roots, root count, tangency, whole-turn readings**: unchanged from the distance answer already in front of you. A root is placed by `|δ|/least slope`; the count bound is the degree the kinds give; a crossing too shallow to place is the tangent pose, reaching by the rounding reach; an extreme round the turn is the distance read at the point its phase names.
- **These go**: both harmonics structs and their `terms`, `noise`, `Terms`, the `Rounded` jets, `conic_torus_jet`, `conic_torus_implicit`, `ring_floor` and the floor, ceiling and reach that convert `|F|` to metres, `CEILING_PAD`, and the half-angle ladder in these doors.

**Why the speed matters (sure, measured).** A carrier running along the surface (a rim, a seam, an offset edge) moves fast in space while its distance barely changes. Read with the conic's speed in space, the bound gives that no credit and the walk passes its budget of 4096 cells. Read as above, it does not. Cells per whole turn in a prototype walk, band 1e-8 m:

| carrier | distance, speed in space | distance, speed as above | quartic, two factors |
|---|---|---|---|
| 10 crossings (two on a fat ring) | 27–281 | 27–281 | 21–209 |
| 12 carriers along a 50 mm ring's 5 mm tube | 123 to >300 000 | 7–59 | 1–47 |
| 3 along a thin tube (`R/r` = 1e5) | >300 000 | 7–35 | 1–15 |
| 3 round a meridian, 1e-7 to 1e-6 m off | 511–262 143 | 511–262 143 | 63–1525 |
| 5 sphere and wall crossings | 17–73 | 17–93 | (amplitude sum) 11–83 |
| 8 along a sphere's parallel or round a wall | 2047 to >300 000 | 7–27 | (amplitude sum) 1–23 |

Example: a circle of radius 55 mm round the outer equator of that ring, its centre 10 µm off the axis. It crosses the tube twice, at a sine of 2e-4. Speed in space: 3241 cells; at 1 µm off, 35 237. Speed as above: 15 cells at both.

**Premise check (sure, measured against exact rationals).**
1. The defect is two readings: a value taken off a whole-turn expansion, and the torus quartic expanded about the torus's centre (off by 1.6e-9 to 1.9e-9 m at `R = 100`, `r = 1e-3`). The distance at the point is off by 1e-14 m there.
2. The jet's charge is load-bearing today. Re-pose first, then delete it; its pinned row certifies a false miss otherwise.
3. **No bound computed at `f64` "cannot come out low".** Each comes out low by its own rounding. As it enters a clear decision that was at most 0.8 `u·size` for the distance to the core, 2.6 `u·size` for the speed read as above, and 14 `u·size` for the two-factor quartic bound (`u` the rounding unit, `size` the carrier's reach plus `R`). The admission floor is 16 `u·box`. The distance bounds sit well under it and the quartic's sits at it.
4. The ellipse × torus walk does not read the jet; it reads the harmonics.

**The final states.**

**A — the distance, speed and bend read as above (recommended, likely).**
- Makes true: one function for signs, cells and roots, in metres. Nothing converts `|F|` to metres, nothing requires a ring torus, and no quartic exists to be read. The bound names no kind of conic beyond the two rates.
- Leaves: no credit for a carrier that winds round the tube (round a meridian, or near a Villarceau circle) at a small definite stand-off. Measured: 511 cells at 1 µm off a 5 mm tube, 32 767 at 0.1 µm off a 1 m tube. Past the budget it is a typed refusal, not a wrong answer. Today's meridian rung reads only a carrier lying on a meridian within the band.
- Changes the shared walk's contract to "the door supplies a cell's bounds" (today a jet plus one fourth-derivative bound).
- Reversible: a tighter bound for the winding case can be added behind the same contract.

**B — the torus quartic set up about the nearest core point (`geom_core::spline::compose::TorusPose`), bounded through its two factors.** My previous recommendation.
- Gains: fourth order, so the winding case stays inside the budget (63–1525 cells), and the existing order-4 walk is kept.
- Costs: two functions kept in step (the quartic for cells, the distance for roots and bands, joined by the quartic's size per metre over the cell); a ring torus only; a bound whose rounding sits at the admission floor.
- Coherent. Second.

**C — the distance with the conic's speed in space.** One function, but past the budget on any carrier along the surface, from a 50 mm ring at 10 µm. Against. (sure)

**Is this a fork?** The function: no, one answer, and "Float rounding" already names it ("re-posed (as a distance)"). The cell bound's speed: no, it is measured. One real choice remains: whether a carrier winding round the tube at a sub-micron stand-off must be answered by the walk (B, or a later tighter bound under A) or may refuse (A as it stands). I lean to A as it stands.

**Ratified text.**
- The CONIC row's record of your answer to PR 7523 says the conic polynomial answers "values and derivatives with a rounding bound read at the point, … the magnitude its rounding is metered against". That contradicts PR 8299. Wording: *values and derivatives at a point (plain at `f64`, an enclosure at `Interval`), and its magnitudes over a window.* Under A the record's degree-4 torus polynomial and its ladder clause have no reader left. The sentence was agent-written; I did not open the thread. (sure on the conflict, likely on the wording)
- One sentence for "Float rounding": *a function of a carrier's parameter is read at the carrier's point, as a distance; its expansion about a centre gives amplitudes and phases, never a decided value.* (likely)

**Confidence.** The function is the distance: sure. The speed must be read as above: sure on the measurement, likely on the form. A over B: likely. `Interval` on these forms: not run.

## For the orchestrator

**Your three questions.**

1. **Is my round-2 argument answered?** In part, and it changes my recommendation.
   - *"One function for signs, cells and roots, in metres"* is a real property of the final state, and my round-2 answer gave it up. What it held in its place was credit for a carrier along the surface. This round I found that the credit does not need the quartic. The distance walk lost it only because its bound read the conic's speed in space. Read as the radial or half-plane rate, the same second-order bound has the credit. So I now hold both.
   - *Can the two-factor remainder come out low?* Yes. Re-measured as it enters a decision: up to 366 `u·size` at a whole-turn cell, but only in cells whose remainder is 100 times the tube radius, which cannot clear; at most 14 `u·size` in a cell that can. That is at the admission floor (16 `u·box`), not under it. Is it acceptable under the principle? As a short chain of dot products it is the kind "computed as if exact", but it is the weakest of the three bounds by that test, and I no longer rest the recommendation on it.
   - The other report's "a magnitude bound and the distance's bound cannot come out low" is not right as stated. The distance to the core read high by up to 0.8 `u·size`, which puts `speed²/ℓ` low by up to 3.4e-8 of itself at `R = 1000`, `r = 1e-5`. It is a matter of degree, and the degree favours the distance.

2. **The seven poses.** None runs along the tube: a tilted circle, a circle through the axis, two thin-torus crossings, an ellipse, two kilometre circles dipping in. They are the same kinds my round-1 prototype used. Its counts do not contradict my column D. On those kinds I get 27–183 for the distance walk and 21–123 for the quartic, which agrees with its 28–160 and 16–148: cell count does not choose on crossings. **One correction to my round-2 table:** the 10 567 and 12 437 I gave the distance walk on a long ellipse came from my prototype reading the ellipse's greatest speed round the whole turn. With the speed over the cell it is 103. The along-the-tube rows stand, re-measured at ordinary proportions (column 1 above).

3. **What moved, what did not.**
   - *Moved:* from the quartic back to the distance. Round 2 withdrew the distance on cells; the cells were the bound's speed, not the distance. Agreed with the other report now: the function, the walk's contract, the conversions and the quartic going, the ladder retiring in these doors (I had softened that to a choice of two; with no quartic and no harmonics there is nothing for it to read), the PR 7523 wording, the README sentence, extremes as the distance at the phase's points.
   - *Moved:* the quadrics take the distance walk too, with the radial rate. The amplitude sum goes with the harmonics.
   - *Did not move:* a carrier along the surface must not cost the budget. The other report's walk, as written ("`speed` and `bend` are the conic's"), does. That is the one amendment I hold, and it is measured.
   - *Did not move:* the squared distance and the height are the two forms everything is read through. They now feed the distance's rates instead of a quartic's factors.

**What was measured, and how.** Python only, in a scratch directory of my own, removed. No cargo, nothing at `Interval`, repository untouched (`git status` empty).
- *Cells*: one walk (value and slope at the middle, clear / monotone / bisect; a cell clears on a margin over 1e-8 m; a cell under 1e-9 m of arc is refused), three torus bounds and three quadric bounds, about 55 poses. Cells count every node visited. In both distance walks the speed in space is read over the cell.
- *The half-plane bound's form*: `ρ′ ≤ |S′|/2ρ_lo`, `ρ″ ≤ |S″|/2ρ_lo + ρ′²/ρ_lo`, `|S′|` and `|S″|` over the cell as the lesser of the whole-turn amplitude sum and the middle's value plus the next amplitude times the half-width; `z′`, `z″` likewise. Checked against sampled second differences of the distance on 5 poses (ratio at most 0.77).
- *Lowness*: exact rationals against `f64` in a randomly turned frame, four near-surface families on five tori for the two-factor bound, two families on four tori for the half-plane speed, 3000 points near three tubes for the distance to the core.
- *Prototype limits*: no `Tolerance` door, no tangency setup, no slack meter. A Villarceau-like carrier within 1e-6 m of a thin tube (crossing sines near 1e-8, under the tangent-pose threshold) drew spurious roots and refusals from the half-plane walk (8 roots, 1737 refused pieces, 104 715 cells) and 4 roots in 197 cells from the quartic. I read both as the tangent pose's to refuse, and excluded the row.

**Not checked.**
- The cone. Its distance to the nappe is linear in `ρ` and `z`, so the same two rates should bound it; not measured.
- What today's walk answers on the along-the-tube and winding poses. Today's coaxial rung decides a near-coaxial circle by its residual at one point against a spread; under A the walk does that in 7 cells, so whether the rung still earns its place is the unit's to check.
- Whether the first-harmonic lane's poses become plain walk answers. With the radial rate a circle along a sphere's parallel is 7 cells, which supports it; I did not trace the lane's consumers.
- The crate's own walk under an order-2 contract (`Taylor::over` wants order three or more).
- An ellipse held on its arc with a far centre; `Interval`; PR 7523's and PR 8299's threads.

**Sequencing.** As the other report cuts it: the walk's contract, the quadric doors, the ladder's retirement, the torus, the tangent-pose reach. The half-plane and radial rates belong in the first cut, because without them the quadric doors lose the poses the first-harmonic lane and the coaxial rung answer today. `conic_torus_jet`'s charge must not be deleted by the pads unit (U1) before the torus cut lands.

**Off the question.** Unchanged from round 2, plus the other report's list (`parallel_roots`' `acos` charge, `meridian`'s world-origin charge, `CircleSphereHarmonic::frame_error`, the uncalled arc-range readers), which I did not re-verify.
