---
id: a-kiss-with-one-seam-on-the-line-and-one-off-records-no-line-contact
kind: issue
title: a kiss with one cylinder's seam on the touch line and the other's off it records no line contact, only its ends
status: closed
opened: 2026-12-14
priority: P2
cost: M
closed: 2026-12-23
pr: 10042
---

Found by the review of PR 8994 (BAND, `a-blend-names-a-line-contact-as-its-site`). Probes on `band/line-contact-review-8a7b66` and `band/line-contact-review-fbd40f`, `crates/sweep/tests/review_line_contact_probes.rs`: `p14_mixed_seams_debug`, and the mixed-seam halves of `probe_unequal_tubes` and `probe_rod_in_bore_builds_the_right_horn`.

**What.** `topo::union` of two cylinders kissing along a line records the touch as a line contact (`ContactKind` edge–face or face–face) when both cylinders' seams lie on the line, or both lie off it. When one seam lies on the line and the other off it, the union records no line contact at all, only the two ends' `VertexEdge` touches. Two arrangements show it:

- a rod of radius ½ in a bore of radius 1, the rod's seam at π/2 and the bore's on the line;
- tubes of radius 1 and ½, the larger's seam at 0 (on the line) and the smaller's at π/2.

**Why it matters.** A line contact is a blend site (PR 6807's rule; `crates/sweep/src/blend/contact.rs`), so a kiss with no line record has no site to name: `fillet_edges` cannot be asked for it. The record should not depend on where each circle's chart is split.

- 2026-12-14 — seen again in the review of PR 9300 (BAND, `a-contact-between-pieces-of-unequal-length-refuses-its-ends`), probe `q6_seam_on_line_records`. Two unit tubes, one with its seams at 0 and π (on the line) and the other with its seam at π/2. The union records only the end touches, whether the tubes are equal (`[0, 1]`) or one is shorter (`[0, 0.6]`, `[0.3, 0.6]`). `crates/topo` is the same as main on that branch, so main records the same.

## Closed (2026-12-23, REACHHOLD's `reachhold/line-in-a-curved-wall`)

The union records the seam's edge in the other wall, so each kiss holds
one line contact whichever seams lie on it, and `fillet_edges` takes it:
`sweep a_line_contact_between_pieces_of_unequal_length_builds::a_kiss_records_one_line_whichever_seams_lie_on_it`
reads all three arrangements of this row over the four seam placements in
both orders.
