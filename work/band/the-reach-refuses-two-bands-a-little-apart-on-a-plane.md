---
id: the-reach-refuses-two-bands-a-little-apart-on-a-plane
kind: issue
title: Whether two bands a little apart on a plane build turns on the reach's cell budget, and on one call or two
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by the annulus-beside-mixed lane (2026-12-24), and its zone measured
by that PR's review.

Predicate 2's reach (`crates/sweep/src/blend/reach.rs`) meters each band
against the other chain's band and faces by halving cells. Where two
bands on one plane face come close, it can run out of its `CELL_BUDGET`
(4096) and refuse `FaceClearance { bounded: true }`, though the bands are
apart and the exact meter on the shared face
(`surgery::support_boundary_clearance`) has read them so. It refuses
soundly, and says that it is a bound.

**So whether a near miss builds turns on the budget, and on how the
request is split.** At `f64`, ε = 1e-9, the gap being the least distance
between the two bands on the face, as a share of the blend's size:

| | One call | Two calls |
|---|---|---|
| fillet | builds at every gap where it disagreed with two | refuses, in the second call, up to a gap of 0.21 |
| chamfer | refuses up to a gap of 0.0033 | builds where one call refused |

The review ran 116 trials on eccentric rims. One call and two disagreed
in 56: all 46 fillets where one call builds and two refuse, and all 10
chamfers where one refuses and two build.

**Coaxial bands refuse too, on a plane.** A boss of radius 0.9 on a
plate, a coaxial boss of radius 0.7 − g on it, size 0.1, the outer top
rim and the inner foot: at g = 1e-6 and 1e-4 the chamfer refuses in one
call and builds in two, and the fillet refuses both ways. Both build at
g = 5e-4. Two bands on a cylinder's wall (a boss's top and base) build
down to g = 1e-6.

**The refusal does not say that two calls may build it.** A near-miss
chamfer refuses as `FaceClearance`, whose recourse names no split.
`FaceClearanceUncertified`, the screen's, does, and tries the split
before it offers it.

**P2.** Nothing wrong is built and the refusal is typed, but a fillet asked
for in two calls refuses up to a fifth of the radius from contact, which a
person can meet with an ordinary ledge, and the answer changes with how
the request is split.

Wanted: a bound between two bands that uses their trims' exact reading on
the face that they share, or a tighter cell bound for two bands of
revolution about parallel axes. Until then, the split tried and offered at
this refusal as at the screen's.

`band_rims_sharing_a_face::two_bands_that_meet_on_their_shared_face_refuse_at_a_meter`
keeps its disc's building gap at a tenth of the size for this.

**A round hole beside a foot has it too, in place** (the review of PR 12249,
scene 100095 of its `strip-ends` draws, branch
`borders/lost-regions-by-extent-review`; run again 2026-12-29). A boss's whole
foot chamfered at 0.5572, not turned, with one round hole 3.1e-5 clear of the
blend: the 4096 cells run out with the reading unfinished. The fillet of the
same size builds. The ring's own reading holds the hole clear, exactly. It is
this budget, and not the box round a turned face
(`a-turned-features-box-holds-the-reach-off-a-curved-patch`).
