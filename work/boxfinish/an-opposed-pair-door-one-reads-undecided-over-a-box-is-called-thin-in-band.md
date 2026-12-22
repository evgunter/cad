---
id: an-opposed-pair-door-one-reads-undecided-over-a-box-is-called-thin-in-band
kind: issue
title: An opposed planar pair Door 1 reads undecided over a box is called ThinInBand, though its members overlap by the box's width
status: closed
opened: 2026-12-20
priority: P1
cost: M
refs: [an-undecided-same-side-overlap-records-nothing-in-the-aligned-face-pair-arm]
branch: boxfinish/opposed-pair-thin-over-a-box
pr: 9731
closed: 2026-12-22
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

**The review's measurement** (PR 9693's FULL review, claim 7, on main
and on the PR's head alike): a unit cube and a brick
`[1 - d, 2 - d] × [¼, ¾]²` at `Sym<Interval>`, `d ∈ [-1e-2, 1e-2]`. The
census's whole output is one `CensusUndecidable { Face, Face,
ThinInBand }` ("hides no overlap thicker than the band"), which
switches arm 2's probe off at the brick's vertices, while members of the
box sink the brick 1e-2 into the cube: a million bands. A false
certificate over a box, hence P1. The pin is
`census::same_side_review_rows::opposed_walls_over_a_box_wider_than_the_band_may_overlap`
(1e-3 box), `#[ignore]`d red in its `Sym` half until this row closes.

**Its siblings, read and not this defect.** `thin_overlap` reads a
`decide` `Err` as "not thin", so an aligned pair's reason is
`MayOverlap`: the conservative side. `drop_shadows`' `near` reads it as
near, which drops only an escalation an unread pair's finding already
stands for. `in_band_reading`'s aligned branch reads a decided empty
area as `ThinInBand` on the same in-band premise as the opposed one, so
it closes with it.

**What closes it.** Read whether Door 1's undecided coincidence is
undecided because the margin is in the band or because the box is wide
(the diag's margin against the band, or the scalar's own split), and
give the box case `MayOverlap`. Pin with the fixture above at a box wider
than the band.

## Closed

PR 9731. An opposed planar pair that Door 1 leaves undecided is no longer
called `ThinInBand` on the band alone. `undecided_carriers` reads it through
`opposed_sink`, which decides each polygon face's deepest corner against the
other face's outward normal, as attempts in turn through the reader door:
- a face that reads shallow → `ThinInBand`;
- one decided sunk past the band → `MayOverlap` (`UnreadOf::Sunk`);
- one whose reading spans the edge → `MayOverlap` (`UnreadOf::Spread`).

Door 1's escalations of an undecided coincidence now escalate in
`one_carrier` and `confirm_face_pair` too, not read in band. The band's
edge test has one home, `Indeterminate::edge_reach`.

Rows: `census::opposed_box_rows`, `census::opposed_box_review_rows`.

Residue, on CENSUSREAD:
- `an-opposed-pair-with-a-curved-edge-reads-thin-off-door-ones-offset-to-the-band-plus-zero`
  (P2): a face with a curved edge falls back to Door 1's offset;
- `the-census-reads-of-a-coincidence-spanning-past-the-band-at-the-crossing-rung-and-the-confirm-pass-have-no-row`
  (P3).
