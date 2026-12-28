---
id: a-closed-charts-seam-continuity-has-no-home
kind: issue
title: No statement of a closed chart's seam continuity exists beside crease_runs, so a tangent-continuous seam reads as a crease
status: closed
opened: 2026-10-26
priority: P1
cost: E
branch: splice/closed-seam-continuity
closed: 2026-12-25
refs: [the-side-of-a-spline-face-is-read-by-no-dihedral]
---



Filed by the SPLICE lane that built `geom_brep::dihedral_side` (PR
5764), on its re-review.

`KnotStructure::crease_runs` (`crates/geom-core/src/spline/knots.rs`,
~575) is the one statement of where a spline has no derivative inside
its domain. Nothing states whether a CLOSED chart (its two domain ends
meeting) is tangent continuous across the seam. So `dihedral_side`'s
`on_a_crease` (`crates/geom-brep/src/dihedral_side.rs`) escalates a foot
on any closed seam as `SideEscalation::Crease`, C¹ or not. That is
fail-safe, but it is an over-escalation, pinned as such by
`a_c1_seam_escalates_for_want_of_a_seam_continuity_reading`. The fixture
is a degree-2 chart closed in `v` whose end tangent runs along its start
tangent.

A revolved NURBS's seam edge is the realistic case: every point of a
rim on it would escalate. The fix is a seam-continuity reading beside
`crease_runs` (the end tangents' alignment, decided, per direction). The
door then reads a C¹ seam's one normal, and that row's assertion turns
into a side.

## The seam reading inherits it (SPLICE, 2026-10-27)

`geom_brep::classify_seam` reads a spline face's normal through the same
`chart_normal_at`, so a seam read on a closed chart's closure line (a wrap
edge's own reading, where both domain ends meet) escalates
`SeamEscalation::Crease`, which `topo`'s describer words as
`EdgeUndescribed { failure: Crease }`, C¹ closure or not. A rim arc's own
witness does not land there: its image (`Pcurve::IsoArc`) lies within one
period of the chart, so the middle of its interval is on the closure line
only where the edge is the closure row itself.

Moved from SPLICE to SPLICESEAM on 2026-10-28, by `git mv` in SPLICE's split along its seams (Track size; Ev, in chat, 2026-10-28).

Moved from SPLICESEAM to SPLICE on 2026-11-02, by `git mv`, when SPLICESEAM merged back into SPLICE: the track budget now counts only the P0, P1 and unbanded rows a sitting dispatches (Ev, in chat, 2026-11-02), so the four tracks of SPLICE's 2026-10-28 split came in under one budget.

## A rim arc's witness does land there (SECTARMS, 2026-12-24)

Found by the reviewer of PR 10397, and driven again on its head at ε 1e-9.
A straight spline wall closed in `u`, radius 1, cut into two faces by
generators at `u` = 0.05 and 0.95, less the half space above `y = 0.59`,
refuses `EdgeUndescribed { failure: Crease }`; the half space above
`y = -0.59` builds. The rim arc of the face that lies across the seam is
kept whole by the first cut and runs from 0.95 to 1.05, so its middle is on
the seam to the last bit, and that is where its witness reads the normal.
Generators at 0.05 and 0.93, or at 0.06 and 0.95, build at `y = 0.59` with
the volume in its bracket, and so does a cut at `y = 0.2`, which shortens the arc.

So the end of the section above holds for an image inside one period and not
for one carried past a seam. Raised from P3: any face split evenly about its
wall's seam meets it, and the seam is tangent continuous.
No verb makes a wall that closes on itself today (a loft writes four quarter
walls; what is left is `FaceSurface::New` and a STEP file), so this is P1
and not P0.

## Closed (SPLICE, 2026-12-25)

`geom_brep::chart_normal_at` decides a closed chart's seam at the point it
reads, by the chart's two oriented normals there (`dihedral_side`'s
`one_normal`, `SideRead::CreaseFold`, over the reach), and not beside
`crease_runs`: no knot says how two ends meet. A smooth seam reads its one
normal and the shorter of the two sides' arms. A corner, a fold back and a
pole refuse as before, and a turn in the band refuses with its own margin.
The reproduction above builds with its closed-form volume
(`a_narrow_face_about_the_seam_is_cut_clear_of_it`) at ε 1e-6 and 1e-9. At
1.37e-12 its wall is not built, before any cut: a rim nine tenths of a turn
long does not certify
(`work/pcert/a-correct-stated-image-far-from-the-origin-reads-in-band-at-a-fine-band.md`).
The same wall split at 0.15 and 0.85, cut at `y = 0.85`, builds at all three
(`a_wall_split_evenly_about_its_seam_is_cut_clear_of_it`), and
`a_c1_seam_escalates_for_want_of_a_seam_continuity_reading` is
`a_smooth_seam_reads_its_one_side`.

`classify_seam` and `interior_crease_at` also read a point past the seam a
period back. They read the last span's extension there, which gave a
definite wrong class on a curved wall.

The review of PR 11012 found no creased, folded or cusped seam read as
smooth. Its fixes, the same day: `classify_seam` levers the turn at the
longer of the chart's reach and the farther face's, so a seam answers alike
from the chart's two ends; every two of a corner's four sides are compared,
and not each with the first; a corner near the seam in space alone, on
another sheet of the chart, reads its own normal (`chart_normal_beside` read
the seam's, which main did too); and `row_transversality` reads a wall past
its seam a period back. A reader of one chart point does not know the other
face's reach, and levers the turn at the chart's own (`dihedral_side`'s
module docs). The describer still drops the margin of a turn in the band:
`the-describer-drops-a-crease-readings-margin`.

Hosted CI then found a vertex on a wall pinched to a point answered a normal
at ε 1e-6. A chart's two ends also meet where the whole line between them has
shrunk to a point, closed chart or not, and the regularity reach there can be
rounding over rounding. Main refused it as any seam; read by its two jets it
agreed on what rounding left. `dihedral_side`'s `pinched` tells the two apart
by a point of the line decided off the foot, and refuses the pinch, for a
corner of the sector walk too, which main answered.
