# PR 11968, the mend: `7414baf583` to `b14859f0bf` (without what the merge brought)

**Verdict: approve with fixes.** The major is mended: all 18 inputs refuse by name
(`NotIsoRectangle`) at the three ε. But the volume hunk now refuses a real body that main builds
(finding 1), which is what claim 3 asked for. "Main" below is the merge base `e132bbbd01`'s sources
of the three changed files.

## Findings

**1. MAJOR (sure): a real split that main builds is refused.** At `Interval`, ε 1.37e-12: the obround of
`an_arc_extrudes_along_any_lean.rs` extruded along `(3 cos 2.7, 3 sin 2.7, 1)` and split through its
middle by the plane whose normal is `axis + 0.7·(−sin 2.7, cos 2.7, 0)`, `axis` the unit extrusion direction. Main gives two
halves of 1.3926991. The head refuses: `FaceRegionUnbuilt`, "which side of its boundary a elliptic
cylinder face lies on is not read yet".

- With `props/elliptic.rs` alone put back to main's, it builds. With main's first axis, it still refuses.
- Traced: `props::elliptic::material_sign` ends `Escalated` on `ChartIncidence::EllipticCylinder`,
  0 to 1.58e-12. This is not the new bound, which passes on the edges I saw. It is the first line of `section_arc`
  (`pcurve_cache.rs`), `read_edge_incidence` over the edge alone. The edge's ends are
  enclosures, so the sampled parameters are wide, while main samples the exact `[0, τ]`.
- So the bound takes the lesser of the edge and the whole conic, and the incidence read
  before it does not. `section_arc`'s doc ("so an edge that a body holds is read here too") and
  the PR body's "I found no body that this refuses" are both wrong by this pose.
- Rate: 1 pose of 2,405 compared at 1.37e-12, and none of 536 at 1e-9 or 213 at 1e-6. The head also builds 15 and 9 that main
  refuses, at 1.37e-12 and 1e-9. No volume differs. To repeat:
  `ONLY="obround 1:3 az 2.70" CAD_TOLERANCE_EPS=1.37e-12 review_11968_flat 0 1`.
- The name hides the cause: `validate.rs` drops the escalation (`Err(_) => None`), so the user is told
  that the kind is not read. That is older than this PR.

**2. MINOR (sure; no worse than main): what is measured is not always what was shown.** Where the bound over the
whole conic answers, it is a bound about the image's own phase, while the measured form starts at the
edge's start. On a flat section the two differ along the wall. Worst seen: 26 ε between the edge and
the measured section (semi-axes 2 and 0.056, a level step off, a whole turn), with the edge itself within 1 ε of the wall.
On the same draws main is as far off, and its areas miss by as much (197 ε at worst against 147 ε; on steep sections 5,650 ε against 2,130 ε).
So it is no regression, but the docs of `section_arc` ("shown to follow the edge") and of the module
("gives the form measured here") claim more than holds.

## The claims

1. **The bound: holds.** With the bound from the start alone, 9,000 drawn conics at three ε, ratios to 40,
   both senses, spans from 1e-4 to a whole turn, leaving early, late, by a step or only in the middle:
   no edge that measured stood more than 0.9996 ε from the section measured. So it is a bound, and a tight one.
   I also derived it by hand. `Dual` answered as `f64` did in every draw, and no `Interval` missed `f64`'s area or flux.
2. **What is measured is what was shown: holds for the bound from the start, not for the whole conic's**
   (finding 2). The 18 inputs refuse.
3. **No body newly refused: fails** (finding 1). Bodies tried at `Interval`: discs, an obround and a lens leaned
   to flatness 1:3 to 1:40, each whole, cut by seven planes, and in three operations with a box.
4. **The four poses: hold**, at 1.37e-12 in all three operations and both spellings, and the fifth
   refuses as before. 240 more cuts of leaned discs: no wrong volume (worst 9.9e-14). The sweep row
   and `a_leaned_post_is_cut_at_the_enclosure_scalar` pass at the three ε.

## Style

The earlier items are answered: `Vec3::select`, the comment on where the choice turns over, the fourth door
(gone), and the row's bound (6e-15 against mutants that the PR gives as 4e-13 and 1.1e-12).
New: Q5, sure: the two docs of finding 2, and the sentence of `section_arc` that finding 1 breaks.

## Not checked

The runs at 1e-9, at 1e-6 and of the 24 azimuths were cut off by time, so flat lenses and wide discs are thin there. The lane's own
mutants; `Interval` Booleans on turned bodies; the whole suite; the CI state of this head.
