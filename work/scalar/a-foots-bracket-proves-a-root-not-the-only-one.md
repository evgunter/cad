---
id: a-foots-bracket-proves-a-root-not-the-only-one
kind: issue
title: A foot's bracket proves a root of the along-residual, not the only one
status: open
opened: 2026-12-13
priority: P3
---


Owed by PR 9203 (`one-foot-on-a-carrier`). `geom::one_foot::search` (`crates/geom/src/curves/one_foot.rs`) shows a sign change of the along-residual `g = C′·(q − C)` falling across its bracket (a minimum of the distance), not a monotone piece: the bracket holds an odd count of roots, not provably one. Readers decide for every candidate within its reach (`Foot::on_carrier`, `pair_section::foot_along`, `replace_face`'s corner within ε), which holds wherever the bracket is; a reader that needs the foot unique (the branch a tangent is read on) does not have it. What it would take: a bound on `g′` over the bracket from below, which the evaluators do not give at a place today, the same slope verdict PR 9147's F1 asks of a shallow crossing.
