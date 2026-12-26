# Review of PR 11524, the spheroid's mesh (head `6b663ccc29`)

**Verdict: APPROVE-WITH-FIXES.** 0 MAJOR, 3 MINOR, 6 NOTE.

The proof is right, and the code computes what it proves. I found no triangle past δ, no crack, and no certificate under the true distance. What needs fixing is two statements that are not true as written, and a hole in the tests.

## MINOR

### M1. The lane is up to 3.9 times finer than its own grid needs, and the README does not say so

DEMONSTRATED (script, below). `crates/mesh/README.md:142-149`, `crates/mesh/src/sizing.rs:621`.

The steps hold the bound (✦) for a cell *centred* on each end of the window. No cell of the lattice is: the outermost one is centred `h_v/2` inside. At a prolate pole `s(v)` falls fast away from the end, so the lane pays for a cell that it never lays. The same uniform grid, with other steps, has fewer triangles and stays within δ by the true distance to the surface:

| Radii a, c | Face | δ | Lane, columns × rows | Triangles | Worst/δ | Other grid | Triangles | Worst/δ | Ratio |
|---|---|---|---|---|---|---|---|---|---|
| 1, 100 | ball | 0.1 | 8 × 36 | 560 | 0.77 | 9 × 9 | 144 | 0.93 | 3.9 |
| 1, 100 | ball | 0.01 | 23 × 112 | 5106 | 0.94 | 23 × 73 | 3312 | 0.99 | 1.5 |
| 10, 1 | ball | 0.1 | 32 × 16 | 960 | 0.68 | 29 × 10 | 522 | 0.97 | 1.8 |
| 10, 1 | ball | 0.03 | 58 × 29 | 3248 | 0.98 | 59 × 24 | 2714 | 0.99 | 1.2 |
| 1, 10 | half ball | 0.1 | 8 × 6 | 88 | 0.83 | 9 × 4 | 63 | 0.94 | 1.4 |

The loss goes to nothing as δ does. It may well fall under "without extra work", so I do not ask for other steps. But:

- The README says "a cell at the end that binds truly stands δ off". No cell of the face does, unless the window runs through the equator and the near end binds. At a pole, the cell that the test measures (`cell(binds)`, `sizing.rs:1621`) runs *past* the pole.
- What uniform rows lose is in the PR body only (1.6 times at 10:1). `[mesh.sizing]` and CLAUDE.md ask for such a gap beside the rule, as *Not yet*, with a row. Neither loss has one.

### M2. `join.rs` says that a spheroid's split folds only where its sphere's does, and that is false

DEMONSTRATED. `crates/mesh/src/join.rs:580-584`: "so what a sphere's split does not fold, this does not".

`validate::folded` reads the angle between the triangle's normal and the surface's. A stretch keeps which side of a plane a point is on, and does not keep that angle.

- Random chart triangles in a box of 0.3 rad that are not folded on the unit sphere, and read folded on its spheroid: 370 of 100 381 at 1:2, 706 of 100 156 at 1:10, 2542 of 99 936 at 10:1. At equal radii, 0 of 99 937.
- On a body, with every inside side split (the join tests' own `FORCED`): the zone from latitude −0.5 to 0.9, turned 2 rad, stretched to 1:10, refuses `FoldedTriangle` at δ 0.3, 0.1 and 0.03 of the lesser radius. The sphere's zone, and ratios 2, 1/2 and 1/10, mesh at every δ.

The result is a typed refusal and never a bad mesh, and no unforced body of mine met it. The sentence is still the argument for the choice of split point, and it does not hold.

### M3. No test meshes a face that stays clear of the equator, so the window's read is hardly pinned

DEMONSTRATED by mutants. `crates/mesh/src/spheroid_rows.rs:16`, `sizing.rs:703`, `sizing.rs:730`.

The ball, both wedges and the zone (−0.6 to 0) all hold the equator, so the near cosine is always 1. `spheroid_face_latitudes` has no row of its own. These mutants pass every spheroid row, and the crate's `memo`, `chart_table`, `sizing`, `validate` and `trimmed` unit tests:

- heights read over the *equatorial* radius. This one matters: a zone from −1.189 to −1.169 at ratio 17.4 then refuses `FoldedTriangle`, and my 115 other meshes take 5 % more triangles;
- the narrowest latitude dropped, so that every face is sized to the pole;
- the CDT run in the sphere's metric and not the lattice's own, which is what the new paragraph at `trimmed_metric` argues for;
- an ellipse's height range read from its ends alone, and a pole said to have no normal. Neither changed a mesh that I could build, so these two may be equivalent on the edges admitted today.

## NOTE

- **N1. What a capped column step frees is not given to the rows.** DEMONSTRATED (script, on the bound). `sizing.rs:621` with `turn_step`. A round cap from latitude 0.9 to the pole at δ = 0.1 of the radius gets 8 × 2, 24 triangles; 8 × 1, 8 triangles, meets (✦) at both ends. Only coarse caps are affected, and the sphere's lane has the same shape.
- **N2. The certificate can pass the greatest distance there is.** DEMONSTRATED. `cert.rs:197`, `cert.rs:224`. Nothing inside a spheroid is further than `min(a, c)` from it, and the certificate read 68.5 times that on a triangle across an oblate body of 90:1. It is safe. It can ask a correction or a refusal where δ is near the body's thickness. The reading at the greater radius, where the nearest point is the centre, has the same slack.
- **N3. `UnsupportedSurface` is dead code kept for an unmerged PR.** BY-INSPECTION. `types.rs:131`. The PR body says PR 10460 raises it. That PR is open and is titled `[ev]`. The message and its test still name a spheroid as having "no mesh yet" (`tests/errors.rs:167`).
- **N4. The branch conflicts with main**, in `work/ovoid/a-spheroid-face-tessellates-within-its-own-sizing-theorem.md` only. DEMONSTRATED (`git merge-tree`). No source file conflicts.
- **N5. Two rows of the theorem's test are stated for cells that no face has** (M1). They pin the bound well. Their prose, "every cell-half … across the window", is right for the list `middles` and wrong for `binds`.
- **N6. `cert_spheroid`'s doc says it is exact at equal radii and "attained as the triangle shrinks" at others.** Both held. It does not say how loose it gets on a large triangle, which N2 measures.

## The claims

1. **The proof: held.** Worked on paper from nothing, then checked by number.
   - *One plane.* `n·(Aw − Ax) = (1 − x·w)/|A⁻¹w|`, and the segment from an inside point to a supporting plane leaves the convex solid first. Right.
   - *Direction.* It bounds mesh to surface only. The README promises only that ("every point of an emitted mesh lies within δ"), so nothing is missing.
   - *The box.* `x·w ≥ cos η·cos ω/N` needs only that the point is in the box, so it holds for either diagonal, a fan, and any trimmed triangle whose box is within one cell. `M ≥ cos η/s(m)` and `N² − cos²η = cos²m·sin²η` both check, and give (✦). A triangle wider than a cell is not covered, and is the certificate's, as the text says.
   - *Two ends.* `1/s²` is linear in cos²v, so `δ/s` is the root of a linear function, concave for either sign of `a − c`.
   - *The largest `P·Q`.* The three branches are the maximum over the lower envelope of two lines. A search over 399 other pairs, on about 7600 draws, never beat it.
   - "Largest product" is not "fewest triangles" (M1, N1).
2. **What is computed is what is proved: held.** 400 000 draws: δ from 1e-9 to 10 of the lesser radius, sizes 1e-3 to 1e3, ratios to 100:1, radii equal to a few ulps, windows a few ulps thick, at a pole and at the equator. No NaN and no zero step. The bound was spent to at most 1 + 1e-12, at 21 latitudes across each window, after the angular cap.
3. **No triangle past δ: held, on the faces that exist.** My own distance (bisection on the foot's equation), at 28 points a triangle. 342 random meshes and 225 of cut balls, lunes and shells, about 755 000 triangles: worst 0.992 δ, no refusal. Ratios to 100:1, tilted, sizes 1e-3 to 1e2, up to 400 from the origin, holes, seam crossings, poles. *Not covered:* bodies of 1e3 (outside the session box), and tilted planes' curves, since a spheroid has no projected chart image yet.
4. **As coarse as can be: broken as stated.** M1, N1.
5. **The certificate never understates: held.** 60 000 triangles: slivers to 1e-6 of their side, caps from 1e-5 to the whole body, ratios to 100:1, up to 1000 sizes from the origin. None under, beyond the corners' own rounding. The rest of the claim is wrong: `check_mesh` is combinatorial, and `check_volume` takes δ and an area from its caller. Neither reads the certificate.
6. **Watertight: held.** `check_mesh` and `check_winding` on every mesh above: planes across and through the axis, a latitude shared by two spheroid faces, two lunes on two meridians, a cavity. The split point is on the surface; that it is the sphere's own chart point is the PR's row, which passes. Its fold argument is false (M2).
7. **The sphere is untouched: held.** 60 bodies, 15 of them cut obliquely, at three δ each, 132 454 triangles: the positions' bits and the indices hash to `68bebb4134eeb93d` at the merge base and at the head. The diff also keeps the arithmetic.
8. **Two radii: held.** By reading, nothing divides by `a − c` or reads its sign. Radii a few ulps apart are in claim 2's draws.
9. **No site missed: held.** I listed each `_ =>`, `matches!` and `let … else` in `mesh/src`, and each use of a sphere's or a torus's kind in the viewer, `editor-core`, `pncad`, `pncad-py`, the demos and the tools. In `mesh`, the arms that a spheroid falls to are right (`tessellate.rs:275`, `lens.rs:298`, `division.rs:474`). The STL writer reads no kind. The memo answered six stretches of one body as a cold mesh does.
10. **The tests can go red: held for the steps, the certificate, the join and the memo's radii; broken for the window.** 16 mutants. Red: near end only, far end only, `tan` made linear, four of the certificate's scale, two of the join, a radius left out of the memo's key (by the memo's own row). Green: the five in M3, and the memo's kind tag, which I take for equivalent, since the key's length differs too.
11. **The test support: held.** `stretched_along` and `restate_on` are behind `test-support`, and `tessellate_impl` is `pub(crate)`. The fixture panics on what it cannot stretch, and did so on two of my bodies. It is narrower than it looks: a meridian whose seam is not at a pole or the equator is refused, so a zone with two free latitudes has to be cut and not revolved.

## Spec deviations

- *Reported:* no body from a public door; rows uniform in latitude; no aspect cap; the ellipse edge's chord, filed.
- *Not reported:* the loss at the ends of the window (M1). The uniform rows' loss is reported in the PR body, with no row and no word in the README.
- The spec asks for a test that breaks if the bound is loosened or tightened. It does.

## Rubric

- **Idiom and structure: 4.** It extends the sphere's lane and shares the sagitta and the heights; `stretched: bool` and a field that one kind reads are the weak spots.
- **Test quality: 4.** The theorem and the certificate are pinned by an independent distance, and both go red; the face's window is not (M3).
- **Honesty of docs and comments: 3.** Clear, and mostly exact; two sentences are false (M1, M2), and a known loss is told only in the PR body.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8. **The two that matter most are S1 and S2.**

- **S1. `narrowest` is a field that one kind reads** (`chart_table.rs:106`, `:342`). `window` already means a different thing for each kind, and this adds a second such number. `AnalyticRow::new` sets it to 0, so a spheroid's row made there is silently sized to the pole. A window by kind would say it in a type. *sure*
- **S2. The latitude read is one function with a mode flag** (`sizing.rs:730`). `stretched` decides only whether an ellipse is refused, and the refusal's text now covers both kinds in one sentence that is hard to read ("none lies on it"). *sure*
- **S3. The ellipse's arm is the circle's arm again** (`sizing.rs`, `latitude_heights`). Both read `c + a·cos t + b·sin t`, one from the stored centre and one from two opposite points. The second form serves both, and would drop the lint's `expect`. *likely*
- **S4. The theorem is told four times**: at the steps, in the README, in the crate's doc and at the certificate, with the PR body a fifth. The copies agree today. The README's is where M1's false sentence is, so they have begun to part. *likely*
- **S5. The step function's comment is about three times its code** (`sizing.rs:557`). It is a proof, so that is fair. The paragraph on the sphere's aspect cap is about another function. *unsure*
- **S6. `sphere_sag` returns a vector "of either sense and any length", zero in one case.** The caller has to know all three. A latitude, or an `Option` of a direction, would not need the sentence. *likely*
- **S7. The test support that is to go has no row that says so.** The PR body says that `stretched_along` and `restate_on` go once the revolve mints spheroids. `work/` does not name either. *likely*
- **S8. `stretched_along` carries none of the markers of its neighbour** `restate_geometry` (`pcurve-posture`, `tier1`), though it too writes stored points, carriers and surfaces and leaves stale images. The gate passes, so it may be the gate that has the gap. *unsure*
- **S9. The PR's distance oracle stays in `cert::tests`**, while `tests/common/mod.rs:290` still answers NaN with "No closed-form distance oracle for a spheroid". When the revolve lands, the integration suites will need it, and a second copy is the easy way. *likely*
- **S10. Rosters of kinds in the unit tests skip the spheroid**: `validate.rs:692`, `chords.rs:1546` (whose fallback panics). I would look at each list that names both a sphere and a torus. *likely*
- **S11. `tessellate_impl` now takes any `&Body`**, so the promise that a mesh is of a finished body rests on its callers inside the crate. *unsure*

## What I executed

- The PR's five spheroid rows, and the `mesh` crate's unit tests at the head: 326 passed, 3 ignored.
- 83 of the 311 integration tests of `mesh`, none failed, the mesh goldens and the digests among them.
- Every script in `scripts/gates`, and `work.py lint`: they pass on the PR. One gate went red on my own probe file.
- My probes, `crates/mesh/src/review_probes.rs` and `review_digest.rs`, and the mutants, switched by the variable `RM`, all on this branch.
- `review/fewest_on_the_grid.py`, which finds M1's other grids, `review/grids.py`, which measures them, and `review/bound_search.py`, for N1.
- `cargo check -p mesh --tests` on the PR merged with today's main, with main's copy of the conflicting row: it passes.

## Not executed

- The rest of `mesh`'s integration tests: I stopped a full debug run, which was slow, and took the ones on spheres, goldens, digests, revolves, errors and routes.
- The mutants that went red on a spheroid row were not run on the other unit tests, and none was run on the integration tests, which hold no spheroid.
- The viewer, STL, Python and demos: read only. No spheroid can reach them yet.
- Clippy, the interval lane, other values of ε, and a release build.
