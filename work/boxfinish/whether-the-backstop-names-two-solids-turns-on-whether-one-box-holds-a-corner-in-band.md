---
id: whether-the-backstop-names-two-solids-turns-on-whether-one-box-holds-a-corner-in-band
kind: issue
title: Whether the backstop names two solids turns on whether one's box holds a corner of the other, so a box over a clear pair is refused
status: closed
opened: 2026-12-25
priority: P1
cost: M
closed: 2026-12-26
pr: 11705
branch: boxfinish/two-solids-shown-apart-leave-no-name
---


Found beside
`a-curved-face-pair-proved-apart-leaves-its-world-gap-undecided-on-the-record`.

Arm 2 of `sweep_cross_solid_backstop` (`backstop_instance_containment`,
`crates/topo/src/census.rs`) first asks of two solids whether the box of one's
corners is off the other's box on some axis (`CensusRead::BackstopContainment`).
A pair that this gate parts is clear and leaves no name
(`census_backstop_solids`); one that it does not is named, whatever the probe
then reads. So where a box's side slides past the other's corners, the nominal
and the box, or two members, differ in the pair's name or in the gate's
verdicts, though the two solids are apart at every member. The drive reads the
difference as a flip and refuses the leaf.

**The pose**, eps 1e-9: a cube with a corner cut off across its top, from
(1, 0) to (0, 1), its top at `1 + h`, and beside the cut a cylinder of radius
0.12 about (0.85, 0.85), from `z = 0` to 1. The two are about 0.3 apart, and
their tops face one way. They are assembled, and a union takes the assembly.
The drive goes to depth 8, with either solid first:

| `h`, in eps | certified | refused |
|---|---|---|
| -60 to 60 | 0.016 | 22 leaves; those listed are flips at `census_backstop_solids` or `BackstopContainment` |

A leaf from 30 to 60 eps, where nothing is in the band, is refused too. What
flips there was not traced further.

**Open:** what the pair's name may rest on instead. The gate is a prefilter,
and what the search means to say is whether one solid lies in the other,
which the probe answers.

**Done** when the union certifies over -60 to 60 eps.

## Read 2026-12-26 (nothing run)

What the name rests on in `backstop_instance_containment` (`crates/topo/src/census.rs`): the
candidate is `Clear` only if every hull of both orderings is parted by the gate and nothing is on
record of the pair. It is `Stands` where the gate's six margins all decided and none was negative
(`decided`), so two solids that the probe then finds clear are named. This is written down on
purpose there: the probe is read inside `read_candidate`, "so that no verdict of it lies between
two pairs".
So the name cannot simply move to the probe's answer: that would put the probe's verdicts between
two pairs' names, which the comment rules out. A change has to say what replaces that.
The gate's own doubt is narrower than the table suggests: `any` stops at the first negative axis,
so one sliding side matters only where no earlier axis has parted the pair, and the margins read
before it are on the record either way.

## Closed by PR 11705

The name does rest on the probe's answer now, and the objection above is met by
`geom_core::k_stats::step`: the gate and the probe are read inside the candidate, and where the two
solids are shown apart every reading of both is dropped with the candidate. So no verdict of the probe
lies between two pairs' names. A pair that is not shown apart keeps its name, and the readings stay
inside it.
