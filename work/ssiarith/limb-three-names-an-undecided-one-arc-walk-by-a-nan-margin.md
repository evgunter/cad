---
id: limb-three-names-an-undecided-one-arc-walk-by-a-nan-margin
kind: issue
title: Limb 3 reports an undecided one-arc walk as an Invalid margin it never measured, so every stall reads alike
status: open
opened: 2026-12-17
priority: P3
cost: M
---


Filed by the SECTTORUS lane fixing the 45° plane × torus refusal
(branch `secttorus/tilt-45-march`), 2026-12-17.

## What

`ssi::certify::limb_three`'s `Shortfall::Undecided` arm decides
`ssi_tube_one_arc` on `Margin::of(NaN)`, so a one-arc walk that stalled
(`one_arc::face_roots` resolving no count, a link or an end reading no
sign) reaches the caller as

```
TubeNotOneArc { cause: Undecided(Indeterminate {
  margin: MarginDiag(Invalid), predicate: Some("ssi_tube_one_arc") }) }
```

The margin was never read: the NaN is a placeholder, and `Invalid`
names an enclosure that went NaN. Every stall of the walk reads alike,
whatever stopped it: a root on a box edge (the 45° plane × torus row
this lane closed), a piece past `EXIT_DEPTH` or `EXIT_PIECES`, an
unlinked pair whose linking read no sign, an end reading no sign.
Rows that met it and guessed at the NaN's source:
`pcert/the-tube-reads-an-invalid-margin-on-a-steinmetz-branch-clear-of-its-crossing`,
`ssiarith/limb-three-reads-no-margin-on-a-long-near-parallel-cylinder-arc`,
`ssiedge/plane-nurbs-certificate-refuses-at-rest-rows-of-lofts-and-sweeps`.

## Why it was not fixed beside the 45° row

Naming the stall changes `OneArcRefusal`'s public shape: its `Display`,
the exhaustive `decision` match in `ssi.rs`, the recourse arms, and the
sampled refusal lists in `topo`, `ssi::certify` and `edge_nurbs` tests.
That is this program's ground, not a payload change contained in the
one-arc walk.

## What a fix supplies

`Shortfall::Undecided` carrying where the walk stalled (which box, and
whether a count, a link or an end), and `OneArcRefusal` naming it
instead of an indeterminate margin, so a refusal says what to look at.
