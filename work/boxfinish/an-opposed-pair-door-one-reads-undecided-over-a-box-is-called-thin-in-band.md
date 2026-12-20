---
id: an-opposed-pair-door-one-reads-undecided-over-a-box-is-called-thin-in-band
kind: issue
title: An opposed planar pair Door 1 reads undecided over a box is called ThinInBand, though its members overlap by the box's width
status: open
opened: 2026-12-20
priority: P2
cost: M
refs: [an-undecided-same-side-overlap-records-nothing-in-the-aligned-face-pair-arm]
---

Found by the same-side-overlap unit's trace (branch
`boxfinish/same-side-overlap-undecided`), on its `Sym<Interval>` fixture
(`crates/topo/src/census/same_side_undecided.rs`): two unit cubes
beside each other, the second at `x + 1 - d` with `d` a box over
`[-1e-3, 1e-3]`.

**What is there.** The opposed `x` walls (`x = 1` of the first cube,
`x = 1 - d` of the second) come back from Door 1 as
`CarrierEqError::Undecided { coincidence: Undecided(diag), relation:
SameOpposite }`. `in_band_reading` (`crates/topo/src/census.rs`) reads
every such reading as "in band" and records the pair `ThinInBand`:
*"An opposed pair in band hides no overlap thicker than the band: its two
materials lie on either side."* Over a box 1e-3 wide, members of the box
overlap by up to 1e-3, a million times the band. The finding's text
("whether they lie on one plane is within the tolerance band") and its
reason are both false of those members.

**Why it matters.** `ThinInBand` is not only a label: arm 2 of
`sweep_cross_solid_backstop` exempts from its material probe every
vertex whose touch a `ThinInBand` pair answered (`answered_in_band`,
`probe_vertices`), so a probe refusal owed at such a vertex is passed.
In this fixture the two solids are still refused (`blocks` reads the
other findings), so it is not silent here; nothing shows that holds
for every body.

**The same reading at its siblings.** `in_band_reading`'s aligned
branch reads `Ok(false)` as `ThinInBand` on the same premise;
`drop_shadows`' `near` and `thin_overlap` read a `decide` `Err` as "in
band", which is what `Err` means at a point scalar and not over a box
whose enclosure straddles the margin.

**What closes it.** Read whether Door 1's undecided coincidence is
undecided because the margin is in the band or because the box is wide
(the diag's margin against the band, or the scalar's own split), and
give the box case `MayOverlap`. Pin with the fixture above at a box wider
than the band.
