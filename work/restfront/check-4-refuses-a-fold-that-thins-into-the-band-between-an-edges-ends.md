---
id: check-4-refuses-a-fold-that-thins-into-the-band-between-an-edges-ends
kind: issue
title: Check 4 refuses an edge whose folded faces come short of the band between its ends, without reading the thickness between them
status: closed
opened: 2026-12-25
priority: P1
cost: M
refs: [a-joint-a-hair-off-tangent-refuses-the-body, a-margin-that-dips-into-the-band-between-an-edges-ends-is-refused-though-it-is-a-crease]
closed: 2026-12-28
branch: restfront/shorter-run
---

**The rule.** An edge's crease class says to which side its faces part, and
not that they part everywhere (`crates/geom-brep/README.md`, C7). Where the
outward normals oppose, one face stands over the other, and whether a blade
or a slit is there at all is a question of its thickness
(`crates/topo/README.md`, "How the wedge at an edge is read"): the greatest
of `sin θ·s + ½κ·s²` over the run, past the band.

**What check 4 does.** It reads no thickness. So where folded faces come
short of the band it has only the crease's sign, which would pass two faces
that touch, or pass through each other, at a point with no vertex to read
it. It therefore admits such a stretch only where it runs from an end and
the faces are decided to open steadily from it (a lens's tip, whose vertex
is the tied vertex's to read), and refuses one between the ends. That
refuses a body whose blade is thick there because the faces bend apart.

**The fix.** Ask the thickness wherever the normals are not decided to agree
and the crease is not past the band, away from a vertex that is read as
tied. The interim condition then goes. It is the second half of step 5 of
`a-joint-a-hair-off-tangent-refuses-the-body` (PR 10099's run and bend, with
the bend signed).

**Not known**: whether a valid body with such a fold exists among the
kernel's own constructions. P1 by the default for a gap that a design page
discloses. (EMBEDSMOOTH orchestrator)
