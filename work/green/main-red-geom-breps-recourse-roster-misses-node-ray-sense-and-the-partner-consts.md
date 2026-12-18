---
id: main-red-geom-breps-recourse-roster-misses-node-ray-sense-and-the-partner-consts
kind: issue
title: Main red: geom-brep's recourse roster misses NODE_RAY_SENSE, ON_PARTNER and OFF_PARTNER
status: open
opened: 2026-12-18
---


`geom-brep::all recourse_roster::every_decided_name_is_read`
(`crates/geom-brep/tests/recourse_roster.rs:324`), a slow-set row, is
red on main:

    a site names the const `NODE_RAY_SENSE`, not declared a carrier: pair_section.rs: NODE_RAY_SENSE
    a site names the const `OFF_PARTNER`, not declared a carrier: ssi/crossing.rs: OFF_PARTNER
    a site names the const `ON_PARTNER`, not declared a carrier: ssi/crossing.rs: ON_PARTNER

The consts are `crates/geom-brep/src/pair_section.rs:880` (read at
`:865`) and `crates/geom-brep/src/ssi/crossing.rs:52` and `:57`; the
roster lists none of them.

Reproduced on clean main `71ff35a37c` (`cargo nextest run -p geom-brep
--test all --profile ci --ignore-default-filter -E
'test(=recourse_roster::every_decided_name_is_read)'`), and the roster
still names none of the three at main `8beac7043f`. Hosted: PR 9031's
run 50363150550, `slow set`. The class is CIW's open
`work/ciw/main-red-the-geom-brep-roster-trails-every-merge-that-adds-a-name-site.md`;
this row names these three sites.

Found by ONEROUND (PR 9031, whose diff touches none of the three).
