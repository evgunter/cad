---
id: a-contact-whose-caps-a-union-left-on-two-coplanar-planes-refuses
kind: issue
title: a line contact whose two caps a union left on two coplanar stored planes refuses ContactUnbuilt::Caps
status: open
opened: 2026-12-14
priority: P1
cost: M
---


Found by the fourth review of PR 8994 (`a-blend-names-a-line-contact-as-its-site`), probe `rr4_l8_row_union_orders_and_caps` on `band/line-contact-rereview4-a134de`. It also reaches that probe file's L9 (a pipe on a plate, a rod in a pipe).

**What refuses.** Three rods in a row, unioned in each of nine associations. Where the second operand is a two-piece body, as in `c+(a+b)`, `c+(b+a)`, `a+(b+c)` and `a+(c+b)`, the union leaves one piece's z-caps on a stored plane of their own, coplanar with the other piece's. That pair's kiss refuses `BlendError::ContactUnbuilt { why: Caps }`; every other kiss builds. Pinned by `a_row_of_rods_builds_in_every_union_association` (`crates/sweep/tests/a_line_contact_fuses_its_caps_whatever_rings_they_hold.rs:431`), which asserts exactly four refusals.

**Why.** The lowering asks the two caps of an end to share one surface key (`crates/sweep/src/blend/contact.rs:252`). Coplanarity itself would follow from the battery: each cap is decided square to the line (`battery::contact_caps_square`), and both hold the touch. But the carve fuses the two caps (`open::contact::fuse`, `kfmrh`), and every rim edge of the dying cap keeps a description naming that cap's own surface key. With the key check lifted, the four associations reached finish and failed `DescriptionNotAdjacent` on those rims.

**What it would take.** Fuse through `kfmrh_describing`, re-stating each rim edge of the dying cap on the surviving cap's surface. Or re-plate the dying cap onto the surviving key first (`set_face_surface`), with its rims re-described. Then decide the caps' shared plane geometrically (each square to the line, both through the touch) and drop the key check. P1, because the union's association, which the user doesn't see, decides the build.
