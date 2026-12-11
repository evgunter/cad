## For Ev

**Recommendation (likely): `sphere_pole_left` should read neither thing. Delete it and have STEP import read a pole's side through the point-in-face doors, as tier 3 already does.** A lens narrower than the band then reads loudly unread (`SideUnread::Banded`), which is the right answer for it. If the closed form is kept instead (answer B), both sites are decided at the band on re-posed quantities, never against rounding and never at `Interval`.

Terms used below:
- *Closed form*: `sphere_pole_left`'s reading. It projects the loop from the pole and sums each arc's sweep and each junction's turn, a whole turn whose sign is the side.
- *Doors*: the point-in-face doors (`topo::sphere_region`). They walk a path on the sphere from the point and read the closest crossing of the boundary.
- *Walk*: `chart_singularity::walk_loop`, the sampled fallback that import uses when the closed form declines a loop.
- *Cusp*: a junction whose two tangents are antiparallel, so its turn is +π or −π.

### Premise check

1. **The function has one consumer, and it is already owed a deletion.**
 - `sphere_pole_left` is reached only through `chart_singularity::locate`, which only step-import's normalization calls (`normalize/singularity.rs`).
 - Tier 3 left this reading for the doors in PR 6307.
 - The open issue `work/importgate/import-reads-a-chart-singularitys-side-by-the-chart-walk-tier-3-is-to-leave.md` owes import the same move and lists what retires with it.
 - DESIGN `[topology.tiers]` says "Whether a point lies in a face has one reading, the point-in-face doors'". That sentence arrived in an `[ev]` PR (commit `c27480ff93`).

2. **"Right for a lens narrower than the band" is not a goal to keep.**
 - DESIGN `[topology.census]` reads two edges that share their end vertices by their largest distance apart: definite is legal however thin, in the band refuses, Zero is a coincidence. So a lens narrower than the band is not a face a finished body can hold.
 - A pole's side of such a loop is the same fact as which of the two arcs lies left of the other. That is exactly what the band holds, so `[intrinsic.no-guess]` says not to pick.
 - The code's reason ("the side its loop leaves a pole on is still its turning's") is true of the stored digits only. It came from an agent's fix pass (commit `96a64f2866`, 2026-10-30), not from you.
 - The track's seed, "decide the cusp at the band", was right.

3. **The junction turn is not part of the question.**
 - A pole's side of a loop depends on the pole's distance from the loop and on how far the loop is from touching itself. Both are band facts.
 - Only the turning formula needs a turn at a junction. The doors read crossings and no turn.

4. **The pole-plane reading goes to rounding because its band form is mis-metered.**
 - The height in metres over a small circle's plane is the pole's distance to the circle times ρ/R (ρ the circle's radius, R the sphere's).
 - So a band on the height calls a pole "in the plane" when it is many bands clear of the circle. The function's doc says as much: "a pole off a small circle on its tangent side".
 - The well-conditioned quantity is the pole's distance to the circle.

### Answer A: one reading, the doors (recommended)

- **What it makes true.**
- Import places a pole on the boundary with `place_on_boundary` and off it with the face's door. Import and tier 3 cannot disagree about a pole.
- `sphere_pole_left`, `PoleLeft`, `Cusp`, `require_turn_read`, `plane_side`, `Sides` and the walk are deleted.
- `sphere_loop` has one cusp reading, props' band one (`require_cusp_free`).
- **Rounding.**
- The four listed production sites in `props/curved.rs` and the walk's one in `chart_singularity.rs` go by deletion.
- The door's own modules hold none: I grepped `region`, `sphere_region`, `cone_region`, `ray_walk`, `contain` and `splitting/containment` (sure).
- **A lens narrower than the band**: every path's closest crossing ties with the other arc inside the band, so it reads `Side(Banded)` and import refuses with that margin.
- **A legal tangent junction** (a tied vertex whose two edges part at second order) is read, because no turn is read. Today it leaves the closed form for the walk.
- **What it leaves possible**: the doors may refuse a near-band pose that the closed form decided. That is loud, and it is the same refusal tier 3 would give the imported body.
- **What it needs**: an entry to the doors over import's loops before a body exists. The door's own rows already build its edges by hand with made-up keys, so this looks mechanical (likely). The issue rates it cost M.
- **Reversal**: the closed form would have to be rebuilt.

### Answer B: keep the closed form, at the band

- **Junction.** The cusp pose is decided first, at the band, on the chord `|d + a|` levered at the sphere's radius. This is the existing `require_cusp_free`, and the `Cusp` switch goes.
- Definite: the turn is the `atan2`.
- Zero or in band: unread, and the loop falls to the walk.
- **Pole against an arc.** The reading is the pole's signed distance to the arc's circle along the sphere, `R·(atan2(ρ, t) − atan2(|â×(p−c)|, â·(p−c)))`, decided at the band. Here â is the circle's axis, c the sphere's centre and t the circle centre's offset along â.
- Definite: its sign is the arc's circulation.
- Zero: the arc's image is read from its start tangent and chord alone. This is sound because a pole within ε of the circle and past Kε from the arc gives an image that sweeps under half a turn.
- In band: `Banded`.
- **What it makes true**: props' `pole_side` and import's reading become one function. Nothing holds a rounding charge at these two sites.
- **What it leaves**:
- A second instrument beside the doors, against `[topology.tiers]`.
- The walk, with its own rounding charge, for every loop the closed form declines. That includes every tied vertex.
- **Reversal**: easy.

I checked the half-turn claim numerically. Over 99,383 random arcs whose image sweeps at least half a turn, the pole's distance to the circle was never under 0.715 of its distance to the arc, in tan-half-angle; the bound I derived is 1/√2. So a ratio of 1/K is safe for any K > √2 (likely).

### Not defensible: keep the rounding-level decisions and evaluate them at `Interval`

This satisfies the letter of "what must account for rounding is evaluated at `Interval`". But it answers a question the band says has no answer, and it keeps a reading no finished body can use.

### Worked example

A unit sphere at band (1e-6, 1e-5). The face is a lens of two section circles through the same two points, their planes 1e-9 rad apart, far from both poles. This is `thin_lens_far_from_poles`' narrowest row.

- **Today**: the tips' chord is about 1e-9, far above the rounding charge of about 4e-15. The turn is read and both poles are decided outside the lens.
- **Under A**: every path from a pole meets the two arcs 1e-9 apart, the order is in band, and the result is `Side(Banded)`.
- **Under B**: the cusp is in band, the walk's area does not clear its bound, and the result is `Side(Straddle)`.
- **Either way** the file was never importable: the gate refuses two edges 1e-9 apart that share both ends.
- **At width 1e-3** all three decide, and agree.

### Ratified text

None changes in `docs/DESIGN.md`; A brings import under `[topology.tiers]`. In `crates/geom-brep/README.md`, the sentence "On a sphere loop of circle arcs `locate` takes a pole's side from this lane's own stereographic turning (`sphere_pole_left` …)" describes the code and is re-worded with the change.

### Confidence

- Recommendation A: likely.
- A sub-band lens should be unread: likely. It is the one judgement here that is yours: the test row above was written to demand the opposite.
- `sphere_pole_left` is import-only: sure.
- B's two re-posings are sound: likely.

## For the orchestrator

**Errors or slack in the brief**
- "The side of its loops a sphere face lies on" is `sphere_loop_side`'s question (props, tier 3 check 6). `sphere_pole_left` answers which side of one loop a pole lies on, for import only. The brief's "which faces, which verbs" has the answer "sphere faces of an imported STEP file, at `f64`".
- The function is generic over `T: Decide`, but import calls it at `f64` only. The Interval lane's reading of the same pole is the door (tier 3).
- On `PoleLeft::NoClosedForm` the caller does not refuse; it falls to the walk. A refused cusp today therefore reads by the walk's area, or `Straddle`.

**What I assumed or could not check**
- The checkout is shallow. `git log -S` gave `c27480ff93` ("[ev] DESIGN tier 3: one region per face") for the one-reading sentence and `96a64f2866` for `Cusp::Rounding`. I did not open PR 6307 or the `[ev]` PR's comments.
- I ran nothing in the tree and made no worktree. The two numeric checks were inline Python replicas of the formulas. Nothing is left to remove.
- A's key-free door entry: I saw that `sphere_region`'s rows build `RegionEdge`s with `EdgeKey::from(KeyData::from_ffi(..))`. I did not trace `Charted`, pcurve needs, or the cone door's entry. Import's `nappe` and `holds` also read the walk, so the cone has to move in the same change.
- Under A some rows flip: `thin_lens_far_from_poles` (widths below the band) and the fuzz rows that count closed-form decisions. I treated those as cost, not as evidence.

**Sequencing, if A is taken but the door entry is not first**
- Deleting `require_turn_read` (so `sphere_loop` loses its `cusp` parameter) is a strict step toward A and removes one site now.
- The pole-plane site has no such step; it leaves with the function. If the track cannot wait, B's distance-to-circle re-posing is the interim. It should not be a band on the height.

**Suspected defect off the question, unverified in the tree: props' `pole_side`**
- `pole_against_arc` decides `props_sphere_pole_plane` on the height in metres. When that reads Zero and the pole is decided off the arc's span, `circulation(arc, Sign::Zero)` returns +1 by fall-through.
- Replica: unit sphere, circle radius 0.01, pole 5e-5 inside the cap (height +5.0e-7, Zero at band (1e-6, 1e-5)), arc the whole circle less a gap of half-width 2e-5 about the pole's foot. The true image sweep is −4.76; the formula with c = +1 gives +7.80, which is 4π off.
- A loop with such an arc would read the wrong side: a keyhole or notched small circle near a pole. The reading cross-checks the sense bit, so the likely symptom is a false refusal of a valid face.
- Not checked: that `arc_point_margin` decides Negative at that gap, and `classify_as`'s Zero arm.
- It belongs in `work/` as an issue against `props/curved.rs`. I am read-only and did not file it. The fix is B's meter, the pole's distance to the circle, whatever is decided about import.

**Related open rows A would close**
- `work/importgate/import-reads-a-chart-singularitys-side-by-the-chart-walk-tier-3-is-to-leave.md`.
- Through it, `work/restfront/a-loop-the-chart-singularity-walk-cannot-certify-is-exempt.md`.
- In `scripts/gates/bare-rounding-sites.tsv`: the `chart_singularity.rs prod 1` row, and four of `props/curved.rs`'s prod count.
