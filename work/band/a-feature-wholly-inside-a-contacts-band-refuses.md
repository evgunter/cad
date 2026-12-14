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

**What refuses.** A feature lying wholly inside the horn a contact's ball fills refuses the contact's fillet. Two examples:

- a block floating in the kissing tubes' crescent: `a_block_in_a_crescent_refuses_at_the_reach`, `crates/sweep/tests/a_blend_names_a_line_contact_as_its_site.rs:482`;
- a notch cut into a plate under a rod's band: `p16_a_notch_in_the_plate_under_the_band` on `band/line-contact-review-8a7b66`.

The reach reads the feature (`reach::band_reach`), and the request refuses as an edge's band does where it would consume a feature (`BlendError::WhollyInside`).

**What it would take.** For an edge, consuming a feature is the open question of a band swallowing topology. For a contact, the horn is a void that the fillet fills with material, so a feature wholly in it is simply absorbed. The material union of the band with the feature is the answer, and the carve would have to kill the feature's faces with the annulus. Nothing asks for it yet.
