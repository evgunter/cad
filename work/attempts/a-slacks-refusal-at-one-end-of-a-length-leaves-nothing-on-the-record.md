---
id: a-slacks-refusal-at-one-end-of-a-length-leaves-nothing-on-the-record
kind: issue
title: Over a box, a reading refused by its slack at one end of a length leaves nothing, though a member may decide it
status: open
opened: 2026-12-30
priority: P2
cost: E
---

By reading, on `main` at `2034e83280`; no pose at a reader.

`both_sides` (`crates/geom-brep/src/extent.rs`) reads a length known from two sides at each end and
returns the first refusal. Where the band decides the reading at the lower end and the slack takes it
back (`link::metric::Refusal::Slack`), that refusal leaves no escalation. The upper end is not asked,
and a member whose length is near it may decide. `Cone::reads_with` then goes on to its next reference
with nothing open, over a member that answers by the one refused.
`link::Unsettled::lost_over_a_box` says of a slack that it "is decided, and so for every member", which
holds for the slack and not for the length.

**The cure is written**, on `attempts/a-reference-in-band` at `517650e4ee` (PR 12218, stopped for another reason):
`k_stats::at_both_ends` asks both ends, and where one is taken back by a slack and the other is
decided it leaves an escalation that a split may settle. It stands by itself. Its row is
`a_length_read_at_both_ends_is_final_only_where_both_are_in_band_on_one_side` (`geom-core`), and with it
the document of `a-reference-in-band-…` still certifies there.

The same function also makes a refusal final only where both ends are. On `main` that much certifies
nothing wrongly: a refused reference stays open there, and a leaf that a split would settle is refused.
