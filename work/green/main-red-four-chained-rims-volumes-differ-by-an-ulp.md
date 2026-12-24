---
id: main-red-four-chained-rims-volumes-differ-by-an-ulp
kind: issue
title: main red: the tour's four chained rims compare two volumes exactly, and they differ in the last place
status: open
opened: 2026-12-24
priority: P1
cost: E
---


`demos/tour/tests/review_blend2_r1_probes.rs`,
`p1_four_chained_rims_carve_in_one_call_through_the_facade`: "one call ==
bottom-up: 4.43864612039844086e0 vs 4.43864612039844175e0". Steady: 3 of 3
on PR 10060's head 2a368f6989, and 2 of 2 on main ded4864b58 without it,
with the same two numbers.

The two bodies hold the same faces under different keys, so
`mass_properties` adds the same terms in another order, and the row asks
for `==`. The other row beside it (P2) says so of the bud demo's pin.

Suspected, not yet run: PR 10179 (09ecd387c2), which reads a cone face's
flux about an anchor taken from the face's own vertices. The vase has
conical walls, so its terms changed.

Done when the row holds the two volumes to what a sum in another order may
move, or the sum no longer depends on the keys' order.
