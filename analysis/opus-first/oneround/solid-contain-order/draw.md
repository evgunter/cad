# solid_contain's order along a ray: the draw

- Unit: ONEROUND, `a-ray-orders-two-crossings-by-advances-that-its-incidence-rounds`, PR 11880.
- Letter H, tier dual, logged in `work/oneround/log.md` at 2026-12-27 00:26Z, before the draw.
- Protocol: `1a8bbd36424`.
- Drawn 2026-12-27 11:06Z, one `/dev/urandom` byte: **232**, arm **OO (a second Opus)**.
- A concurrent pair on the frozen head `41a5e69c0b624bbbb210f36a57ad11f51f31d51f`, against `bc19e36a7bc0c3e2ec39dcfd13cdc5c13600a2ba`.

- 2026-12-27 12:41Z: before either report was in, the implementer found a defect in the frozen head themselves: at the least ε, `a_side_read_over_a_box_is_every_members` is red on about 10 of 35 seeds (on 0 of 40 before the unit); the claim that it was green rested on two seeds. Neither reviewer was told. If one raises it, it is that reviewer's own finding; the implementer's finding is recorded here and is not a third review's.
- 2026-12-27 17:07Z — R2's report: `fb24c17568` on `oneround/review-solid-contain-order-c04937d0`. APPROVE-WITH-FIXES; 3 MAJOR (all DEMONSTRATED), 4 MINOR, 5 NOTE, 14 style. 21,579 s (5 h 59 min, a shared machine with a build-slot queue), 364,014 tokens. Rubric 4, 3, 3. R1 is still reading; nothing of this has gone to R1 or to the author.
- 2026-12-27 18:14Z — R1's report: `394f2e72af9` on `oneround/review-solid-contain-order-632c979f`. NOT-MERGEABLE-AS-IS; 3 MAJOR (all DEMONSTRATED), 4 MINOR, 2 NOTE, 19 style. 25,630 s (7 h 07 min, a shared machine with a build-slot queue), 200,202 tokens as the harness reports a subagent; 156,452 out, 34,223,964 read from cache, 7,834,680 written, 342 in. Rubric 3, 2, 3. Opus 5.6 (`claude-opus-5-6`) on all 362 of its messages.

## The orchestrator's correspondence, written before the coding (unblinded)

- Bilateral: the lever leaves out the advance over the sine (R1 M2, R2 M2; R1 has whole answers and lost cuts, R2 the order alone); a torus's root is placed off its crossing and nothing counts it (R1 M3, R2 M1; R1 names the arm that drops `q̂`, R2 the coefficients' own rounding); mutants no row catches (R1 m1 MINOR, R2 M3 MAJOR); no fast row orders (R1 m2, R2 m2); the torus row closed on "needs no charge" (R1 inside M3 and its deviations, R2 m3); stale rows and docs (R1 C11, R2 m4 and N2); `side_at_closest_as` (R1 C11, R2 N4).
- Unilateral R1: M1, the box row red by seed, MAJOR, DEMONSTRATED; m3; m4; N1; N2.
- Unilateral R2: m1, thin rings that no longer finish, MINOR, DEMONSTRATED; N1; N3; N5.
- Tally candidate: R1's M1, which the author had found for themselves at 12:41Z and told to nobody but the orchestrator.

## The blind coding

- Labels drawn 2026-12-27 18:15Z: byte **198**, so **A = R1, B = R2**. The two reports are copied whole: neither names a model, an agent or a slot.
- Coded 2026-12-27 18:18Z by a fresh subagent that read the two reports and the instrument alone (101,890 tokens, 95 s): **8 bilateral, 3 unilateral to A (R1), 4 unilateral to B (R2), tally 1** (R1's MAJOR 1, the box row red by seed). In `coding.md`. It confirms the correspondence above on every MAJOR.
- Its open question, ruled here (unblinded): the torus's root is **one** defect and not two. Both reviews say that a root stands off its crossing and that nothing counts it; they name two sources of the error. Split, the tally would be 3.
- On the tallied finding: the author had found the same defect at 12:41Z, before either report, so it would not have reached main.
