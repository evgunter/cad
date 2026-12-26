---
id: a-contacts-band-clearance-is-a-box-screen-not-the-reach
kind: issue
title: a line contact's band clearance is a box screen, not predicate 2's exact reach
status: closed
opened: 2026-12-11
priority: P2
cost: M
closed: 2026-12-11
pr: 8994
branch: band/line-contact-site
---


Filed from `a-blend-names-a-line-contact-as-its-site`.

A line contact's bands are screened for predicate 2 by boxes alone (`crates/sweep/src/blend/open/contact.rs`, `clear`). Each crescent's horn lies in the prism of the triangles spanned at the two ends by the line's end point and the two feet. Any face of the body other than the contact's supports and caps whose certified box (`topo::FaceBoxes`) meets that prism's box refuses `ContactUnbuilt::Clearance`. That is sound, since no face reaches the band unread, but conservative: a feature near the horn that the exact reach would read clear also refuses. The exact reach (`crates/sweep/src/blend/reach.rs`, `straight_reach`) is keyed by a link's edge and its two end vertices (`link.start()`, `faces_at(v)`), which a contact link does not have (`chain::LinkEnds::Contact`).

Done when a contact link's reach reads its window between its two end points, capped by the plane its two caps share. Then a face crossing a horn refuses `FaceClearance` with its measurement, and a face clear of it builds.

## Closed

2026-12-11, in PR 8994 itself, on its fix pass. The box screen is gone. A contact's link now goes through predicate 2's exact reach (`reach::straight_reach`, generic over the link's site), its window ends at the line's end points and its caps. Pinned by `a_blend_names_a_line_contact_as_its_site::a_block_in_a_crescent_is_an_overlap_where_the_ball_reaches_it`.
