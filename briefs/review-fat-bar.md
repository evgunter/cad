# Review: PR 9443 (embedchart/fat-bar), frozen head 45b904ad05

Two reviewers, A and B. Your launch message says which you are. Discipline: `briefs/review-common.md`. Row: `work/embedchart/a-periodic-charts-two-shared-arcs-one-conic-cannot-confirm-are-read-by-no-run.md`. Trace brief: `briefs/trace-fat-bar.md`. Read the PR body whole. The lane's trace is on `origin/embedchart/fat-bar-measure` (066183b0de) and `-measure2`.

The change, in `crates/topo/src/injective.rs`:
- **Guard lift:** `reading_in`'s both-shared arm reads a torus corner of two shared wall images (spirics) as one run through the vertex (`walls_run`), no longer blocked by `wall_image(s, e).is_none()`.
- **Carrier arm:** `sign_on`'s carrier arm (`(None, _) => run.is_none() && ..`) now also signs a Zero::Curve with a RunOn, but only where the next edge's own image (Cap or Wall) reads zero under the carrier's ψ at the band.
- Witness: `germ_plane_torus_spiric::the_fat_corner_bars_lens_is_the_true_body` through the census door: 241 E / 24 R → 253 / 12, no Crosses. The other 12 are a new P2 seam row (two torus faces across a Seam), out of scope.
- The tour walk was still running at freeze: check the PR body for its result.

## A: soundness
- **The next-edge check is the core.** Derive why "first arc's image zero on the carrier, and the next edge's image zero too" makes the run's whole zero lie on the carrier through V. Is it read at Interval, at the band, at the right end and over the whole next edge (not a point)? What if the next edge's image is not a Cap or Wall form? Try to build a certified body that crosses: a run that leaves the torus past V, a next edge tangent to the torus only at V, a next edge on the torus's other sheet.
- **The guard lift:** with walls_run on the torus, can the both-shared arm present a run that is not one through V (the reach under a turn on either axis)?
- **The 12 newly Embedded:** verify independently, by geometry or an exact oracle, that the fat bar's corner solids are truly apart, for at least 3. If you can't, say so: that blocks the merge.
- **Mutants:** re-run the lane's (at least: drop the next-edge check; wrong band or end; guard not lifted). Name a guard no row distinguishes, and mutate it.

## B: contract, couplings, evidence
- **Coupling:** `sign_on`'s carrier arm is EMBED's ground. List every caller and every reader of a RunOn through the carrier arm (file:line), and verify by inspection that each is unaffected or correctly affected. Check that EMBEDSMOOTH's separators (first_order, notch_apart, parted_at_its_vertex from PR 9408) don't now see a signed run they didn't before, or, if they do, that it's sound.
- **Evidence:** the census door numbers (reproduce the witness at least); the tour walk (compare with main up to the teapot stall); topo lib under the ci profile.
- **Tracker:** the row's state, the new P2 seam row (scope and owner), the log line, lint, nothing in other programs' dirs unless legitimately filed there.
- **Docs:** the carrier arm's and the both-shared arm's docs state the new contract.
- Style, per review-common.

Report the verdict (APPROVE / APPROVE-WITH-FIXES / REQUEST-CHANGES) via send_message to "@parent". Push probes only to `embedchart/fat-bar-review-<a|b>`. Don't merge.
