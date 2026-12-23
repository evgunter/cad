---
id: the-unmintable-neighbour-probes-pin-a-closing-mint-the-offset-doors-no-longer-run
kind: issue
title: shell10's unmintable-neighbour probes pin a closing pcurve pass the offset doors no longer run
status: open
opened: 2026-12-12
---


Found by PR 9052's review sweep (2026-12-12).

## Finding

PR 7497 removed the offset doors' closing pcurve pass
(`offset_charts_together_staged`, `offset_planes_together_staged`). The
finish now completes the rows. Three rows pinned the claim that the
door's pass was scoped, so that an out-of-scope chart a whole-body mint
refuses does not refuse the door:

- `topo` `offset_together::scope_walks::an_out_of_scope_faces_unmintable_chart_does_not_refuse_the_door`:
  deleted in PR 9052. Its premise is gone.
- `sweep` `shell10_r1_probes::r1_e2e_direct_door_over_one_of_two_with_an_unmintable_neighbour`.
- `sweep` `shell10_r2_probes::r2_e2e_axial_door_names_one_solid_while_the_other_is_unmintable`.

The two sweep probes now pass for a reason that does not involve the
scope: the door mints nothing at all. Their docs still say "red at the
merge base (the door's closing `mint_pcurves` refuses the neighbour's
chart)". Their out-of-scope `deep_dump` equality still says something
true (the door left the other solid alone).

## What a fix is

Decide what the scope contract means once the finish completes the
rows. Then either restate the two probes as checks through the finish,
or cut the scope-pass claim down to the `deep_dump` property and fix
their prose.
