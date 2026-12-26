---
id: a-role-read-keeps-a-two-ended-bracket-that-nothing-hands-it
kind: issue
title: A role read keeps a two-ended bracket arm that nothing hands it, and a straddle refusal nothing raises
status: closed
opened: 2026-12-22
closed: 2026-12-25
priority: P3
cost: E
---

Left by `oneround/duals-role`, which deleted the lane-free role read, the
last reader of a volume's sign end by end.

Every production role read hands `topo::props::read_sign` one value
(`SignReading::Exact`): the interval re-derivation (`certify_role`), or an
enclosing scalar's own sum with a quadrature bracket read as its hull
(`Round::own_sum`). So:

- `read_sign`'s `SignReading::Bracket` arm is reached only by
  `role_unread_rows`;
- `RoleUnread`'s `lo` and `hi` are always one decision;
- `ShellClassifyError::Straddles` (its Python tag went with PR 10517) is built only
  where the two ends decide opposite signs (`shell_role_refusal`), so no
  door raises it;
- nothing reads `SignReading`'s `lever`, nor the lever `SignReading::ends`
  returns (its one caller drops it): the lane-free read was the last to
  meter a volume.

`SignReading::Bracket` itself stays in use as `MassProperties::reading`'s
answer, which `Round::own_sum` takes the hull of.

## Asks

Read a role off one value: `read_sign` takes the volume, `RoleUnread`
holds one decision, and `ShellClassifyError::Straddles` goes with its
words, its Python tag and its samples, unless a door is found that raises
it. `SignReading`'s `lever` goes with them, and `ends` where nothing
else calls it; so does the half of `role_unread_rows` that drives
`read_sign` with a bracket (`Off::Sum` of a `bracket(..)`). The variant is public, so check the façade and `pncad-py` for a reader
first.

## Closed

Done with `scalar/a-volume-is-a-sum-beside-an-enclosure`. `read_sign`
makes one decision, over both ends of a quadrature where there is one,
`RoleUnread` holds it, and `ShellClassifyError::Straddles` is gone with
its words and its samples. `BracketEnd` and `ShellRole::decided_at` went
with them.
