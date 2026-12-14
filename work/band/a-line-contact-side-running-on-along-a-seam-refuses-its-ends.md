---
id: a-line-contact-side-running-on-along-a-seam-refuses-its-ends
kind: issue
title: a line contact whose side runs on past an end along a seam of its piece refuses ContactUnbuilt::Ends
status: open
opened: 2026-12-14
---


Filed from the PR that closes `a-contact-between-pieces-of-unequal-length-refuses-its-ends`.

**What refuses.** A line contact builds where one piece runs on past an end only when that piece's side is a face. A rod drawn with its seam on the line, lying on a plate shorter than it, makes the rod's side an edge running on past both of the plate's ends. `contact_ends` (`crates/sweep/src/blend/contact.rs`) refuses that end `ContactUnbuilt::Ends`: the trim across the rod's wall would leave the touch along the seam, so its two feet would lie on two faces. The row `a_seam_running_on_past_an_end_refuses_typed` in `crates/sweep/tests/a_line_contact_between_pieces_of_unequal_length_builds.rs` pins the refusal in both union orders. The same rod with its seam off the line builds (`a_short_rod_on_a_long_plate_fillets_over_its_length`, plate under rod).

**Its neighbour, unmeasured.** The trim's feet are taken on the running wall's own rim (`ContactPlan::carve_ends`, step 3, the `he_from(body, wall, foot)` read). A foot beyond a seam of that wall's surface, with the seam between the line and the foot, refuses `ContactUnbuilt::Foot` there. No row builds that body yet.

**What it would take.** The trim across the wall as a chain of edges, one per face it crosses, split at each seam it meets, with the feet sought on every face on the wall's surface as step 2 seeks the cap feet. The equal-end carve already treats a seam of a support inside a crescent this way (the annulus flood); the trim needs the same for a seam it crosses.
