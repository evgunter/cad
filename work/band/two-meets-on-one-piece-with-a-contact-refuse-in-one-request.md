---
id: two-meets-on-one-piece-with-a-contact-refuse-in-one-request
kind: issue
title: a line contact sharing a piece with another meet in one request refuses ContactUnbuilt::Shared
status: open
opened: 2026-12-14
priority: P2
cost: M
---

Filed from the review of PR 8994 (`a-blend-names-a-line-contact-as-its-site`). Probes on `band/line-contact-review-8a7b66`, `crates/sweep/tests/review_line_contact_probes.rs`: `p06_three_tubes_all_contacts`, `p07_two_rods_on_one_plate`, `p09_contact_with_edges_in_one_request`, `p13_row_of_three`.

**What refuses.** A request naming a line contact together with any other meet (another contact, or an edge) whose supports lie on one of the contact's solids refuses `BlendError::ContactUnbuilt { why: Shared }`. The check is `shared_pieces`, `crates/sweep/src/blend/battery.rs:2897`, called at `:2180`. Examples: three tubes in a row, three mutually kissing, two rods on one plate, and a contact plus edges of either piece. Blending them one request at a time builds: the pin `a_contact_fillet_keeps_the_other_touch_on_its_support`, `crates/sweep/tests/a_blend_names_a_line_contact_as_its_site.rs:273`, builds both rods on a plate in turn and pins the refusal of both at once.

**Why.** Each contact's carve is planned on the source body (`surgery.rs`, `ContactPlan::plan`), but it is carved on the body that the request's earlier carves have already changed. Before this refusal, a shared piece reached the carve as a defect class.

**What it would take.** Plan each contact's carve on the current body, after the carves before it. The plan's feet and rims would then be read through the earlier carves' minted faces, and the fates composed across them.
