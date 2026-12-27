---
id: a-split-reads-one-walls-section-once-for-each-face-of-the-wall
kind: issue
title: A plane split reads one wall's section once for each face of the wall, so two arcs that meet on a seam are two curves
status: closed
opened: 2026-12-25
priority: P1
branch: boxfinish/a-foots-reading-is-recorded-once
closed: 2026-12-26
pr: 11757
---


Found measuring
`an-edge-join-over-a-box-walks-where-its-witness-carries-so-a-cut-that-touches-a-rim-is-left-open`,
at eps 1e-9.

**What is wrong.** The split reads a curved face's section inside the loop over
faces (`splitting::join`'s `pairs_along_section`, through
`chord_join::wall_section`) and hands it to that face's pairs alone
(`Pair::section`, one `Rc` for each face). A face crossed once hands none, and
its chord reads the section again (`chord_join::chord_spec`). But a cylinder's
wall is often two faces on one surface, met along a seam. The plane cuts one
ellipse in them, and the split states it once for each face.

An edge knows that it is a piece of another's curve by holding the same
statement (`geom_brep::StatedCurve`). Two arcs of one ellipse that meet at a
seam hold two. So where a finish comes to join them, it walks one onto the
other and reads their stations, at `f64` as well as over a box.

**Pose.** The unit cylinder, height 1, cut by a plane that touches its bottom
rim at azimuth phi and leans psi off the wall's tangent plane there. At
(psi, phi) = (0.1, 0.4) and (0.7, 0.4) the section crosses the wall's seam. Both
scalars walk the join there. With the height over +-1e-6 or less, (0.7, 0.4)
leaves the join undecided; at +-1e-5 it stops earlier, at the chord's end
(1.1e-9 off, `EndpointEnd`). (0.1, 0.4) stops earlier at every width from 1e-7
up, on its section's limb
(`a-chord-minted-over-a-box-stalls-on-its-ellipses-limb-at-any-useful-width`).

**How often.** The review of PR 11065 cut and combined random bodies: 1,280 joins
at `f64`. In 898 of them the two edges held two statements with unequal numbers,
which no comparison finds and every scalar walks. Beside those, the 17 ellipses
of sweep's fast suite that equal numbers still carry are all this split's, each
from a face crossed twice.

**What to build.** One section for one wall and one plane: a table for the split
keyed by the wall's surface key, as the Boolean's is keyed by the pair of
surfaces (`boolean::section_table`'s `SectionTable`), which every face on that
surface reads, a face crossed once among them. What stands in the way: the
section is read at the face's own reach
(`chord_join::section_reach`), which levers the table's verdicts and says where
an ellipse is anchored. So the one reading needs a reach that serves every face
that the plane cuts on that surface.

**Done** when the split of (0.7, 0.4) joins its two arcs by their statement at
`f64` and with the height over +-1e-6, and leaves equal records at the two.

It also clears the way to delete the join by equal numbers
(`a-door-that-states-one-curve-twice-leaves-a-box-walking-a-join-its-witness-carries`).

## Read 2026-12-26 (nothing run)

**What the reach takes from the face, by kind** (`chord_join::section_reach`): on a cylinder, the base vertex's point,
the face's axial range below and above it (`cover::face_axial_range`) and its reach across
(`cover::face_reach_from`); on a cone, `cover::cone_face_reach` from the same point; on every other wall,
`Unmeasured`. So for a sphere this function puts nothing of the face into the section, and a shared reading there needs no
common reach. The obstacle that the row names is the cylinder's and the cone's.

**The base vertex differs too, and not only by face.** `pairs_along_section` passes the start of the face's first
crossing half (`halves[0]`), and `chord_spec`, where it is handed no reading, passes the chord's own `u1`. A table for
the split has to fix one base point for the surface as well as one reach.

**Next step:** likely the hull of the faces' axial ranges from one shared base. The comment in `section_reach` says
that the reach is read on either sign: a longer arm leaves `Zero` sooner, so a wider reach can turn a verdict that is
in band today.

## Closed (2026-12-26)

A split chooses what a plane cuts a wall in once, over every face on the wall
that the plane crosses, and holds it (`chord_join::CutWall`,
`[one-way.region]`). At (0.7, 0.4) and (0.1, 0.4) the arcs join by their
statement at `f64`, and (0.7, 0.4) leaves equal records with the height over
+-1e-6.

The base point is the crossing vertex of least key, and the reach is the hull of
the faces' covers from there. The wider reach does turn verdicts: a plane that
leans off two short stretches of a long wall by about the band was cut along the
rulings of each, two different curves for one wall, and is refused now
(`a-plane-that-leans-a-few-bands-off-a-long-walls-rulings-is-refused`).
