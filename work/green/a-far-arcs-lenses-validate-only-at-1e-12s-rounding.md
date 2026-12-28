---
id: a-far-arcs-lenses-validate-only-at-1e-12s-rounding
kind: issue
title: The far-arc lens row's lenses validate only at 1e-12's rounding: scaled to any other ε they read tangent or below resolution
status: closed
opened: 2026-12-19
closed: 2026-12-27
---


Found by the admission-floor implementer (PR 9580). No CI job runs ε = 1e-12 any more, and the least admitted ε is now `.config/least-eps` (1.37e-12). The row `profile::all a_far_arcs_lens_reads_its_own_width::a_far_arcs_lens_past_ten_eps_wide_validates` (`crates/profile/tests/a_far_arcs_lens_reads_its_own_width.rs`) ran only at 1e-12, so it would stand down at every row CI draws.

The lenses' bulges cannot simply be scaled to the least ε. Scaled by `least/1e-12`, the lenses are again 10.3ε–11.9ε wide. Main's tree at `55017e23b`, at ε = 1.37e-12, then reads:

- lens 0: `ArcBelowSceneResolution { check: OnCarrier, .. }`;
- lens 2: valid;
- lenses 1 and 3: `TangentialContact` between the arc and its chord.

PR 9580's tree reads `TangentialContact` for lenses 0, 1 and 3 and validates lens 2.

Scaling the bulges by a further 1.1 to 3, at PR 9580's tree and the least ε, gives no width at which all four validate. A lens validates at 11.3ε and refuses at 12.3ε (lens 2), and all four refuse at 30ε–36ε. The arcs' centres are 1e5 to 1e6 off the origin, so the sagitta is decided under the rounding of a coordinate that large (about `u·r`, 20ε–80ε). The four lenses were found at 1e-12 and pass on that ε's exact roundings. They do not show that a lens past 10ε wide validates.

PR 9580 pins the row red at the least ε on its head's stop (lens 0, `TangentialContact`).

Owed:
- Either size lenses whose validity does not depend on one ε's roundings (a far centre whose `u·r` is under the band), or narrow the row's claim to what `loop_orientation`'s margin decides.
- Then unpin.

## Closed 2026-12-27

The four lenses have a radius of about 7.3e5 m, past the 1,002 m that the
least ε reads, and are refused for it by name
(`profile::all an_arc_past_the_rounding_reach_is_refused::a_far_arcs_lens_is_refused_by_name_at_the_least_eps`,
unpinned). The orientation that the old row was cut for is read by an area's
sign alone now, with no band on a lens's width. That a lens of its own chord
inside the bound can still be refused as crossing it is
`work/profile/a-line-arc-near-tangent-crossing-resolves-coarser-than-eps.md`.
