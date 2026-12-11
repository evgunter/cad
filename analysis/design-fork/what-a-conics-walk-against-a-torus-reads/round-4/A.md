## For Ev

**Recommendation (likely).** Every one of these readers reads the conic's distance from the surface's spine, at a point of the conic, in metres. The spine is a sphere's centre, a wall's axis, or the torus's core circle (the circle the tube runs round). The values are plain numbers at `f64` and an enclosure at `Interval`. The walk keeps its present third-order shape, and its cell bound is the distance's own:

- **Function.** `δ = D − r` on a sphere or wall (`D` the distance from the centre or the axis). On a torus, `δ = hypot(ρ − R, z) − r` (`ρ` the distance from the axis, `z` the height). The walk reads `δ`, `δ′` and `δ″` at the middle of each cell, as signed values.
- **Bound over a cell.** It bounds `|δ‴|` by `3v³/g² + 3vA/g + J`. Here `g` is the least distance to the spine over the cell. `v`, `A` and `J` bound the first three derivatives of what the distance actually sees: the radial rate on a sphere or wall, and on a torus the conic's image `(ρ, z)` in the half-plane through the axis.
  - Those rates come from the two simple forms along the conic: the squared distance from the axis or centre, which has degree 2, and the height, which has degree 1. Each form's derivatives are bounded by its own amplitudes round the turn. Every amplitude is a short chain on the stored numbers, a difference of squares formed as `(a − b)(a + b)`.
  - Where a cell may reach the spine or the axis, it is decided on its value alone.
- **Roots.** A root is placed by `|δ| / least slope`. The count is at most twice the degree that the two kinds give. A crossing too shallow to place is the tangent pose, decided first, with its band reaching to the run's rounding reach through the one `Tolerance` door.
- **Whole-turn readings.** Each is the distance read at the point the phase names, plus or minus the amplitudes. No reader reads an expansion's constant term or its value.
- **These go:** both harmonics structs and their `terms`; `noise`; `Terms`; the `Rounded` in the jets; `conic_torus_jet` and `conic_torus_implicit`; `ring_floor` and the floor, ceiling and reach that convert `|F|` to metres; `CEILING_PAD`; and the half-angle ladder in these doors.

**Is it a question?** I think no longer. The two reports had come down to a trade:
- the distance as one function, which refused a carrier winding round the tube at a small stand-off;
- against the quartic, which answered it at the price of two functions kept in step.

That trade was an artefact of the distance being bounded at second order. Read at third order, which is the order the shared walk already uses, the distance answers the winding case inside the budget. So it holds all three properties at once: one function, credit along the tube, and credit round it.

**Measured.**
- **On the crate (main at `b513b6bb`).** I ran a circle winding round the tube at 1e-3 to 3e-8 m off a meridian, at band 1e-9/1e-8, on tori with `R/r` of 4, 10 and 1000: concentric, shifted, and tilted 1e-3 rad.
  - Main answers it today: 45 of 48 are certified `Miss`, each in about 0.1 ms.
  - Three refuse. Two are shallow true crossings that the tilt creates, refused on the root slack. The third is a `Tangency` at 3e-8 m off.
  - So a final state that refuses this case at sub-micron stand-offs is a newly refusing class.
- **Prototype walks (Python), cells per whole turn, band 1e-8 m, budget 4096.**

| carrier | distance, 2nd order (amended) | distance, 3rd order |
|---|---|---|
| winding 1e-6 / 1e-7 m off a 5 mm tube | 804–840 / 2032–2804 | 208–220 / 456–496 |
| winding 1e-6 / 1e-7 m off `R = 1`, `r = 0.25` | 4080 to over budget / over budget | 764–804 / 1748–1952 |
| winding off a 1 mm tube | 240–1224 | 112–240 |
| along the core; round the outer equator 1e-7 m off | 16 | 16 |
| crossings (tilted circle, thin torus, ellipse) | 44–84 | 46–86 |

For comparison, the other measurement puts the quartic's two-factor bound at 63–1525 cells on winding carriers. I sample-checked the third-order bound against `|δ‴|` on four kinds of pose: at most 0.36 of it.

**Final states.**

**A — the distance at third order (recommended).**
- *Makes true:* one function for signs, cells and roots, in metres, on any torus (no ring condition). Nothing converts `|F|` to metres. The walk's contract stays "a jet at the middle and a bound over the cell", which is the order `Taylor::over` already takes.
- *Rounding:* its bounds are short chains on stored numbers. The other measurement puts the distance's own rounding at 0.8 `u·size` and the rates' at 2.6 `u·size` (`u` the rounding unit, `size` the carrier's reach plus `R`), well under the admission floor of 16 `u·box`.
- *Leaves:* divisions by `g` and `ρ`, each made only on a cell already decided off the spine.
- *Reversible:* yes.

**B — the quartic set up about the nearest core point (`geom_core::spline::compose::TorusPose`), with the two-factor bound.** This was my round-3 recommendation.
- *Makes true:* sound, with no division, and the fewest cells.
- *Costs:* two functions kept in step (the quartic for cells, the distance for roots and bands, joined by the quartic's size per metre). It works on a ring torus only, and its bound's rounding reaches the admission floor (measured at 14 `u·size`).
- *Verdict:* coherent, but second now that A answers the case B was kept for.

**Second-order distance — rejected.** It refuses winding carriers that main answers today. **The distance with the conic's speed in space — rejected.** It runs past the budget along the tube. **Whole-turn harmonics with a wider band, or leaving it to `Interval` — excluded** by "Float rounding" itself.

**Premise check (sure).**
1. The defect is in two places only:
   - values read off a whole-turn expansion;
   - the torus quartic expanded about the torus's centre. On the pinned thin-torus row this is off by 3.2e-10 m; read as a distance or set up about a core point, it is off by 8e-16 m.
2. The jet's charge is load-bearing today. Re-pose the reading first, then delete the charge; deleting it first certifies the false miss its pinned row describes.
3. The ellipse × torus walk does not read the jet. It reads the harmonics.

**Ratified text.**
- The CONIC record of PR 7523 (agent text you approved) has the conic polynomial answer "values and derivatives with a rounding bound read at the point". That contradicts PR 8299. Proposed wording: *values and derivatives at a point, and the amplitudes of its simple forms round the turn.* Under A the record's degree-4 torus polynomial and its ladder clause are left with no reader.
- Optionally, one sentence for "Float rounding": *a function of a carrier's parameter is read at the carrier's point, as a distance; its expansion about a centre gives amplitudes and phases, never a decided value.*

**Confidence.**
- The function is the distance: sure.
- Third order is needed for the winding case, and suffices for it: likely (measured on a prototype, not on the crate's walk).
- Retiring the ladder: likely.

## For the orchestrator

**What moved, what did not.**
- **Moved: from B back to the distance, but at third order, not the other report's second.** The other report's amendment (speed and bend read in the half-plane) is right in form; I re-derived it. My round-3 argument (along-tube carriers break the distance walk) is answered by it: my order-2 run gives 16 cells along the core and on the equator. The winding row of its table also reproduced (840 to over budget).
- **New this round:** the winding cost is the order, not the function. With winding, `δ″ = |γ′⊥|²/g + n̂·γ″`, the sum of a cross-speed term and a bend term, where `γ` is the conic's image in the half-plane and `n̂` the unit direction from the core. The two cancel, so the true `δ″` is near zero. A second-order magnitude bound cannot see that cancellation. Reading `δ″` at the middle as a signed value and bounding `δ‴` over the cell does. Cell size grows from about `√(2s/r)` to `(2s/r)^{1/3}`, for a stand-off `s` from a tube of radius `r`.
- **Moved: the ladder retires in these doors.** With no quartic and no harmonics left there is nothing for it to read. I agree with the other report on this.
- **Not moved:** the PR 7523 conflict, the order hazard on `conic_torus_jet`, and amplitudes as short chains formed as products of lengths.
- **Lowness:** acceptable where a bound is a short chain on stored numbers, which the admission rule covers. On that test the distance's bounds sit well under the floor and B's sits at it. I agree with the other report's measured amounts and do not rest the choice on them.

**Measured, and how.**
- **Crate:** a throwaway test module appended to `curve_face/circle_torus.rs`, in a detached worktree of `origin/main` (`b513b6bb`), built through `with-build-slot.sh` with its own `CARGO_TARGET_DIR`. It called `circle_torus_roots` on 48 winding poses. Worktree and target are now removed, and `/home/user/cad` is untouched.
- **Python:** the order-2 and order-3 distance walks (value, slope and second derivative at the middle; clear, monotone, bisect; a cell clears on a margin over 1e-8 m), plus a finite-difference check of the third-order bound on random cells. Removed.
- **Prototype limits:** no `Tolerance` door, no tangent pose, no slack meter. The order-3 `|δ‴|` bound is mine and is checked only by sampling (ratio at most 0.36).

**Not checked.**
- Whether the walk (`half_angle::subdivision`) under the order-3 contract matches the prototype's counts.
- The cone under the half-plane rates.
- An ellipse held on its arc with a far centre.
- `Interval`.
- Who builds sub-micron winding carriers. A torus face's meridian edge (a pipe elbow's end) read against a coaxial torus whose tube is off by a modelling or import slop is the plausible source.

The answer must be reported to Ev before it lands: if a unit lands the distance at second order, that class newly refuses (crate run above).

**Sequencing:**
1. The walk's contract at order 3, with the half-plane and radial rates.
2. The quadric doors.
3. The ladder's retirement (`hone/half-angle-ladder-escalates-in-its-own-metric`).
4. The torus.
5. The tangent-pose reach, with or before the root slack loses its `Rounded`.

The pads unit (U1) must not take `conic_torus_jet`'s charge before step 4 lands.

**Off the question:** unchanged from earlier rounds — `parallel_roots`' `acos` charge, `meridian`'s world-origin charge, `CircleSphereHarmonic::frame_error`, and the uncalled arc-range readers that U0 does not list.
