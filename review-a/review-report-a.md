# Review of unit (a), a general curve on an elliptic cylinder, at a9e6176466

Verdict: APPROVE WITH FIXES. No wrong answer passed in anything run. Paths are relative to the repository root.

## MAJOR
None.

## MINOR
M1. **A Boolean that cuts a spline seam past its chart window refuses, and says something false.** Seen.
`crates/geom-brep/src/certify.rs:4983-4986` hands the child edge its parent's image unchanged; `placement_terms`
(`crates/geom-brep/src/pcurve_cache.rs:9644`) compares it with the image placed for the child's own span, which can be a
whole turn away; `certify.rs:6449` words that as `StatedImageMissed`: "the stated chart image's miss from its carrier ...
definitely exceeds the tolerance band". The image does not miss: it is one turn off. Case: `cuts` in
`crates/sweep/tests/review_a_bodies.rs`, seed 1, case 0 (seam turning once round, ratio 2, plate at 0.683 of the height).
Of 300 cuts at 1e-9, 159 refused; for 149 of them the offset printed was exactly one turn, and the other 10 were
`SeamUnspanned` (the same two poses at all five ratios). The round twin refuses as often (31 of 60, against 32 of 60 at
each elliptic ratio), but not on the same poses: turns -1 cut 7 of 10 round and 3 of 10 elliptic; wobble 1.4 rad 0 and 8.
The split's code is the same text in 99bc8e33d, so this unit does not introduce it; it brings elliptic walls to it. I
found no tracker row by searching for the names involved (not every row read).

M2. **A row of this unit is red by chance.** Seen. `crates/geom-brep/src/pcurve_cache/stretched_net_rows.rs:152`,
`read <= 1.25 * far`: 3 of 601 seeds red at the default tolerance (378, 545, 677; `CAD_FUZZ_SEED=378` gives 7.96e-3 for
5.51e-3 at 40 to 1, a factor 1.45). The bound stays sound; the tightness claim is what fails. The seed is random unless pinned.
(120 further runs of the whole module, seeds 1-40 at each of three tolerances, were green.)

M3. **Eight planted faults leave every row I ran green.** Seen, with the limit that I did not run the whole suites, nor prove
that each fault changes an answer. Table below. The one that matters most is `pcurve_cache/projected.rs:5197`: the fidelity
bound's floor without the stretch is a soundness condition with no row.

## NOTE
N1. The conic and line lane keeps the round image's metres: no `own_share` is taken there (read). Sound, up to a/b loose on
the flat side. `crates/geom-brep/README.md` ("a miss comes back to the wall part by part") states no exception.
N2. At ratio 20, 6 measures of Boolean results at 1.37e-12 and 2 at 1e-9 (seed 5, case 22) answered that their resolution was not met (stopped at `floor`), in words.
None in the run at 1e-6, and none at a lower ratio, the round twin's included.
N3. `FoldedTriangle` at coarse targets is `work/tesslane/a-thin-elliptic-wall-refuses-to-mesh-with-a-folded-triangle`: the
plain pin with no spline folds too. A turning seam is a little worse (ratio 20, target 5e-3: 0 of 8 mesh against 3 of 8).
All mesh at 1e-3. That row does not mention seams.
N4. Three `torus_ring_rows` in topo are red at this sha on a pinned count; tracked as open in `work/green`. `a_part_of_a_turn_is_parted_as_it_stands`
(topo census, already in 99bc8e33d, so out of scope) was red for 7 of 120 seeds (67, 78 among them).
N5. A thin hole (half-width 0.02 rad) sometimes refuses because the spline carrier's length bound is below zero: 5 of 380, in words.

## Planted faults (20 in all, one at a time by an environment switch, all reverted)
Rows run for each: geom-brep lib rows for the wall (37), this unit's sweep rows (14). Survivors also met the rows named.

Killed (12): share always 1; share's far distance shrunk; section pad not multiplied; section in one piece;
wall area pad shrunk; area's axes swapped; implicit reach by the lesser axis; distance floor without the stretch;
quadrature pieces not limited; flux reach dropped; net's round image dropped; share's axes swapped.

Survived (8):
| fault | place | also green |
|---|---|---|
| floor of the Lipschitz bound without the stretch | geom-brep pcurve_cache/projected.rs:5197 | 34 geom-brep elliptic tests, 49 sweep rows with the box and leaned-wall twins |
| walk's rate without the stretch | geom-brep curve_face/composite/walk.rs:954 | same |
| elliptic arm dropped at an end root | geom-brep curve_face/end_root.rs:326 | same |
| turn of a projected edge ignores its sense | geom-brep props/elliptic.rs:190 | 49 sweep rows, my seams |
| line on the lesser radius | geom-brep pcurve_cache/projected.rs:2577 | as the first |
| memo key without the second semi-axis | geom-brep pcurve_cache.rs:4916 | as the first |
| placed points not taken to the round image | topo ruled_region.rs:667 | 49 sweep rows, my seams, and topo rows picked by name, where only N4's two went red: the torus count, red without the fault, and once the census row, which I take for its chance failure and did not rerun |
| elliptic ring read as the unrolled wall's | topo boolean/join.rs:4369 | same |

## Style (Q1, Q2, Q3, Q4, Q5, Q6 looked at; Q7, Q8 only in passing)
S1 (matters most, sure). Q3. `stretched_net_rows.rs:152` can fail by the draw; see M2. The class is a tightness ratio asserted over random
splines; the topo census row in N4 is another. I would look at every `loose:` assertion.
S2 (sure). Q4/Q5. `crates/geom-brep/README.md`, elliptic images: "part by part" is stated of every image; the closed-form lanes do not do it (N1).
S3 (likely). Q5. `crates/geom-brep/src/props/quad/projected_edge.rs:168` gives the ray foot's excess as "the greater semi-axis over the
lesser at most", while the tracker row gives (a/b + b/a)/2. Both are bounds; a reader meets two numbers for one quantity.
S4 (likely). Q6. The tracker row's march measurements (852 carriers, "probes, not committed") rest on nothing that can go red.
S5 (unsure). Q3. The body rows' volume checks cross the seam both ways, so its flux cancels; only areas per face constrain it. My `holes` checked flux per face and it was right.

## What ran
- Image against a dense oracle of my own, ratios 1, 2, 5, 20; winding, nearly closing, flat side, sharp end, doubling back: 1200 cases
  and then 2000 at each of 1e-9, 1e-6, 1.37e-12. No envelope under the true miss, no wrong turning.
- `holes` (area, flux, volume, validation, sides; half of them moved): 200 at 1e-9 (two runs), 120 at 1e-6, 60 at 1.37e-12: 375 right, 5 refused (N5).
- `seams` (the same, and mesh; union, meet, cut and reverse cut with one plate): 72 at 1e-6, 48 at 1.37e-12, 24 at 1e-9 twice; 96 more at 1e-9 without the plate.
  No wrong measure, side or validation; everything not ok was M1, N2 or N3.
- `cuts` 300 (volume of the slab against its closed form); `folds` 960 meshes.
- The branch's sweep rows (49) and geom-brep rows (37 + 34) clean; `work.py lint` clean.

## Not checked
Whole suites; editor-core; STEP; the same cuts on 99bc8e33d; tori, balls or second walls against such a face; whether the eight survivors
die in rows I did not run; the tail of the merge's hand-resolved parts was read quickly.

## Left in the worktree
`~/.local/share/cad-work/review-a`: `crates/geom-brep/tests/review_a_{common,image}.rs`, `crates/sweep/tests/review_a_{common,bodies,rows}.rs`, and
`[[test]]` entries for them in the two `Cargo.toml`. Source faults and debug prints are reverted. The binaries in `review-a-target` still hold the faults.
