---
id: the-reach-refuses-two-bands-a-little-apart-that-are-not-coaxial
kind: issue
title: The reach refuses two bands a little apart on one face where they are not coaxial
status: open
opened: 2026-12-24
---

Found by the annulus-beside-mixed lane (2026-12-24), probing two closed
rims on one face as their bands come together.

Predicate 2's reach (`crates/sweep/src/blend/reach.rs`) meters each band
against the other chain's band and faces by halving cells. Where the two
bands are apart by less than about a tenth of the blend's size and are
not coaxial, it can run out of its `CELL_BUDGET` (4096) and refuse
`FaceClearance { bounded: true }`, though the bands are certainly apart
and the closed-form meter on the shared face
(`surgery::support_boundary_clearance`) has read them clear. It refuses
soundly, and says that it is a bound.

**Measured** (a scratch probe at `f64`, ε = 1e-9, sizes 0.03 to 0.12): a
disc with a hole through it, a rounded rectangle or an off-centre circle,
both rims of both caps blended. "Gap" is the least distance between the
two bands on the cap.

| Gap | One call | Two calls |
|---|---|---|
| 0.03 and more | builds | build |
| 0.001 to 0.01 | builds | about half of them refuse, in the second call |
| 0.0001 and 0.0003 | about half refuse | about half refuse, and not the same half |
| 0.00001 and less | mostly refuses | mostly refuse |

Coaxial bands (a boss's top and base) build down to a gap of 1e-6 in one
call.

So which of one call and two builds a near miss is an accident of the
budget. Wanted: where two bands' trims on a shared support are read apart
in closed form, a bound between the bands that uses it, or a tighter cell
bound for two bands of revolution about parallel axes.

`band_rims_sharing_a_face::two_bands_that_meet_on_their_shared_face_refuse_at_a_meter`
keeps its disc's building gap at 0.01 for this.
