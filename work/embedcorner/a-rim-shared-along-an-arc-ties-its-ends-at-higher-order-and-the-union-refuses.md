---
id: a-rim-shared-along-an-arc-ties-its-ends-at-higher-order-and-the-union-refuses
kind: issue
title: A union whose rims share an arc refuses at tier 3: the two coincident rims tie at the arc's ends with no parting (TiedVertexUnread HigherOrder), red on main since 8097
status: open
opened: 2026-12-04
priority: P1
---

**Witness:** the slow row
`crates/sweep/tests/a_closed_conic_in_the_partners_face.rs:1482`
`a_hole_sharing_the_rim_along_an_arc_then_leaving_it_tangent` is red on main.
At θ = 0.5, ρ = 0.1, with the boss's vertex at 0, the union panics at
`:1580`:

```
A ∪ B: ResultInvalid { findings: NotFinished { findings: [
  TiedVertexUnread { vertex: VertexKey(7v1), edges: [EdgeKey(4v1), EdgeKey(27v1)], cause: HigherOrder },
  TiedVertexUnread { vertex: VertexKey(8v1), edges: [EdgeKey(3v1), EdgeKey(27v1)], cause: HigherOrder } ] } }
```

**Since when:** the row passes on main `bf5682378`, the commit before
8097's merge. It fails, with the message above, on `28c09a070` (the 8097
merge), on the tied-vertex head `34f45b58c`, and on `14edcbed9` and
`dca091225`. So 8097 (tied-vertex) turned it red.

**Why per-PR CI never saw it:** the row is in the slow set
(`.config/nextest.toml`). It runs per PR only when the diff edits its file
or spells its name. 8097's diff did neither, so only the nightly runs it.
Measured for PR 8142's delta review (NOTE-2).

**What refuses:** tier 3's tied-vertex check (`tied_vertex::settle`,
`crates/topo/src/tied_vertex.rs:303`). Its doc says the census has no
lane for two arcs that overlap, so two curved sides that curve alike
refuse `HigherOrder`. Here the hole's loop runs along the boss's rim from
azimuth −θ to θ, so at each end of the shared arc two rim edges leave the
vertex along one circle, with no parting. Two straight sides in the same
position pass (`Settled::StraightPair`), because the census reads them at
tier 3′ instead. The test's doc (`:1466-1480`) still expects tier 2 and
the certificate to pass and tier 3′ to fail `UnrecordedContact {
EdgeEdgeOverlap }` alone (the heldrecords row
`a-union-touching-along-a-coincident-rim-records-only-its-vertex-pair`).
Today the union does not finish at all.

**The fork:**
1. Give the census an arc–arc overlap lane, so that two coincident curved
   sides settle as two straight ones do and the union reaches the tier 3′
   finding the row pins.
2. Re-pin the row to the refusal 8097 ruled, and give the
   `TiedVertexUnread` refusal a recourse.

Option 1 keeps the row's claim. Option 2 is honest about today. Until one
lands, the slow set is red on main.

**Priority P1:** a red row on main whose cause is this program's own
landed work.

## Open, blocked on Ev's tier ruling (2026-12-04, PR 8189)

PR 8189 built option 1 and then, by the orchestrator's sequencing ruling,
dropped its tier-3 half. Tier 3 again refuses every coincident curved
tie `HigherOrder`, so this row's witness stays red as on main.

- **The question.** Tier 3 passing such a tie needs a reading of its
  sides somewhere before the body ships. Reading them at tier 3 moves
  the ratified tier boundary ("Tier 3′ reads every touch for sides",
  `crates/topo/README.md`, tier 3′). That question goes to Ev in its own
  `[ev]` PR. Both designers recommend that tier 3 finds a tied
  coincidence (lines and one-curve arcs alike) and reads no sides, and
  that the at-rest gate's record confirmation reads them.
- **The keel's goal** moves to that PR. The split's slit records are
  `work/heldrecords/a-curved-slit-fails-tier-3-prime-on-its-two-coincident-arcs.md`.

**What PR 8189 landed for it:**
- the census's curved overlap lane, with its sides read
  (`census::curved_overlap_sides`, through `line_wedges`' one wedge test,
  at the run's meeting and ends);
- ∖ refusing coincident arcs before it reverts
  (`RevertError::CoincidentArcs`).

Both are pinned on an untied pair,
`crates/sweep/tests/a_cylinder_and_an_annulus_pinched_along_one_circle.rs`.
