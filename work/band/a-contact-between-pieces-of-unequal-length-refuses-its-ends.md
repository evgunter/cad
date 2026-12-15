---
id: a-contact-between-pieces-of-unequal-length-refuses-its-ends
kind: issue
title: a line contact whose two pieces end at different heights refuses ContactUnbuilt::Ends
status: closed
closed: 2026-12-14
opened: 2026-12-14
priority: P1
cost: H
---

Filed from the review of PR 8994 (`a-blend-names-a-line-contact-as-its-site`). Probes: `p10_unequal_heights` on branch `band/line-contact-review-8a7b66` and `probe_unequal_lengths_refuse_typed` on `band/line-contact-review-fbd40f`, both in `crates/sweep/tests/review_line_contact_probes.rs`.

**What refuses.** Two tubes kissing where one is shorter than the other (tube B over `z ∈ [0, 0.6]` against A's `[0, 1]`), or offset along the line (B over `[0.3, 1.3]`), refuse `BlendError::ContactUnbuilt { why: Ends }`. At an end where only one piece stops, its record pairs a circle edge of the stopping piece with a FACE of the other. `contact_ends` (`crates/sweep/src/blend/contact.rs:222`) takes a record only where each of its cells bounds a side's cell (`bounds`, `:202`), and a face bounds no face. So that end finds no record, and the two-end check at `:260` refuses.

**What it would take.** The band ends where the shorter piece's cap meets the longer piece's wall. On the longer side, the cut-off runs across the wall's face rather than along a cap. The carve's step 4 (`open/contact.rs`, the end arcs in the caps) needs a second form, an arc on one cap and a trim across the other piece's wall. Then predicate 6's square-cap test has one cap, not two.

This is the commonest arrangement of touching stock (a short rod on a long plate), so P1.

## Closed (2026-12-14)

A line contact whose pieces end at different heights builds. At an end where one piece stops and the other runs on, `contact_ends` (`crates/sweep/src/blend/contact.rs`) takes the record pairing the stopping side's boundary cell with the running side's own face, and names the stopping piece's cap for both of the end's caps. Predicate 6 (`contact_caps_square`, `crates/sweep/src/blend/battery.rs`) reads that one cap, levered over the running wall too. The carve (`crates/sweep/src/blend/open/contact.rs`) cuts a trim across the running wall: a line on a plane, and on a cylinder the arc between its feet that passes the touch, which runs past a half turn where the ball is large against the wall. A seam of a cylinder wall in the strip refuses `Foot` (`ContactPlan::seams_clear`). Where the side stops at its other end, the strip below the trim is fused into the cap. Where it runs on past both ends, the band's outline is drawn in the cap and the wall keeps the rest as a ring.

Rows: `crates/sweep/tests/a_line_contact_between_pieces_of_unequal_length_builds.rs`. They cover a shorter tube at either end, an offset tube, a short tube in the middle, a rod on a longer plate and a plate shorter than its rod, a rod in a deep bore, a tube 16ε and 1024ε short, seams of a running wall in and just past the strip, and trims with feet at 90° to 121° on the running wall. Each row checks the closed-form volume in both union orders and is green at ε 1e-9, 1e-6 and 1e-12. The building rows are red on main (`ContactUnbuilt::Ends`); the seam and quarter-turn rows are red at the first head of PR 9300 (`NotFinished`).

Residue: a side running on along a seam of its piece refuses `RunsOnASeam`, and a seam of a running wall in the strip refuses `Foot`. Both are in `a-line-contact-side-running-on-along-a-seam-refuses-its-ends`.
