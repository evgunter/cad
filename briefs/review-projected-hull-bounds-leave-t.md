# Review brief: PR 10086, limb bounds are `f64` and decided as bounds

- **The PR:** 10086, branch `scalar/projected-hull-bounds-leave-t`, FROZEN HEAD `7fb19a65dd0ada6fb7cff9c3a804fcaf159f0ef4`. Diff: `git diff 3ebf657f557...7fb19a65dd0`. The PR body is the author's account. Its suites are still running on this head: read the body again before you report, and take what it says ran as a claim.
- **Unit rows:** `work/scalar/projected-hull-bounds-are-operands-of-t-arithmetic.md` (P2; groups 1 and 2 only) and `work/scalar/certificate-bound-fields-hold-limb-bounds-as-t.md`.
- **Implementer brief**, on `scalar/briefs`: `projected-hull-bounds-leave-t.md`. After the lane's census the orchestrator narrowed it: check 4's eight sites wait for a design question, and the certificate's fields joined the unit. So a site of check 4 that still lifts a bound is not a finding.
- **Tier:** SINGLE, letter M, FULL. A certificate's floor is silent when it is wrong.
- **Ratified text:** `crates/geom-core/README.md`, DL5.2 (a bound decides at `f64`, or rides on a margin, and never becomes a `T`) and "Float rounding". `docs/DESIGN.md` `[tolerance.margins]`.
- **Your rows** go on `scalar/review-limb-bounds`, pushed. Commits there carry no trailers. Your report names no model.

## Claims to falsify

Each is my belief about the head, not a finding.

1. **Limb 2 certifies nothing false.** The old reading decided `pcurve_projected_lever` at `T` before it divided. The new one takes the hull's own bound, and says that the hull certifies the lever in certification arithmetic. Find a carrier and a torus, a cone near its apex, or a spindle's sheet, where the bound that limb 2 now accepts is below the true distance. The body's new row samples 2,001 points on one pose. Take poses with a lever just positive, a lever that changes sign inside a part, and a part that reaches the other sheet.
2. **What was refused in band and is certified now is right to be.** For each pose that main escalates on `pcurve_projected_lever` in limb 2, the new answer is a bound that would hold with no tolerance at all.
3. **No upper bound became a lower one, or was dropped.** `OffsetRead::upper` is NaN where no bound was read, and every reader that decides it stalls. `floor` is 0 where the rounds stopped on the bound. Follow each reader: `ssi/certify.rs`, `edge_nurbs.rs`, `certify.rs`, `pcurve_cache.rs`.
4. **Every reader of an edge's `max_residual` that needed the limbs reads `limb_sup` too.** The body says `EdgeErrors::of` is the one production reader. Search for the others: pads and tubes in the census, tessellation, a transform or a mirror that carries a certificate on, a body's export, the ledger, the Python binding, a document's stored form. One that reads the sampled residual alone now understates how far the carrier can be from its surface.
5. **A certificate that is carried on or compared keeps `limb_sup`.** Anything that builds a `Certificate` by hand, or merges two, or tests two for equality, handles the new field. Its `Debug` prints it where it is not zero: no golden or digest depends on the old print without a row that was looked at.
6. **The loop's tube is read as before.** Two ends of an extent stand for eight corners. Show by random poses that `read_loop_tube` and `height_against_tube` answer what main's answer, except where an outward rounding explains it, and say what happens for a frame that is itself an enclosure of real width at `Interval`, and for a tube a few ulps from the plane.
7. **What `Sym` and a dual lose is what DL5.2 says they should.** The tube's decisions were `T` expressions in the sphere's frame, and are now bounds with no expression. Say what a refusal on those predicates tells the author at `Sym` now, and whether anything that reads a decision's dependence on a parameter (a replay, a recourse) misses one that it had.
8. **`tube_transversality` rounded down, and `SsiCertificate` with no scalar, lose nothing that somebody reads.** At `Interval` the old field was an enclosure at the interval scalar.
9. **The trail is shorter, and only there.** Limb 2 no longer logs the lever's rounds. No K-row, parity row or ledger entry was loosened to hide a difference between scalars. Run `editor-core`'s `the_lanes_record_alike_at_the_nominal_interval` for a few witnesses that have a projected image or an SSI edge, against main. **Main is itself red there** for twelve witnesses, of another cause (`work/splice/a-stretchs-halving-stops-on-a-tie-its-own-steps-build-so-the-lanes-halve-differently.md`), so compare the two trees and not a colour.
10. **The rows can go red.** Find a change to `certified`, `round_bound`, `extents_along` or `EdgeErrors::of` that stays green and should not.
11. **Docs say what the code does.** The field docs of `Certificate`, `SsiCertificate`, `PlaneNurbsIncidence` and `OffsetRead`. A site that is marked owed names the row that now holds it.

## Out of scope

Check 4's eight sites; the three SCALAR lanes on the crossing readings (PRs 10047 and 10084, and the repair of the parity red). Report a defect there as a NOTE.

## Running things

- The PR is a draft and its hosted jobs are skipped. Do not wait for them.
- Main's own reds are named in the body. `every_poked_crowns_crossing_faces_are_never_read_embedded` takes well over an hour on main: leave it out.
- Build with `CARGO_INCREMENTAL=0`, one target directory, and fewer jobs if a build is killed.
- Aim to report within about an hour and a half. If a claim is not settled by then, say so and what would settle it.
