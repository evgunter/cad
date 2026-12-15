# PR 9026 (mesh-cert): fix list 1, from the review

The review (`oneround/review-mesh-cert-c21a45cf` @ b53b283387, `review/PR-9026/report.md`, probes in `probes.rs` beside it) is NOT-MERGEABLE-AS-IS on one cost MAJOR. Soundness holds: no certified triangle past δ, the half-angle form is ≤ 1.05 u where `acos` reached 1.2e11 u, and nothing newly refuses (base refused 84 of the reviewer's rows at ε 1e-12; head meshes them all). Read the report whole, then do the following in ONE push (interim commits to `oneround/mesh-cert-wip`).

1. **MAJOR 1: the re-read raises every tied face in one pass.** `tessellate_impl` raises only the fold's first `CertificateExceeded`, though every face's lane already ran, so k tied faces take k + 1 whole passes. The reviewer measured a grooved shaft with 16 bands at n = 41 going from 20.8 ms to 260 ms, quadratic in k. Collect every face that reads over δ in a pass, raise them all, and read again once. A face that still reads over δ after its raise refuses, as now. State the bound in the body: at most two passes, plus the refusing one. Lift the reviewer's grooved rows as a timing-free row that asserts the pass count (count passes; do not time them).
2. **MINOR 3: a row with more than one tied face.** The reviewer's mutant M2 (raise one face per body) survives all 33 sizing and split rows. Lift its liftable row and check M2 goes red on it.
3. **MINOR 4: pin the sphere's re-posing.** Mutant M1b (`cert_sphere` back to `r − plane`) survives every row. Add a row that goes red under it: a triangle on a sphere far from the origin, where the old form cancels. Check it.
4. **MINOR 2: `[mesh.winding]`** still says "same rule as the certificate's: what f64 cannot stand behind is refused". That rule is retired for the certificate. Re-word the sentence so it says what the winding read does today, without that comparison.
5. **MINOR 5:** delete `dist_point_triangle` and `dist_line_triangle` if nothing but `pub` keeps them alive. If an external caller exists, say who in the body.
6. **MINOR 6:** the body's "What moved" adds the sphere lattice: 528 of 1,380 ball, hemisphere and band rows change count at sphere-grid ties (balls all down, −24,192 triangles), all within δ.
7. **Your question on `[mesh.sizing]`: yes, it is owed.** "A count is the ceiling … with nothing added" is contradicted for a raised face, and the re-read extends "the certificate decides". First check its provenance (`git log --all -S'<a short phrase>' -- crates/mesh/README.md`, then the PR that wrote it). If no `[ev]` PR ratified those words, write the present-tense sentence for the raise here, principle first ("a face the certificate reads over δ is cut again with one chord more on each curved edge, once"), and say in the body what you changed and where you looked. If Ev did ratify them, stop and tell me, quoting the PR.
8. **The NOTEs:**
   - `sizing.rs` 610 has a √(1 − s²) cancellation the sweep missed: re-pose it in this PR if it is where a value is decided, else file it on the census row.
   - `axis_beside`'s doc overclaims "rounds at distance from origin": make it say what it does.
9. Merge `origin/main` and re-derive any gate counts it touches. The row's state-sync is the last commit.

Then report the head and the hosted run (each red attributed: the PR's, or main's with its row). A delta read follows (item 1 is a code change).
