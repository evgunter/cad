---
id: a-contact-fillet-merging-across-another-contacts-cylinder-edge-refuses
kind: issue
title: a line contact fillet whose support merges across another contact's edge on a cylinder refuses ContactUnbuilt::Held, and two such contacts deadlock
status: closed
opened: 2026-12-14
closed: 2026-12-23
pr: 10042
priority: P1
cost: H
---


Filed from the second review of PR 8994 (`a-blend-names-a-line-contact-as-its-site`, MAJOR A residue).

**What refuses.** Two unit rods kissing, both resting on one plate, drawn with their seams on the kiss (`seam = 0`). The union splits the second rod's circle at the kiss, so the kiss is recorded on an edge of each rod (an edge–edge record). Filleting either rod–plate contact refuses `BlendError::ContactUnbuilt { why: Held }`. The kiss itself builds, and after it each rod–plate contact builds. Pinned by `two_kissing_rods_on_a_plate_keep_each_others_records`, `crates/sweep/tests/a_line_contact_carves_alike_whatever_its_seams.rs:963`.

**Why.** Step 6 of the carve (`crates/sweep/src/blend/open/contact.rs`) makes the rod's rest one face again, as a face at rest must be maximal. The rest is a disk the kiss's edge crosses from rim to rim, so that edge dies. The kiss's record on it is carried onto the merged face, as `topo::MergedGroup::substitutions` carries a record on a killed shared edge (`BlendNaming::contact_substitutions`). That makes it an edge of one cylinder lying along the face of another, a tangent touch the census cannot confirm (`topo::CarryRefusal::Unread`). The surgery types that carry refusal as the contact's (`crates/sweep/src/blend/surgery.rs:1129`) rather than consume the kiss's record. Where the merged record is readable, the carry is fine: a rod in an L corner with its seam on the wall's line builds, and the wall's record moves from the seam onto the rod's face (`a_rod_in_a_corner_keeps_its_wall_contact`, `:1178`).

**Where it deadlocks.** Where two contacts each hold the other's edge, each refuses `Held`, and neither builds first. Three tubes in a row with every seam on a touch is one such layout: the middle tube's two seam edges are the two kisses' cells, so each kiss's fillet merges the middle tube across the other's edge. Two rods kissing in one bore with every seam at angle 0 is another. The refusal's text says so: blend the other contact first, or, where it refuses the same way, draw a piece with its seam off the touch. Pinned by `three_tubes_in_a_row_with_every_seam_on_a_touch_refuse_held` (`crates/sweep/tests/a_line_contact_fuses_its_caps_whatever_rings_they_hold.rs`). The same tubes with every seam off the touches build in turn.

**What it would take.** A census lane that confirms a straight edge of one cylinder lying along a face of another, tangent along it. This is the same missing record as `work/heldrecords/a-kiss-with-one-seam-on-the-line-and-one-off-records-no-line-contact.md`, where the union cannot record that touch at all. With it, the carried record reads and the fillet builds. P1 because the arrangement (rods side by side on a plate, drawn alike) is common stock.

## Closed (2026-12-23, REACHHOLD's `reachhold/line-in-a-curved-wall`)

`census::confirm_edge_face` reads a straight edge lying in a cylinder's
face, so the kiss's record is carried onto the merged wall and every
contact here builds, in any order: `two_kissing_rods_on_a_plate_keep_each_others_records`,
`three_mutual_touches_each_consume_their_own_records` and
`three_tubes_in_a_row_build_with_every_seam_on_a_touch_or_off_it` (which
replaces the row that pinned the deadlock). `ContactUnbuilt::Held` stays,
for a carried record the census cannot read on the merged wall, a ball at
rest on the seam merged away:
`a_ball_on_the_seam_a_fillet_merges_away_holds_the_blend`
(`crates/sweep/tests/a_blend_names_a_line_contact_as_its_site.rs`).
