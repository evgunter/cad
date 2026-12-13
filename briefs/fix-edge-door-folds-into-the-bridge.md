# Fix pass: PR 9142, the edge door folds into the certify bridge

The first review is in: NOT-MERGEABLE-AS-IS, with two MAJORs. Its rows are on
`scalar/review-edge-door-r1` @ `e48317e1`. Read that branch's row file
(`crates/geom-brep/tests/analytic_rung3_certificate.rs`). After this pass a
second review reviews the whole unit on your fix head, so leave the PR body
describing the unit as it then stands.
`docs/prompts/implementer-discipline.md` binds as before, foreground rule
included: never arm waiters or background chains for your own builds/tests,
and launch anything that outlives a 600 s call `setsid`-detached, then poll
it in the foreground. Merge `origin/main` in first (merge, never rebase).

## The two MAJORs share one fix

1. **The closure red is this PR's** (demonstrated). The mint's
   `stated_analytic_read` (`certify.rs` ~2568) now runs before the pins
   (check 3, ~5810–5826). On the at-rest `Chart` seam edge over a box,
   the finding moves from `Escalated { check: EndpointStart }` with the box
   recourse to `Incidence(Undecided)` with "move the geometry". sweep's
   `a_boxed_motion_moves_a_finished_body.rs` ~166 pins the box recourse for
   an edge certificate (fork 259 item 2). Its mutant "mint skips the stated
   read" restores the base's finding, so the cause is that read.
2. **The mint reads certification, at a dual too** (claim 2 is false).
   `stated_analytic_read` calls `crate::read_incidence`, which the
   pcurve-door row lists as `Certifies` end to end. The PR moved the
   non-spline read out of the certify engine into the mint
   (`stated_analytic_bound` became `return Ok(())`), and the README and
   `MintedEdge::of`'s doc now call it the mint's.

**Fix:** the stated analytic read goes back into the certify half, after the
pins. The mint reads nothing that is certification, at any scalar, and a dual
runs no incidence read. Then:
- the closure row's finding is the base's again; do not move the row's
  expectation;
- `MintedEdge::of`'s "No sample is read and nothing is certified" and the
  README's "no code path at that scalar can call a certifying function" are
  true. Re-read both.

If some part of the read must stay in the mint because a construction refuses
on it, stop and tell me which part and why before building around it.

## The rest

3. **Rows** (the PR adds none). Port the review's
   `a_dual_runs_nothing_past_the_mint_at_the_door_or_at_rest` under a
   plain name. Add a row that goes red under "the mint ends no spline read,
   definite included", or remove that read if fix 1 makes it the certify
   half's. Add a unit row pinning that `MintedEdge` has one constructor (style 9).
4. **The doubled sampled read** (5–9% at f64, 17–34% at Interval per
   certification of a spline net on an analytic chart). After fix 1, each
   certification should read the net once. Measure it. If it still reads
   twice, fold it or file a P2 row with the figures.
5. **The body's roster of readers of the endpoint kind** misses
   `topo/src/validate.rs` `certify_undecided` (~3998) and
   `classify_certify` (~3682). Add them, and check what they word after
   fix 1.
6. **The copy-out follow-up row** you filed goes from P3 to P2. The removed
   arm was the only test read of a locus's equality. Nine compare sites now
   pass a copy whose locus is absent or differs: sweep
   `a_dual_body_copies_out_to_its_plain_build` (2),
   `review_copy_out_1` (5), `review_copy_out_differential` (3); editor-core
   `a_dual_corpus_copies_out_to_its_plain_build` (2),
   `a_dual_stores_a_searched_crossing_as_its_record_does` (1); topo
   `copy_out.rs` ~597 and `validate.rs` ~12369's helper. Put that list
   in the row. Open PR 9108 (BOXFINISH) keeps this compare on its
   `HeldLocus`. Say in the row and the PR body which reader the merge with
   9108 has to pick.
7. **Docs:**
   - `EdgeCurve::attach`'s doc cites a README heading that does not exist
     (~2450).
   - `EdgeCurve::carried`'s doc says the certificate is
     `{samples, max_residual}` (~4054); it now holds a locus whose support
     is the pre-map carrier.
8. **One home for "end only a definite read"**, written twice today
   (`certify.rs` ~5572, `pcurve_cache.rs` ~11970), unless fix 1 removes
   one site.
9. **Four certifying entries with near-equal bodies** (`attach`,
   `certify_stated`, `reattach`, `recertify_stated`; `AtRest::run` a
   forward). Fold them if it is a small change. Otherwise file a P3 row
   naming them.
10. **`TangentTransport::uncertified`** has no caller. Delete it, or file
    the row the PR defers it to.
11. **At a dual, `Kept` doors keep `Some(Uncertified)`**, a keep that keeps
    nothing (`NewCurve::Kept`, `SegmentCurve::kept`, `GraftDoor`). Say in
    one doc sentence why that is right, or file a P3 row.

When done: push. Post your report on the PR as a comment, its text and not a
path (`gh api repos/evgunter/cad/issues/9142/comments -F body=@file`, with
the footer). Send it to the orchestrator with send_message. List each fix
with its commit and row, the closure row's finding before and after, what
moved, and anything you judged differently from this list, with the reason.
