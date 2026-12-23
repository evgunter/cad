---
id: a-contacts-foot-past-its-support-reports-the-box-pad-as-its-margin
kind: issue
title: a line contact whose foot runs off its support refuses FaceClearance with the box pad, not the overshoot, as its margin
status: open
opened: 2026-12-14
priority: P3
cost: M
---


Found by the review of PR 8994 (`a-blend-names-a-line-contact-as-its-site`), probes `p08_narrow_plate` and `probe_rod_on_a_narrow_plate` (branches `band/line-contact-review-8a7b66`, `band/line-contact-review-fbd40f`).

**What.** A unit rod on a plate of half-width ½ builds at r = 0.05 and r = 0.0624 (feet at `x = ±2√r`, on the plate), with ΔV equal to the closed form. At r = 0.07 and r = 0.2 a foot runs past the plate's edge, and the request refuses `FaceClearance` at the plate's side face `x = ½`. The refusal is right: the band's trimline would leave its support. But its margin reads `−1.2e-8` at every overshoot.

**Why.** `−1.2e-8` is the face-box sweep pad, `escalate + 2·zero` (`crates/topo/src/boxes.rs:304`, `sweep_pad_width`), at the witness band (1e-8, 1e-9). The side face meets the band's region only along its top edge, where it joins the plate top at `y = 0`. The clearance (`reach::face_bound`, `crates/sweep/src/blend/reach.rs:2261`) reads that face's cells against the support strip's window, which is widened by twice the pad (`crates/sweep/src/blend/reach.rs:1411`), so the least bound is the pad itself. The overshoot, 0.029 at r = 0.07, appears nowhere in the refusal.

**What it would take.** Read a contact's foot against its support's own extent before the reach, as the edge blends' trimline clearance does (`fillet3_ring_clearance`). The refusal would then name the support and carry the overshoot as its margin. The carve's own foot search (`open/contact.rs`, step 2) already finds no rim there and would refuse as a defect class if the reach did not catch it first.
