---
id: a-line-contact-side-running-on-along-a-seam-refuses-its-ends
kind: issue
title: a line contact whose side runs on past an end along a seam of its piece refuses ContactUnbuilt::RunsOnASeam
status: open
opened: 2026-12-14
cost: M
priority: P3
---


Filed from the PR that closes `a-contact-between-pieces-of-unequal-length-refuses-its-ends`.

**What refuses.** A line contact builds where one piece runs on past an end only when that piece's side is a face. Take a rod drawn with its seam on the line, lying on a plate shorter than it: the rod's side is then an edge running on past both of the plate's ends. `contact_ends` (`crates/sweep/src/blend/contact.rs`) refuses that end `ContactUnbuilt::RunsOnASeam`, because the trim across the rod's wall would leave the touch along the seam, with its two feet on two faces. The row `a_seam_running_on_past_an_end_refuses_typed` in `crates/sweep/tests/a_line_contact_between_pieces_of_unequal_length_builds.rs` pins that variant in both union orders. Main refuses the same body `Ends` for another reason: it found no end record. The same rod with its seam off the line builds (`a_short_rod_on_a_long_plate_fillets_over_its_length`, plate under rod).

**Its neighbour, a seam in the strip, measured.** `ContactPlan::seams_clear` (`crates/sweep/src/blend/open/contact.rs`) reads each seam of a cylinder wall that runs on, in both forms (past one end, past both). It decides the seam's distance past the chord between the trim's feet, away from the touch (`fillet3_ring_clearance`):

- A seam decided on the chord or on the touch's side of it refuses `ContactUnbuilt::Foot`.
- A seam within the reading's band escalates.
- A seam decided beyond the chord builds.

The row `a_seam_in_a_running_walls_strip_refuses_typed_and_one_past_the_foot_builds` checks this for tube A against tube B over `[0.3, 0.6]` and over `[0, 0.6]`, at `r = 0.3`, in both orders, at ε 1e-9, 1e-6 and 1e-12:

| A's seam | outcome |
|---|---|
| `±0.3` | `Foot` |
| `φ − 64ε` | `Foot` |
| `φ` | `Foot` |
| `φ ± 4ε` | `Foot` or `Escalated` |
| `φ + 64ε` | builds to the closed form |

A plane wall has no rulings to read; an edge across a plate that runs on is not guarded and not measured.

**What it would take.** Build the trim across the wall as a chain of edges, one per face it crosses, split at each seam it meets. The strip the wall takes back would then be split at the same seams. The equal-end carve already handles a seam of a support inside a crescent this way (the annulus flood); the trim and the ring need the same.

**2026-12-24, tracker clean-up.** Banded P3, cost M: one seam placement, refused typed, and another placement builds.
