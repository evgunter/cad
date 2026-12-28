---
id: a-feature-wholly-inside-a-contacts-band-refuses
kind: issue
title: a feature wholly inside a line contact's horn refuses the contact's fillet
status: open
opened: 2026-12-14
priority: P2
cost: M
---

Filed from the review of PR 8994 (`a-blend-names-a-line-contact-as-its-site`).

**What refuses.** A block floating in the kissing tubes' crescent lies wholly inside the horn a contact's ball fills (`a_block_in_a_crescent_is_an_overlap_where_the_ball_reaches_it`, `crates/sweep/tests/a_blend_names_a_line_contact_as_its_site.rs:504`). The reach read its faces inside the band, and the request refused with a definite `BlendError::FaceClearance` (−0.031), not `WhollyInside`.

**Not this row: a notch under the band.** A notch cut into the plate beneath a rod's band (`p16_a_notch_in_the_plate_under_the_band` on `band/line-contact-review-8a7b66`; pinned as `a_notch_between_the_line_and_a_foot_is_no_leak`, `crates/sweep/tests/a_line_contact_band_is_minted_whatever_its_seams.rs:248`) is not in the horn: it lies below the plate's top. Its refusal is `FaceClearance` at the face-box pad margin (`work/band/a-contacts-foot-past-its-support-reports-the-box-pad-as-its-margin.md`), and absorbing it into the annulus would be wrong.

The reach is the only guard against the carve's annulus flooding into such a feature: the flood crosses every edge that is not a trimline or an end arc (`crates/sweep/src/blend/open/contact.rs`, step 5). Behind it, the carve refuses as a defect class an annulus holding a source face off its supports' sheets (`open/contact.rs:921`), so a leak the reach missed is loud, never built.

**What it would take.** For an edge, consuming a feature is the open question of a band swallowing topology. For a contact, the horn is a void that the fillet fills with material, so a feature wholly in it (the block, not the notch) would be absorbed: the band unioned with the feature. The carve would have to kill the feature's faces with the annulus, and the reach would have to tell a feature in the horn from one beside it. Nothing asks for it yet.

**Since PR 11151** the block above is no witness: it is a solid of its own, so
the fillet builds round it and says that what it adds overlaps the block. What
still refuses is a feature of one of the two solids that touch, inside the horn.
