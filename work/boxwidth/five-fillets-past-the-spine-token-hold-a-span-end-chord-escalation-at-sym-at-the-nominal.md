---
id: five-fillets-past-the-spine-token-hold-a-span-end-chord-escalation-at-sym-at-the-nominal
kind: issue
title: Past the spine token, five fillets build at Sym<Interval> at the nominal holding a curve_pair_span_end_chord escalation, a distance [0, 1-3e-9] past the zero band, where f64 decides
status: open
opened: 2026-12-06
priority: P3
cost: M
---



Found by the spine-token unit's re-count (BOXFINISH M30's instrument on
the unit's head, `editor-core`'s CI set, default eps, local; measured).

Once a fillet's torus band mints at `Sym<Interval>`
(`a-fillets-spine-token-is-matched-by-value-equality-which-the-symbolic-scalar-answers-false`),
the replay reaches the surgery past the mint for the first time. Of
M30's 18 fillet builds, 11 now build clean at all three scalars, and 5
(`blend5_r1_probes::the_host_role_moves_when_a_parameter_edit_makes_a_support_planar`,
`blend5_r2_probes::the_base_rim_hosts_its_plane_too`,
`blend5_r2_probes::the_role_moves_when_an_edit_crosses_the_planarity_bound...`)
build at `Sym<Interval>` with the fillet node holding a
`curve_pair_span_end_chord` escalation:

- The margin is `[0, 1.06e-9]` to `[0, 3.18e-9]`: a distance clamped at
  zero whose enclosure reaches past the band's zero (1e-9).
- `f64` decides it.
- Plain `Interval` built the same node holding a
  `chart_singularity_nearer` escalation instead, which `Sym` decides.
  Since PR 9112 that order is read outside the log (ledger row F53), so
  it escalates at no scalar; what plain `Interval` holds there now was
  not measured again.

So the box lanes left these five undecided at the nominal. A drive over them has no deciding leaf.

**Not measured**: the read site of `curve_pair_span_end_chord` on these
documents (`geom-brep` `curve_face/plane_crossing.rs` names the
predicate), and whether the enclosure is the chord's rounding or a
read that widens. The first step is one traced representative.
