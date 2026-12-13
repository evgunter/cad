---
id: fillet-side-and-centre-arcs-and-off-axis-hops-record-no-direction
kind: issue
title: Fillet, side and Center arcs and off-axis hops record no direction, so they still reach the doors as a quotient with width
status: open
opened: 2026-11-14
priority: P1
cost: M
refs: [6963, a-door-reading-the-minted-axis-loses-identities-with-quotient-minted-partners]
---



Found by PR 6963's review (the profile half of the recorded
directions), and disclosed in that PR's body with no file behind it.
Line numbers are at that PR's frozen head `8835b1bb`.

**What is wrong.** A validated segment records the unit directions its
construction made, and PR 6963 fills them for the circle, the split
circle, the rectangle, directed legs, bulge, via and tangent arcs,
`arc_onto`, and hops along an axis. These verbs record nothing, so
validation mints the direction as a quotient of two points, which over
a parameter box has a width the geometry may not have:

- **Fillet arcs** (`crates/profile/src/path.rs:4387` `fillet_arc`,
  `:4450` `fillet_arc_carrier`). A fillet between two lines has its
  radials in hand: they are the two lines' unit normals, which the
  construction holds exactly where the lines' directors are exact.
- **Side arcs and `Center` arcs** (`path.rs:3811` `side_arc`, `:3836`
  `center_arc`). The centre is authored, so the radial is
  `(v − c)/‖v − c‖`.
- **`line_to` hops off an axis, and legs to an authored point**
  (`path.rs:5247` `chord_director`, `:4293` `emit_straight_leg_at`).
  The direction is the chord's unit.

**Two different things are in that list.**
- Where the construction holds the direction (a line-line fillet), it
  is dropped, which is this row's defect and is fixed by recording it.
- Where the direction really is a quotient of authored points (a hop
  between two boxed points, a `Center` arc), it turns over the box.
  The quotient's enclosure is then honest, but its length does not
  read as 1, which is the turning-frame question on ONEHOME:
  `work/onehome/check-1-reads-a-turning-frames-length-off-its-bracket.md`.
  Recording cannot fix that half.

**Not measured:** which shipped documents reach a door with such a
direction over a macroscopic box. The reviewer infers the tour's
rocker does (it is fillets and side arcs throughout,
`demos/tour/src/rocker.rs`); whether the rocker is in a driven
document is not checked. The doors' unit
(`the-sweep-doors-read-the-profiles-recorded-directions`) measures it
through its closing tests; if the tour's certified stop is held by
this, this row is P0 and blocks the switch's deletion.

**The test that says it is closed.** A filleted rectangle with a boxed
side and a boxed fillet radius, extruded at `Sym<Interval>` over a
macroscopic box, stores each fillet wall's `u_ref` with no width; and
`ProfileLoop::directions` is `Some` on a line-line fillet.

**Parked on the doors' unit (2026-11-15).** The test that closes this
row extrudes at `Sym<Interval>` and reads a wall's `u_ref`, which needs
a door that reads recorded directions; and that unit moves the
directions into `SegmentKind`'s arms, so a recording added before it
would be moved once more. Its measurement also says whether this row is
P0. What PR 6963's repair found applies here: a direction is recorded
as a constant only where the construction holds it as an identity of
the parameters, never where it is zero or axis-aligned at one
valuation.

**Re-parked (2026-11-23).** The doors' unit closed as a type move (PR
7384): no door reads a recorded direction yet, so the test that closes
this row still has no reader. It waits on the row that makes a door
read the record,
`a-door-reading-the-minted-axis-loses-identities-with-quotient-minted-partners`.

## Opened: the doors read the record (2026-12-13, BOXFINISH line-pair)

`a-door-reading-the-minted-axis-loses-identities-with-quotient-minted-partners`
closed: a line records its director and its signed length together
(`profile::Stride`) and every sweep door reads them, so this row's test
has its reader. Two measurements from that lane bear on it.

- **`sym_9`'s receipt.** The rounded pad's leaf
  (`editor-core` `sym_9_retry_interval::sym_9_the_drive_writes_the_ladders_receipt`)
  proves 1490 where main proved 1510 (`numeric` 1843 → 1863, `retried`
  11 → 2). The twenty are the pad's line carriers, now the exact axis
  and the signed other component, against its line×line fillet arcs,
  whose radials are still their chords' quotients: with the line
  carrier spelled from one chord read instead (quotient and norm), the
  leaf proves 1510 again, and with either half of the carrier alone
  respelled it proves fewer (1430, 1412). A fillet arc whose radials
  are its legs' recorded directors turned (the fillet-radials lane)
  is what this row's arcs owe.
- **A hop a fillet trims** (`path::line_to_point`, `line_to_start` on
  the `pending` branch) records the stride its trimmed chord mints
  (`t2 → p`), not the hop's director: the hop's director and the
  trimmed length would be two reads. A trimmed hop whose construction
  holds the direction (the corner, the setback along the hop's
  director) can record `(director, length − setback)` as one value;
  measured on `sym_9`, recording the hop's director there moved
  nothing.
