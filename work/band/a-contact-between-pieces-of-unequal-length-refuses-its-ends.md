---
id: a-contact-between-pieces-of-unequal-length-refuses-its-ends
kind: issue
title: a line contact whose two pieces end at different heights refuses ContactUnbuilt::Ends
status: open
opened: 2026-12-14
priority: P1
cost: H
---

Filed from the review of PR 8994 (`a-blend-names-a-line-contact-as-its-site`). Probes: `p10_unequal_heights` on branch `band/line-contact-review-8a7b66` and `probe_unequal_lengths_refuse_typed` on `band/line-contact-review-fbd40f`, both in `crates/sweep/tests/review_line_contact_probes.rs`.

**What refuses.** Two tubes kissing where one is shorter than the other (tube B over `z ∈ [0, 0.6]` against A's `[0, 1]`), or offset along the line (B over `[0.3, 1.3]`), refuse `BlendError::ContactUnbuilt { why: Ends }`. At an end where only one piece stops, its record pairs a circle edge of the stopping piece with a FACE of the other. `contact_ends` (`crates/sweep/src/blend/contact.rs:222`) takes a record only where each of its cells bounds a side's cell (`bounds`, `:202`), and a face bounds no face. So that end finds no record, and the two-end check at `:260` refuses.

**What it would take.** The band ends where the shorter piece's cap meets the longer piece's wall. On the longer side, the cut-off runs across the wall's face rather than along a cap. The carve's step 4 (`open/contact.rs`, the end arcs in the caps) needs a second form, an arc on one cap and a trim across the other piece's wall. Then predicate 6's square-cap test has one cap, not two.

This is the commonest arrangement of touching stock (a short rod on a long plate), so P1.
