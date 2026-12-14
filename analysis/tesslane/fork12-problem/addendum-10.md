# Fork 12 — addendum 10: the count, second part (outcomes, rounds, triangles)

The implementer's message of 21:31Z, word for word; the orchestrator has run none of it. Read with addendum 9 and fold into your round 8 answer.

> (lattice-node-out) Fork 12 run, items (2), (3) and (4). Measured: the ci set (`--profile ci -p mesh`, 424 rows) and the pole map, the baseline (removal off, no hack) against the run (removal off, cut + columns). Faces are paired by (test, face key, occurrence).
> 
> READ THE BLIND SPOTS FIRST; they bound every claim below:
> - My probe logs only faces that take the lattice. Walked cylinder and cone faces (the walk) are not logged, so their outcome and triangles are known only through their tests passing. Most of the 79 differing cylinder and 40 differing cone meshings of item (1) are walked.
> - My column guard keeps the original columns on any face whose polygon holds one id at two u (a seam). Of the lattice faces, that guard kept 127 torus, 267 sphere, 12 cylinder and 20 cone face meshings, so most ci torus and sphere faces did NOT get columns from rim points. "No rim" kept the original on 6 sphere, 13 cylinder and 2 cone meshings. Columns were laid from rims on 8 torus, 109 cylinder and 2 cone meshings, and no sphere one.
> - The ci set is not the slow set. Neither the slow set nor `sweep`'s other modules were run.
> 
> (2) Outcomes.
> - ci: no face or body that meshes today refuses or fails under the run. The run is red on exactly the baseline's 2 rows (the δ row needs the removal; the eps inventory trips on my scratch module). Every other row passes, digest, byte and count pins included. That covers check_mesh, the winding and δ checks those rows hold, and their volume rows. No face that refuses today meshes.
> - pole map: 39 mesh + geometry and 9 Folded, the same cells as the baseline. The run changes no map face at all: same triangle counts, and the cut gains nothing (no face with two coaxial rims).
> - controls (re-run with both fixes; unchanged by them), torus less a box:
>   - The row's 10 cells: r 0.1 at c 0.54, 0.55, 0.56, 0.58, 0.8 and 0.85, r 0.05 at 0.58 and 0.85, and r 0.02 at 0.95 mesh at every δ (1e9, 1, 0.3, 0.2, 0.1) with no round. Main refuses δ ≥ 0.3 on all of them, and every δ at r 0.02 c 0.95.
>   - r 0.1 c 0.95 (face 1v7) still refuses at δ ≥ 0.2, as on main, with 18 fold rounds; it meshes at 0.1.
>   - Two-rim body (brick y ∈ (0, 2)): r 0.1 c 0.8, r 0.1 c 0.85 and r 0.05 c 0.85 mesh at every δ. r 0.05 c 0.8 refuses at δ ≥ 0.2: 1v7 takes 20 fold rounds (main refuses there too, with 18). It meshes at 0.1.
>   - This body's inner face has 4 coaxial rims: the top and bottom circles, plus the y = 0 cut. The general cut therefore adds more than M-f′ did: 3v1 8 → 18, 7v5 6 → 14. Under that, r 0.05 c 0.8 is NOT meshed, where M-f′ (two rims only) meshed it.
> 
> (3) Rounds.
> - ci: no face's fold or correction rounds rise.
> - Faces ending within 4 of a budget are the same as the baseline: the 6 forced sphere faces of `trimmed::tests` (corrections 3 to 5 of 6, forced first guesses).
> - pole map: the 9 refusing cells end at 28 to 32 fold rounds (the fold budget is 32), exactly as the baseline.
> 
> (4) Triangles.
> - 81 lattice face meshings in ci change: 62 cylinder, 17 sphere, 2 torus, 0 cone.
> - Totals over the logged lattice faces: torus 81,598 → 81,616; other 163,177 → 166,124 (+1.8%).
> - By test (meshings changed, before → after):
>   - a_wide_tilted_cylinder 3v1: 60, 3,633 → 5,830.
>   - notched pipe 3v1: 1, 240 → 398; its 8v3: 1, 160 → 317.
>   - survives_near_full_wedge_pole_junction_unwrap, sphere 3v1: 10, 980 → 1,056.
>   - r1_probe sphere 3v1: 2, 740 → 874.
>   - r2_bytes torus 3v1: 3, 900 → 1,086.
>   - join every_lane torus 5v1: 2, 94 → 112.
>   - issue896 sphere 3v1: 1, 78 → 112.
>   - megaphone_and_silo sphere 2v1: 1, 105 → 110.
> - The sphere faces change through their rims' chords only: the cut on a neighbouring cylinder or cone rim. Their columns were kept by the guard.
> - Largest single-face ratio: cylinder 2.00 (wide tilted cylinder, 11 → 22); sphere 1.44 (issue896, 78 → 112); torus 1.25 (join, 48 → 60). Cone: none logged; walked faces are not logged.
> - The digest and byte rows (r1_probe_corpus_hashes, r2_byte_stability_report, the mesh10/mesh8 digests) still PASS although these faces' meshes moved. So those rows pin something the change does not touch: they are not whole-mesh byte pins on these bodies, or not on these δ. I did not read why.
> 
> Not done: walked-face triangles, the slow set, sweep beyond the pole map, and the guard's seam faces with rim columns. The guard can be lifted for a second run if the designers want it; most torus and sphere faces sit behind it.

## Added to round 8's questions (the same to both)

6. The blind spots. The probe's seam guard kept the built columns on 127 torus and 267 sphere face meshings and laid rim columns on 8 torus, 109 cylinder, 2 cone and no sphere meshing; walked cylinder and cone faces, where most of the cut's rims are, are not logged; the slow set was not run. What does this run support, by your own round 7 rule: every arm, the torus, or neither yet? Name the further run, if any, without which you would not sign a scope, and say what result of it gives which scope.
7. The control that went the other way. On the two-rim body the inner face has four coaxial rims (the two circles and the cut at y = 0), and the general cut takes its rims from 8 and 6 chords to 18 and 14; under that, tube 0.05 at c 0.8 refuses at δ ≥ 0.2 (20 fold rounds), where the two-rim cut of addendum 7 meshed it with no round. Is that a defect of the probe's reading of "rim", evidence about the rule, or neither? What would tell them apart?
8. The digest and byte rows pass although meshes they cover moved; the implementer did not read why. Does anything you would write rest on those rows having run the changed code?
