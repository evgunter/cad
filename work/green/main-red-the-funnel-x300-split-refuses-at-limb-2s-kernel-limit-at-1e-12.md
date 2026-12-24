---
id: main-red-the-funnel-x300-split-refuses-at-limb-2s-kernel-limit-at-1e-12
kind: issue
title: Main red at 1e-12: the funnel ×3e2 in reach_probes' cone-through-its-apex row refuses its split at limb 2's kernel limit, which the row does not admit
status: open
opened: 2026-12-15
priority: P2
cost: E
---


**Found by** ONEROUND's `oneround/funnel-box-probe` (PR 9407) while
pinning the same row's ×1e3 case, 2026-12-15. Measured at the slow job's
settings (ci.yml `slow:` env plus the opt-level-0 wrapper,
`--profile ci --ignore-default-filter`), ε 1e-12.

`mesh`'s `reach_probes::a_cone_face_through_its_apex_meshes_at_every_scale_and_pose`
(`crates/mesh/tests/reach_probes.rs`, the split's `unwrap_or_else`
panic) stops on its case "the funnel ×3e2":

```
the funnel ×3e2 splits, got Join(Euler(DescriptionUncertified { edge: Minted, error: AnalyticRung3(KernelLimit { operand: Cone, bound: 1.8058164932206295e-12, ..., stop: Stall, width: 2.501110429875...e-12, extent: 469.157... }) }))
```

The same message on `7a2c72627b` (main just before PR 7272), on main
`932c2ce50a`, and on PR 9407's head: not the session box's (the funnel
stands 300 m inside it, and the refusal is limb 2's at the split).

**The row does not admit it.** The row admits a refusal "at the cone
certificate's kernel limit below the default ε" only at the revolve (its
`build` arm); the split refuses through a panic with no admitted answer.
Its doc says that at ε = 1e-12 the ×300 funnel's revolve is past its
limit; today the revolve builds and the cut's minted edge is.

The row is in the slow set; the gate's slow job runs it at the default ε
only, so only the nightly meets this. Not bisected.
