## For Ev

**Recommendation (likely), narrowed by round 2.** Import reads a pole's place in a sphere face through the point-in-face door and `sphere_pole_left` is deleted. The closed form itself survives in both reports: it already lives in props as `pole_side`. Everything the two reports agree on lands there, with the other report's lever. So the difference is only which reading import calls.

Terms:
- *Closed form*: the stereographic turning sum over a loop of circle arcs (`pole_turning`).
- *Door*: the sphere point-in-face door (`topo::sphere_region`), which reads the closest boundary crossing along paths from the point.
- *Walk*: `chart_singularity::walk_loop`, the sampled chart-area reading.
- *Cusp premise*: `props_sphere_loop_cusp`, the junction chord `|d + a|` times a lever, decided at the band.
- *Zero*: decided below the band's lower edge.

### 1. What moves me, and whether my argument is answered

**I adopt three things from the other report.**
- **The cusp premise's lever is the shorter arc's reach from the junction, not the sphere radius.** This is the number `[topology.census]` reads for two cells that share a vertex: "its length times the sine of the angle between them … with the cell's own extent as the arm". At the sphere radius the definite arm claims a turn's sign that a short edge does not fix.
- **An in-band premise must not fall through to another instrument.** My answer B in round 1 had this hole.
- **The reflection argument.** A lens narrower than ε is within ε of its mirror image, which runs the other way round. That is a better proof than mine that such a lens has no side.

**I correct two things in my own round-1 report.**
- The walk and `Sides` do not delete. Tier 3 still reads a spindle sheet's apex through `chart_singularity::holds`, because that sheet's door leaves a point on its axis unread. Only the sphere arm goes, so the walk's own rounding entry stays.
- I wrote as if deleting `sphere_pole_left` removed the closed form. It does not: props keeps it.

**Three points in the other report do not hold against `origin/main`.**
- **Tier 3 does not read a sphere pole through `locate`/`holds`.** It reads `place_on_boundary` and then the door (`validate.rs`, the chart-singularity arm). So "one premise shared by props, import and tier 3" is not what that state gives: import and tier 3 would still read one pole by two instruments.
- **Its Zero arm still goes to the walk, and the walk reads a lens narrower than the band.** I measured this on the crate (unit sphere, two section circles through one chord, poles 0.64 from the lens):

| widest gap | band (zero, escalate) | tip chord | walk area / error | walk reads |
|---|---|---|---|---|
| 1e-2 | (4e-2, 4e-1) | 1.25e-2 | 1.59e-2 / 1.17e-2 | decided |
| 1e-3 | (4e-3, 4e-2) | 1.25e-3 | 1.60e-3 / 1.47e-3 | decided |
| 1e-4 | (4e-4, 4e-3) | 1.25e-4 | 1.60e-4 / 1.47e-3 | `Straddle` |

- In each row the cusp is Zero under either lever (chord × 1.6 is below the zero).
- The walk's numbers are identical at a band 400 times finer; nothing in its decision reads the band.
- The cut-off scales with the sphere: a gap of about a thousandth of the radius. On a 0.25 mm corner sphere at ε = 1 µm that is a 0.25 µm lens, a quarter of ε, read.
- So that design refuses the in-band lens and reads the narrower one. Closing the hole means refusing every Zero cusp, which also refuses every legal tangent junction unless a second-order tie reading is added.
- **It does not mention `[topology.tiers]`** ("Whether a point lies in a face has one reading, the point-in-face doors'") or the open issue that already owes import that move.

My argument is therefore not answered. It is narrowed: with both poses at the band, two instruments can no longer give different sides. They can only refuse different poses.

### 2. The whole final state

**What each consumer calls**

| consumer | question | reads |
|---|---|---|
| STEP import normalization (`scan`, and `holds` at a stated wrap tip), sphere face | is the pole in the face | `place_on_boundary`, then the door over the file's loops |
| tier 3 chart-singularity arm, sphere | the same | `place_on_boundary`, then the door (as today) |
| props (`sphere_face`) and tier 3 check 6 (`boundary_material_sign_loops`) | which side of its loop holds no pole, to check the sense bit | `pole_side`, the closed form |
| tier 3, spindle sheet apex | is the apex in the face | `holds` and the walk (as today) |

**What changes in the code**
- Deleted: `sphere_pole_left`, `PoleLeft`, `Cusp`, `require_turn_read`, `plane_side`, and the sphere arm of `Sides::left_holds`. All four listed rounding sites in `props/curved.rs` go with them.
- `sphere_loop` has one cusp premise, at the band, levered by the shorter arc's reach.
- `pole_side` reads the pole against an arc as its signed distance to the arc's circle along the sphere, at the band. Definite gives the circulation. Zero or in band leaves it unread, which `pole_turning` needs only for an arc whose image sweeps half a turn or more.

**What the three cases read**

| case | import and tier 3 (door) | props (`pole_side`) |
|---|---|---|
| lens narrower than the band | unread: every path meets the two arcs tied or in band; import refuses | refused by the cusp premise, in band or Zero |
| legal tangent junction (two edges leaving a vertex along one ray, parting at second order) | read; the door reads no turn | refused by the cusp premise, as today |
| pole a band off an arc | read past about twice the band; nearer may be `Banded` | read, except in a thin shell described below |

- **Tangent junction in props.** Reading the turn as ±π by the two arcs' curvatures is a lane nobody has built, and I would not build it for this.
- **Door, pole a band off an arc.** The figure is the tree's own row (`points_beside_a_domes_far_pole_read_out`); I did not measure the door.
- **Props, pole a band off an arc.** The circulation is needed only when the image sweeps at least half a turn. That requires the pole's distance to the circle to be at least 1/√2 of its distance to the arc (derived; 99,383 random arcs, least ratio 0.715). So props refuses only where the distance to the circle is in band and the arc is within √2 of it. A pole on the circle's continuation and clear of the arc always reads.

**What it needs.** An entry to the door over import's loops before a body exists. The cone goes with it (import's `nappe` reads the walk).

### 3. The question beneath

It is not "does the closed form survive". It is: **is import asking the point-in-face question, or the loop-side question?**

- The closed form answers the loop-side question: given a loop, which side holds a pole. Props needs that to check a sense bit, and `[topology.tiers]` names it as a reader of its own ("a chart-free reader (Gauss–Bonnet, 3-D flux) reads the surface boundary").
- Import asks whether this pole lies in this face, so that it can make the pole a vertex. That is the point-in-face question, which `[topology.tiers]` gives one reading. Import's own module doc says the pass "is filed to follow" tier 3 there.

So my answer is the door, and the tree has already said so.

**If you would rather import kept the closed form**, the other report's state is sound once two things are added: a Zero cusp refuses rather than going to the walk, and you accept that a file import passes can be refused by tier 3 at a pole, and the reverse. It never gives a wrong side.

### Confidence
- Import to the door: likely.
- The walk reads a lens narrower than the band: sure (measured).
- Tier 3 reads the door for a sphere: sure.
- The half-turn bound: likely.
- The door's behaviour on the three cases: likely (read from its docs and rows, not measured).

## For the orchestrator

**Measurement**
- I made a detached worktree at `origin/main` (`4b3825279a`, which had moved since round 1; the code in question is unchanged) with one uncommitted example in `crates/geom-brep/examples`. It called `locate`, `walk_loop` and `loop_holds_on_left` on hand-built lenses.
- Built under `with-build-slot.sh -n` with its own target directory (53 s). Both the worktree and the target are removed and the worktree list is pruned.
- Today's `locate` read `Outside` for both poles in every row, including gaps of 1e-4 and 1e-5 where the walk straddles. That is the rounding cusp at work.

**Checks of the other report against the tree**
- Right: `classify_as` maps in band to `PropsError::Escalated`; `sphere_pole_left` turns every `sphere_loop` error into `NoClosedForm`; `Sides::left_holds` then walks; no test names the two predicates.
- Wrong: the caller list. `topo::validate` calls `holds` only inside the spindle sheet arm; a sphere pole goes to `crate::one_region`'s door.
- Its off-question item (b), the walk's rounding charge, is real. It stays under either state while the sheet apex reads the walk.

**Not checked**
- The door on a sub-band lens, a tangent junction, or a pole one band off. I relied on `sphere_region`'s module doc, the closed two-leg issue's rows, and tier 3's comment.
- Tier 3 lists "no path of whose door settles" as exempt, not refused. Import must refuse on it (its existing `unreadable` text fits); the implementer should confirm which of the two a tied lens returns.
- Whether `Charted` or pcurve data blocks a body-free entry to the door.

**Carried from round 1, still unfiled**
- The suspected wrong side in `pole_side` when the plane reads Zero and the pole is off the arc (`circulation(arc, Sign::Zero)` returns +1; the replica was 4π off). The agreed distance-to-circle re-posing fixes it only if the Zero arm leaves the circulation unread rather than defaulting it. Say so in the spec.

**Sequencing**
- The props re-posings (lever, distance to circle, Zero unread) do not wait on the door entry and remove no call site import needs.
- Deleting `require_turn_read` before the door entry lands would send every in-band or Zero cusp to the walk, which reads some (table above). If the deletion goes first, the interim must map an in-band or Zero cusp to a refusal in `sphere_pole_left`, as the other report's part 2 does, extended to Zero.
