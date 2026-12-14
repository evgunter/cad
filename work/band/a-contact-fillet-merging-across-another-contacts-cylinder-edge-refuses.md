---
id: a-contact-fillet-merging-across-another-contacts-cylinder-edge-refuses
kind: issue
title: a line contact fillet whose support merges across another contact's edge on a cylinder refuses ContactUnbuilt::Held
status: open
opened: 2026-12-14
priority: P1
cost: H
---


Filed from the second review of PR 8994 (`a-blend-names-a-line-contact-as-its-site`, MAJOR A residue).

**What refuses.** Two unit rods kissing, both resting on one plate, drawn with their seams on the kiss (`seam = 0`). The union splits the second rod's circle at the kiss, so the kiss is recorded on an edge of each rod (an edge–edge record). Filleting either rod–plate contact refuses `BlendError::ContactUnbuilt { why: Held }`. The kiss itself builds, and after it each rod–plate contact builds. Pinned by `two_kissing_rods_on_a_plate_keep_each_others_records`, `crates/sweep/tests/a_line_contact_carves_alike_whatever_its_seams.rs:963`.

**Why.** Step 6 of the carve (`crates/sweep/src/blend/open/contact.rs`) makes the rod's rest one face again, as a face at rest must be maximal. The rest is a disk the kiss's edge crosses from rim to rim, so that edge dies. The kiss's record on it is carried onto the merged face, as `topo::MergedGroup::substitutions` carries a record on a killed shared edge (`BlendNaming::contact_substitutions`). That makes it an edge of one cylinder lying along the face of another, a tangent touch the census cannot confirm (`topo::CarryRefusal::Unread`). The surgery types that carry refusal as the contact's (`crates/sweep/src/blend/surgery.rs:1129`) rather than consume the kiss's record. Where the merged record is readable, the carry is fine: a rod in an L corner with its seam on the wall's line builds, and the wall's record moves from the seam onto the rod's face (`a_rod_in_a_corner_keeps_its_wall_contact`, `:1178`).

**What it would take.** A census lane that confirms a straight edge of one cylinder lying along a face of another, tangent along it. This is the same missing record as `work/heldrecords/a-kiss-with-one-seam-on-the-line-and-one-off-records-no-line-contact.md`, where the union cannot record that touch at all. With it, the carried record reads and the fillet builds. P1 because the arrangement (rods side by side on a plate, drawn alike) is common stock.
