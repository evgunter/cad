---
id: a-seam-at-a-contacts-foot-refuses
kind: issue
title: a support seam within the tolerance of a line contact band's foot refuses ContactUnbuilt::Foot
status: open
opened: 2026-12-14
priority: P3
cost: M
---


Filed from the second review of PR 8994 (`a-blend-names-a-line-contact-as-its-site`, MINOR 2).

**What refuses.** A support's seam at a line-contact band's foot, or within the tolerance of it: about 1e-8 at the witness band, the escalation band where `split_edge`'s end test cannot tell the seam's vertex from the foot. Examples are kissing tubes with a tube's seam at, or 1e-9 from, the foot at r = 0.05, and a rod on a plate drawn with its seam at the quadrant at r = 1, where the foot stands on the rod's equator. These refuse `BlendError::ContactUnbuilt { why: Foot }`. A seam 1e-7 off the foot builds to the closed form. Pinned by `a_seam_at_a_foot_refuses_typed_and_a_hair_off_it_builds` and `a_foot_on_the_quadrant_seam_refuses_typed` (`crates/sweep/tests/a_line_contact_carves_alike_whatever_its_seams.rs:420`, `:1013`).

**Why.** The carve splits the cap's rim at each foot (`crates/sweep/src/blend/open/contact.rs`, step 2, `foot_refused` at `:597`, and through `split_rim` at `:599`). With the foot on the seam's vertex, no rim holds it strictly inside (`surgery::split_param_in_span` reads `None`), or `split_edge` reads it at an end (`SplitParamNotInterior`) or in band (`SplitParamEscalated`). Before this pass those were a defect-class `Op` or `UnsupportedGeometry`.

**What it would take.** Take the seam's vertex as the foot: no rim split there, the trimline and end arc starting at that vertex. That needs a decided "the foot is this vertex" reading (the split's own end test, read as a fact rather than a refusal). The trimline `mef` and the cap walk that picks its side already work from any vertex on the rim.
