---
id: a-wrong-stated-image-is-undecided-where-a-measured-point-would-show-the-miss
kind: issue
title: A wrong stated image is undecided where a measured point would show the miss
status: closed
opened: 2026-12-25
closed: 2026-12-25
priority: P2
cost: M
---

A stated image that is off its carrier by less than half a period, a row
off its deck or a pole end stated off the pole, is refused at the box
scalars by an envelope term alone. That term is an upper bound, so it
shows no miss, and `envelope_verdict`
(`crates/geom-brep/src/pcurve_cache.rs`) answers
`PcurveCertifyError::Escalated` at the term. Nothing wrong certifies. But
the drive splits on that answer, and no split ends it: a wrong row is as
wrong over every half.

A point of the pair at which the residual was measured would show the
miss, and would end it at once. At `f64` check 3's samples are such
points. At the box scalars no sample is read.

**A lifted copy is shown already**, on every lane and at every scalar. Its
placement is the offset of one pair of chart points past half a period, a
reading and no bound (`placement_terms`, `chart_cover::off_placement`,
`OverBand::LiftedCopy`). It is decided only where the envelope has
refused, so a passing row takes no decision more. A sample's residual
could be asked in the same place.

The rows that hold the undecided answer today, and would hold the shown
miss: `a_pole_end_stated_off_the_pole_refuses` and
`a_projected_row_off_its_deck_refuses`
(`crates/topo/tests/m6_3_chart_completion.rs`).

## The advice

The refusal ends "Recourse: loosen the tolerance, …"
(`KERNEL_LIMIT_RECOURSE`), as `Unsized::Bound`
(`crates/geom-brep/src/recourse.rs`) does on every arm that can be read,
and `PcurveCheck::routing` sends every envelope term there. That includes
the shown lifted copy, and no tolerance helps a row that is a period over.

## Why P2

Only a defective body, or a file that states a wrong image, reaches it. It
is refused, which is right, and the advice was as wrong before the bound
was told as undecided.

## Done when

A fidelity term that a measured point shows missed answers the shown miss,
at every scalar, and that refusal, the lifted copy's with it, names the
image as wrong and does not advise the tolerance.

## Closed by PR 10933 (2026-12-25)

`envelope_verdict` asks the pair's largest measured miss where the envelope
has not answered: the placement's offset, and on the lanes whose samples a
box scalar does not decide before it the residual at the schedule's
stations. Past the band that is `PcurveCertifyError::ResidualExceeded` at
every scalar, and it ends as the miss it is, at `PcurveCheck::MapResidual`'s
ending, which advises no tolerance. An image that is wrong only between the
stations is still undecided, as it is at `f64`.
