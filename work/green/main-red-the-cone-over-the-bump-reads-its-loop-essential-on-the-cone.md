---
id: main-red-the-cone-over-the-bump-reads-its-loop-essential-on-the-cone
kind: issue
title: Main red (slow set): section_cert_rows' cone over the bump reads its one loop essential on the cone, where the row now asks neither
status: closed
opened: 2026-12-24
closed: 2026-12-24
priority: P2
cost: E
---


Filed by SECTCONE's tangent-ruling-clear lane (PR 10545), which met it on its CI's slow set: the diff adds a rows module to `section_cert.rs`, so the slow set picks up that file's rows.

## Measured

`crates/topo/src/boolean/section_cert_rows.rs` `a_cone_over_a_bump_meets_it_in_one_loop_about_its_axis` (slow set) asserts `!part.essential_f && !part.essential_g` (~573), since `87d6e42772` ("one loop, claimed essential on neither side"). The guard reads the cone first `Components { parts: [one loop, essential_f: true, essential_g: false, …], single: true }`, so the row is red.

PR 10545's CI (run 51575776092, `slow set`) met it on head `687c9fc8d42`. It is red locally with main's own `geom-brep` sources at `da7c0ddbb8`, and on main `52cec5bb21` merged in. The branch's change does not reach a cone × spline pair.

## Done when

The row and the guard agree on which surface the loop claims, and the row is green at the default ε.

## Closed

Mended on main by SECTARMS (`67f31b28bc`, "The cone over a bump: its loop is claimed essential on the cone", merged in PR 10629 at `b8229ddc55`): the row now asks for the loop essential on the cone, as the guard reads it. Green on PR 10545's head with main `27a3ed5421` merged in (locally, default ε).
