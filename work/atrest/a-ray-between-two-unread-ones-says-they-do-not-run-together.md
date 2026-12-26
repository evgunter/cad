---
id: a-ray-between-two-unread-ones-says-they-do-not-run-together
kind: issue
title: Two rays that nothing reads are tried as running together though a ray between them runs with neither, and a corner by three edges within a degree goes unread
status: open
opened: 2026-12-25
priority: P3
cost: E
---


Found by the review of ATREST's `atrest/corner-in-a-touchs-arc` lane (PR 10814).

`crates/topo/src/ray_order.rs` tries a pair that is not read as running together
(`Leave::ways` of `Unread`), whatever stands between the two. Where a third ray
stands between them in the order tried and runs with neither, they cannot: the
gap between the outer two is the two gaps together, and each of those is past the
band while its rays both run. The order is tried all the same, and where it
answers otherwise the corner is unread.

**What it costs.** A refusal, never a wrong answer. In the review's survey of
31,976 readings on bodies, 270 that the order before answered were refused at
`a140bd0148`. 45 of those had a pair near 60 or 120 degrees, which is mended
since, and most of the rest were at three or four edges within a degree of each
other. In its model of rays, dropping such orders answers 765 of the 120,601
refusals of two corners and 1,041 of the 64,620 of a ray in a corner, and still
denies none.

**A fix**: in `Pairs::over`, pass over an order in which two rays are taken as
running together and a ray between them runs with neither. It wants the argument
above made for edges of any lengths, since each gap is read where the shorter of
its two edges ends.

**Closes when** three edges within a degree, the outer two unread and the middle
one read against each, answer as the middle one says.
