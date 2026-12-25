---
id: a-foots-reach-has-three-types-and-its-absence-two-spellings
kind: issue
title: How far another candidate lies has three types in solved.rs, and none has two spellings, an absent reach and a reach of zero
status: closed
opened: 2026-12-23
closed: 2026-12-24
branch: boxfinish/a-reach-has-one-type
priority: P1
---

How far along its carrier another candidate for a solved place could lie
is one quantity, a bound in metres that some places do not have.
`crates/geom-core/src/solved.rs` takes it three ways:

- `decide_reaching`: an `f64`, always there;
- `decide_lengthened`: an `Option<f64>`, `None` where there is no other
  candidate;
- `decide_reaching_signed`: an `Option<T>`.

And a place with no other candidate is said two ways: `None`
(`geom::curves::on_carrier`, `geom_brep::pair_section`), and a reach of
zero that the reader tests for with `== 0.0`:
`topo::replace_face` (`within_eps_along`, the pairs' `all(along == 0.0)`
before it, and `along > 0.0` over a clamped edge's feet), and
`geom_brep::ssi::certify` (`HullArm`'s limb and `chart_domain_limb`).

It matters at two scalars. At `Sym` a margin with no bound can be proved
zero and one with a bound of zero can't. Over a box, a reach carried as a
`T` is read as its own interval, and its refusal is called final where a
split could decide it
(`a-leaf-is-refused-as-final-where-a-split-could-decide-it`).

The change: one type for it, which is `f64` (DL5.2: a bound never becomes
a `T`) and says its absence, taken by every reading in `solved.rs`, and
the zero tests above read as absence. What has to be settled for the
signed reading is how a meeting's reach, computed at `T` from the
crossing's data (`topo::region` `MeetingReach`), gives its upper end as an
`f64` at every scalar.

Found by the second review of PR 10008.

## Closed

`geom_core::solved::Reach` is the one type, and every reading in `solved.rs`
takes it as an `Option`. A length computed at the scalar becomes one by
`Reach::of`, which each scalar answers for itself (`Decide::reach_over`).
What was `Reach` (across and along together) is `CandidateBound`. The zero tests
in `replace_face` are gone: a span end, a closed form and a held point hand
on `None` from where they are made.

**One reading listed above was no absence**: `ssi::certify`'s hull limb and
`chart_domain_limb` test a measured distance, a chart image that does not
leave its domain, and a measured zero is an answer about that image. They
stay as they are.
