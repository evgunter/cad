# solid_contain's order along a ray: the draw

- Unit: ONEROUND, `a-ray-orders-two-crossings-by-advances-that-its-incidence-rounds`, PR 11880.
- Letter H, tier dual, logged in `work/oneround/log.md` at 2026-12-27 00:26Z, before the draw.
- Protocol: `1a8bbd36424`.
- Drawn 2026-12-27 11:06Z, one `/dev/urandom` byte: **232**, arm **OO (a second Opus)**.
- A concurrent pair on the frozen head `41a5e69c0b624bbbb210f36a57ad11f51f31d51f`, against `bc19e36a7bc0c3e2ec39dcfd13cdc5c13600a2ba`.

- 2026-12-27 12:41Z: before either report was in, the implementer found a defect in the frozen head themselves: at the least ε, `a_side_read_over_a_box_is_every_members` is red on about 10 of 35 seeds (on 0 of 40 before the unit); the claim that it was green rested on two seeds. Neither reviewer was told. If one raises it, it is that reviewer's own finding; the implementer's finding is recorded here and is not a third review's.
- 2026-12-27 17:07Z — R2's report: `fb24c17568` on `oneround/review-solid-contain-order-c04937d0`. APPROVE-WITH-FIXES; 3 MAJOR (all DEMONSTRATED), 4 MINOR, 5 NOTE, 14 style. 21,579 s (5 h 59 min, a shared machine with a build-slot queue), 364,014 tokens. Rubric 4, 3, 3. R1 is still reading; nothing of this has gone to R1 or to the author.
