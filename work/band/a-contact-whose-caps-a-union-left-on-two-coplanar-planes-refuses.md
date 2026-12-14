---
id: a-contact-whose-caps-a-union-left-on-two-coplanar-planes-refuses
kind: issue
title: a line contact whose two caps a union left on two coplanar stored planes refuses ContactUnbuilt::Caps
status: closed
opened: 2026-12-14
priority: P1
cost: M
closed: 2026-12-14
branch: band/contact-caps-one-plane
pr: 9275
---


Found by the fourth review of PR 8994 (`a-blend-names-a-line-contact-as-its-site`), probe `rr4_l8_row_union_orders_and_caps` on `band/line-contact-rereview4-a134de`. It also reaches that probe file's L9 (a pipe on a plate, a rod in a pipe).

**What refuses.** Three rods in a row, unioned in each of nine associations. Where the second operand is a two-piece body, as in `c+(a+b)`, `c+(b+a)`, `a+(b+c)` and `a+(c+b)`, the union leaves one piece's z-caps on a stored plane of their own, coplanar with the other piece's. That pair's kiss refuses `BlendError::ContactUnbuilt { why: Caps }`; every other kiss builds. Pinned by `a_row_of_rods_builds_in_every_union_association` (`crates/sweep/tests/a_line_contact_fuses_its_caps_whatever_rings_they_hold.rs:431`), which asserts exactly four refusals.

**Why.** The lowering asks the two caps of an end to share one surface key (`crates/sweep/src/blend/contact.rs:252`). Coplanarity itself would follow from the battery: each cap is decided square to the line (`battery::contact_caps_square`), and both hold the touch. But the carve fuses the two caps (`open::contact::fuse`, `kfmrh`), and every rim edge of the dying cap keeps a description naming that cap's own surface key. With the key check lifted, the four associations reached finish and failed `DescriptionNotAdjacent` on those rims.

**What it would take.** Fuse through `kfmrh_describing`, re-stating each rim edge of the dying cap on the surviving cap's surface. Or re-plate the dying cap onto the surviving key first (`set_face_surface`), with its rims re-described. Then decide the caps' shared plane geometrically (each square to the line, both through the touch) and drop the key check. P1, because the union's association, which the user doesn't see, decides the build.

## Closed

2026-12-14, on `band/contact-caps-one-plane` (PR 9275).

**The key check is replaced by a decision.** The lowering no longer asks an end's two caps for one surface key (`blend::contact::contact_ends`). The battery decides instead, in one reading per end, that they are one plane over both their extents (`battery::contact_caps_square`, `BlendDecision::ContactCapsOnePlane`, `fillet3_contact_caps_one_plane`). Each cap has a term: the touch's distance from the cap's plane, plus the cap's tilt off square levered at the larger of the two caps' cover reaches from the touch. The reading is the sum of the two terms where the caps lie on two stored planes, and the larger term where they lie on one. Decided Zero, it puts every point of either cap within the band of the other's plane, so whichever cap survives the fusion, the other's rims certify on it. Otherwise the contact refuses `ContactUnbuilt::Caps`, and a cap whose boundary reads no cover refuses `UnsupportedGeometry`. The arm-levered `CapTransverse` check still runs first. `contact::end_point`'s foot of an end cell's start point rests on the decision.

**The fusion restates the dying cap's rims.** `open::contact::fuse` fuses through `kfmrh_describing` with `kfmrh_carried_redescriptions(keep, die)`, so every rim of the dying cap described on its own key is restated and certified on the surviving cap's.

**Pins.** `a_row_of_rods_builds_in_every_union_association` asserts all nine associations build. `caps_not_one_plane_over_both_extents_refuse_caps` takes tilts scaled to ε and covers both directions: the plate's wide caps tilted, and the rod's small cap tilted beside an exact wide cap in both union orders (both survivors). It asserts `Caps`, and that a hair-off small cap beside a narrow plate builds. It passes at ε 1e-9, 1e-6 and 1e-12, and is red against the per-cap decision of the PR's first fix pass (`Op`, a build, or `Escalated`). The review probe's L8 and L9 report no findings.
