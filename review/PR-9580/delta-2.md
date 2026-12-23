# PR 9580, delta read 2

Read of `b1d2d2c9b7..2f8f5a282f` on `oneround/ev-admission-floor-wip`
(one commit, "a plane x cone section holds its rulings where it is
cut"). Brief: `briefs/admission-floor-delta-2.md`. Findings of delta 1
about rows and tables are left out, as asked.

## Verdict

**APPROVE.** The four claims hold. 0 MAJOR, 2 MINOR, 5 NOTE, 3 style.

No other mint stores a carrier at a cone's apex, and none of the natural
bodies I built about a slender cone is refused by the door.

## What was run, and what was only read

In a detached worktree of `2f8f5a282f`, my own target directory, sweep's
test binary built once with three switches of mine: the fix undone, the
stored-extent door off, and a probe row.

| check | result |
|---|---|
| the six new rows, fix in, at 1e-9 and 1.37e-12 | 6 of 6 pass at each |
| the six new rows, fix undone (both hunks) | 4 red at 1e-9 (tank, tube); 2 red at 1.37e-12 (column) |
| 13 bodies about each of the three vessels, at 1e-9, door on against door off | the 39 outcomes are identical |
| the same, door off, fix in against fix undone | identical |
| the same at 1.37e-12, door on against door off | identical |

Only read: every consumer named under claim 1; the mint sweep of claim 3
(by a subagent, read-only; I checked its rows 2 and 3 and the plane ×
cylinder precedent myself).

## The claims

1. **No reader takes a ruling's parameter zero or origin for the apex:
   holds (likely, BY-INSPECTION).** Consumers of `ApexLinePair` and of
   what they pass on:
   - `pair_section/plane_cone.rs:236` `apex_node`: the one reader that
     did, now `l.param(apex)`.
   - `plane_cone.rs:241` `cut_line`: clips the line to the region, no
     apex read.
   - `topo/src/boolean/join.rs:2412` `on_one_line`: distance from the
     line.
   - `boolean/fan.rs:450` and `chord_join.rs:2925`: directions only,
     put on the nappe by the cone's own apex.
   - `chord_join.rs:2027` → `splitting/join.rs:393` `ruling_pairs`:
     distance and direction.
   - `offset_axial.rs:2793`: distance to pick the line, direction for
     its sense, and the stored origin carried into the new edge as it
     is.
   - `offset_derive.rs:989`: lists the carriers.
   - `replace_face.rs:5646` `pair_over_its_span`: reads the variant
     only.
   - `boolean/join.rs:2702`, `vtxfac.rs:4367`: match the variant.

   A grep for prose that puts the apex at a parameter or an origin finds
   none left in production code. Pcurves, properties and STEP's writer
   take a line by origin and direction with no kind-specific reading; I
   did not read each line by line.
2. **`l.param(apex)` is good enough where it is read: holds (likely,
   BY-INSPECTION).** `apex_node` runs only where the region holds the
   apex (`held(apex)`, `plane_cone.rs:208, 236`), so the apex is in the
   box and its parameter is at most the box's diagonal: a rounding of
   about `u·D`, inside the floor. A far apex takes the `cut_line` arm and
   its parameter is never read.
3. **No other mint stores a derived far point: holds for apexes; four
   conditional sites, none reached by a natural body (likely).** List
   below.
4. **The new rows go red with the fix undone: holds (sure,
   DEMONSTRATED).** Four at 1e-9, two at the least ε; see M1 for the
   four that pass in silence there.

## Mints, for claim 3

Where the stored point can stand from the piece; `r` the piece's radius,
`α` a cone's half-angle. "Fine" is a point of the piece or one radius
from it.

| mint | carrier | stored point | standing |
|---|---|---|---|
| plane × cone, apex pair and tangent line (`intersect.rs:2942`) | line | the reach's foot on the ruling | fine (the fix) |
| plane × cylinder rulings (`intersect.rs:1385`) | line | the reach's pivot on the axis, ± across | fine; the precedent the fix follows |
| plane × cylinder tilted ellipse (`intersect.rs:1220`) | ellipse, anchored | chosen from the reach | fine |
| plane × cone tilted ellipse (`intersect.rs:3057`) | ellipse, anchored | the vertex nearer the apex's foot, not chosen from the reach | up to twice the major axis; past 731 km only for a cut within about 1e-6 rad of a generator |
| plane × cone open conic | NURBS | not asked | fine |
| plane × cone, cone × sphere, cone × torus circles | circle | centre on the axis | fine |
| cone × cylinder coaxial circles (`intersect.rs:4287`) | circle | the mirror nappe's circle stands `2R·cot α` off | dropped before it is listed (`pair_section/cones.rs:931`); see N2 |
| cylinder × cylinder, equal radii crossing (`pair_section/cylinders.rs:714`) | ellipse, centre-held | the axes' meeting point, semi-axis `r / sin(φ/2)` | past 731 km only where two equal pipes cross within about 3e-6 rad |
| cylinder × cylinder parallel rulings | line | the reach's pivot | fine |
| cone × cone through one apex | directions only | none stored | fine |
| plane × plane (`intersect.rs:1627`) | line | the foot of the region's centre | fine |
| revolve: line, plane, cylinder, sphere, torus | profile points and their feet on the axis | fine; a cone's seam line stores a profile point, not the apex |
| extrude, swept, blend arms | profile points, contact feet, the arc's own centre | fine, or inherent to the arc |
| blend end ellipse (`blend/battery.rs:3026`) | ellipse, centre-held | spine × end face, semi-axis `radius / cos(tilt)` | its own corner decision refuses first |
| STEP records (`step-import/src/entities.rs`) | all kinds | the file's placement | wherever the file puts it; edges are re-held, surfaces are not |
| STEP plane × plane seed (`build.rs:641`) | line | the world origin's foot | within the piece's own distance from the origin |
| `geom::pole_form::cone_generator` (`pole_form.rs:55`) | line | the apex | one caller, from a face's own singular point |

Not read line by line by the sweep: `topo/src/injective.rs`, `census*`,
`clearance*`, `props*`, `pcurve_cache.rs` and parts of sweep's blend
beyond the grep hits.

## MINOR

**M1. Four of the six new rows pass without running at the least ε, and
say nothing.** sure, DEMONSTRATED (0.012 s each).
`a_tank_…` and `a_tube_…` are wrapped in `if reads_the_far_apexes()`
with no `else`. The other rows of this lane that stand down print through
`test_utils::vacuity::stood_down`; these should too, with the reason the
module doc already gives (their walls, whole, are past the box there).

**M2. The two column rows cannot fail at 1e-9.** sure, DEMONSTRATED:
they pass with the fix undone, since a 1,250 m apex is inside that ε's
bound. Their *Breaks if* says "at the least ε", which is true, but the
row's name and body do not, so at the other ε rows they read as cover
they do not give. A word in the doc ("holds nothing at the other ε") is
enough.

## NOTE

**N1. Nothing in the probes separates the door, or the fix, from
without.** sure, DEMONSTRATED. On the tank (10 m, taper 0.1 mm), the tube
and the column: a stacked neck of the top radius, a coaxial sleeve, a
cut parallel to the axis, a cut turned 0.3 rad, a quarter, cuts turned
1e-2, 1e-4 and 1e-6 rad about the base, both halves, the halves
rejoined, a half turned and moved, the quarter cut again. 15 build and
24 are refused, each of the 39 the same with the door off and with the
fix undone. The refusals are the Boolean's own (a hyperbola it cannot
cross, an edge on a curved face, an undecided section). I did not run
them on main.

**N2. `pair_section/cones.rs:456–462` says the coaxial circles are
"listed, whole and uncut"; the code at `:931` drops one whose ball is
outside the region.** likely, BY-INSPECTION. The code is what keeps the
mirror nappe's circle, twice the apex's distance off, from becoming an
edge. The doc should say so, since that drop now carries the rule.

**N3. Two asks of one section over two reaches return lines with
different origins.** likely, BY-INSPECTION. Before, both returned the
apex. `pair_over_its_span` asks again over the new edge's span and reads
the variant only, keeping the carrier it had, so nothing compares
parameters across the two. A future reader that does would be wrong; the
enum's doc says where the origin is, which is the right place for it.

**N4. The stored origin is the apex plus a long step.** likely,
BY-INSPECTION. `reach.foot_on(ruling)` computes `apex + dir·t` with `t`
about the apex's distance, so the origin stands off the true ruling by
about `u·|apex|`: 1e-10 m at 1,000 km. That is the rounding the old line
had at every evaluation, now taken once; it is under ε at every apex the
band's own reach decision admits.

**N5. The tilted ellipse's anchor is the one section carrier still
placed by the surface and not by the reach.** unsure, BY-INSPECTION
(mint table, row 4). It breaks the stated rule in form. No natural body
reaches it, so it is a row for the tracker, not a fix here.

## Style

Questions exercised: Q3 (can the test fail), Q4 (premises invalidated),
Q5 (promises not kept).

- **S1 (Q3).** M1 and M2 above.
- **S2 (Q4).** `intersect_table.rs:553`: "Through the apex, where this
  reach is asked from" holds because that row's reach is at the apex; a
  reader could take it for the general contract. The tolerance `1e-15`
  beside it is a bare literal.
- **S3 (Q5).** `geom::pole_form::cone_generator` still returns a line
  held at the apex with no word that it must not become an edge off the
  apex; a sentence there keeps the rule from being broken by its next
  caller.
