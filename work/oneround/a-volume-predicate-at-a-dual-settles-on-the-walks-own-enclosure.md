---
id: a-volume-predicate-at-a-dual-settles-on-the-walks-own-enclosure
kind: issue
title: A volume predicate at a dual (Settle::AtMost/AtLeast/Contains) settles on the walk's own enclosure, a lane-free sign read
status: open
opened: 2026-12-13
priority: P3
cost: M
---


Found by the review of `the-piece-sort-reads-shell-roles-at-a-dual-on-the-value-channel` (BOXFINISH, `boxfinish/piece-sort`). That unit made every role read at a dual its base's read (`AtRestPolicy::roles_at_base`, `topo::props`). This is the sign read it does not reach, because it is not a role.

## The finding

`deciding_walk` (`topo::props`) settles a predicate read off the volume enclosure: `Settle::AtMost`, `Settle::AtLeast`, `Settle::Contains`. At a certifying scalar it confirms a settlement on the round's interval re-derivation (`Round::interval_volume`). At a dual `interval_volume` is `None` (`T::quad_lane()` holds no values), so it takes the `None => step(round.props().enclosure())` arm: it settles on the walk's own enclosure, with neither a re-derivation nor the stated rounding bound that `certify_role`'s `None` arm reads a role against. Whether a volume is at most a bound is the sign of `V − bound`, so this is a sign read with no lane, against PR 9016's rule that no sign read is lane-free.

`SignCertificate::outward_volume` falls back the same way at a dual: it reports the walk's own enclosure, one ulp out each side, as the bracket `MassPropsError::Undecided` and check 7's `VolumeSignUnresolved` carry.

## Who reaches it at a dual

- `SignCertificate::measure`, which is public, on a certificate a `_structural` door hands back at `Dual64` (`validate_geometric_certificate_structural`). `tier3_tests::a_structural_certificate_continues_at_a_dual_to_the_closed_form` exercises it.
- `measure_to` (`topo::props`, the test door the role battery reads).

`mass_properties` and `AtRestBody::measure` exclude a dual by type.

## The reviewer's blind spot

A sign taken by comparing a volume number by hand matches no pattern that review swept (`role_walk`, `certify_role`, `Settle::Sign`). Such a comparison is another instance of this shape, and nothing has looked for one.

## The shape of a fix

The same as the roles': at a dual, settle the predicate at the base on the body copied out. Or refuse it at a dual by type, as `mass_properties` does. The switch (`work/boxfinish/a-replay-finish-admits-a-body-the-builds-own-finish-refuses.md`) leaves no structural certificate at a dual to measure, so the public door's half closes there by bound; `measure_to`'s does not.
