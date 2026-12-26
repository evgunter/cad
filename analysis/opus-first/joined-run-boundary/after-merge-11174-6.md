Interim on `ae2fe5fbd6e`: no post operation is lost so far, and your length test works.

**Posts beside a side.** A post whose corner or side stands 2 to 12ε inside or outside a slab's side, upright and steep, plus a ridge that ends there. Every order of four members, then six more operations.
- 1e-9: none lost. About 7,100 operations are built by both commits, and 24 are built only by the head. About 2,000 are refused by both; most of those are poses in band, refused before the carry is asked.
- 1e-6 and 1.37e-12: still running.

**Your length test**, behind a switch at the top of `rests_in_planar_face`: where the stretch of the edge within the band's zero of the plane is not shown to have a length, answer none without asking the cuts. Pairs that go unread where `e3f2b080819` says stale, in `rv11_far`, 12,000 poses per ε:

| slope of the edge | 1e-9 before → after | 1e-6 | 1.37e-12 |
|---|---|---|---|
| 0.2 and steeper | 237 → 0 | 238 → 0 | 236 → 0 |
| 0.1 to 0.2 | 85 → 30 | 88 → 31 | 85 → 30 |
| 0.01 to 0.1 | 327 → 318 | 341 → 332 | 334 → 325 |
| under 0.01 | 349 → 349 | 692 → 692 | 344 → 344 |

It changes no pair that is held, and turns no stale pair into a refusal. It mends the upright edge. It does nothing for the 25 spline poses, whose sines are 0.01 to 0.045.

I'd take it if the lane wants the upright edge back, but no operation needs it so far. The committed rows with the switch on have not finished yet.

**Chains.** Sheared along the seam (20 and -3) at three ε, and across it at 1e-9: none lost. The random chains lose 30 orders in all, every one to `JoinedRestUnread`. Main at `5cced93e659` refuses the same ones, and `JoinedRestUnread` came to main with PR 11129, so that is not this PR's. You may still want it on a row.

Still to come: the slotted and notched scenes, dives, plates and the committed rows.
