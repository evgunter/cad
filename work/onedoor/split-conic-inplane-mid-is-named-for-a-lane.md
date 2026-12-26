---
id: split-conic-inplane-mid-is-named-for-a-lane
kind: issue
title: chord_join decides split_conic_inplane_mid, a K name with a lane's prefix, not its deciding module's
status: closed
opened: 2026-11-03
closed: 2026-12-24
priority: P4
cost: C
---


Found by `crossing-doors-leave-topo-for-geom-brep`'s rename sweep (2026-11-03).

`crates/topo/src/chord_join.rs` (`between_edge_is_section`) decides `split_conic_inplane_mid`, a crate-root module deciding under the splitting lane's prefix. `[topo.homes]`: a K name's prefix is the module that decides the margin. One site, one population, so a rename (`chord_join_conic_inplane_mid`, say), recorded in the K-REPORT census and in `docs/predicate-dimension-audit.md`'s `chord_join.rs` row.

## Closed (2026-12-24, tracker clean-up): fixed

Every K name is now `<crate>::<Enum>::<Variant>`, the enum declared by the deciding module (`work/ciw/census-decided-names-are-a-closed-type.md`, PRs 10061 and 10065). `split_conic_inplane_mid` is no string in `crates/`; `chord_join.rs` decides under its own `ChordJoinRead`.
