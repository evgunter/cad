---
id: main-red-the-cut-cylinder-sidecar-volume-pad-at-817f348
kind: issue
title: Main red at 817f348: the cut_cylinder sidecar's KERNEL_VOLUME_PAD_MM3 reads 1405.83 where it pins 1022.37
status: open
opened: 2026-12-15
priority: P2
cost: E
---


`kernel_sidecars::kernel_sidecar_fields_match_live_kernel`, a slow-set
row (run with `--ignore-default-filter`), is red on main at the default
ε. The live kernel reads `cut_cylinder`'s volume pad wider than the
sidecar pins:

    cut_cylinder: want KERNEL_VOLUME_PAD_MM3=1405.8347308498753, sidecar has ["1022.370482199146"]

The pinned field is `crates/step-export/tests/fixtures/cut_cylinder.expect`,
asserted at `crates/step-export/tests/kernel_sidecars.rs:132`. It was
last re-synced by MEASUREDOOR (PR 6817, see
`work/measuredoor/main-red-reach-volume-backstop-rows-after-the-exact-sliver-bracket.md`).

Seen red at `817f348802c` (main, 2026-12-14) and at `d2dd804c425`.
The pad grows by 37%, so this is a widening to bisect before it is a
re-sync. The slow set runs the row only on a diff that touches what it
reads, which is how it stayed out of sight.

Found by ONEROUND (lane `frame-rotation`, PR 9006); the branch reads the
same 1405.8347308498753.

**2026-12-24, main `0c4668fa6`** (ONECOPY's `onecopy/moved-bodies`, on main's own sources). The row now names six fields, and two of them are volumes:

    cut_cylinder: want KERNEL_VOLUME_PAD_MM3=1405.834728925489, sidecar has ["1022.370482199146"]
    boss_union: want KERNEL_VOLUME_MM3=16471238898.038467, sidecar has ["16471238898.038471"]
    loft_prism: want KERNEL_VOLUME_PAD_MM3=1.0880185641326534E-5, sidecar has ["1.021405182655144E-5"]
    nonuniform_loft: want KERNEL_VOLUME_PAD_MM3=2.3832787595286703E-5, sidecar has ["2.4128847068520073E-5"]
    swept_elbow: want KERNEL_VOLUME_MM3=1178109327.1662161, sidecar has ["1178109327.1662164"]
    swept_elbow: want KERNEL_VOLUME_PAD_MM3=1.55431223447522E-5, sidecar has ["1.7046561015447784E-5"]

## 2026-12-24 (SECTARMS)

At main `d27a14b18` the row names five fixtures: `cut_cylinder`
(1405.834728925489), `boss_union` (`KERNEL_VOLUME_MM3` 16471238898.038467
where 16471238898.038471 is pinned) and the three lofts. The branch that
stores a loft's flat wall as a plane re-pins the lofts, whose bodies it
changes; `cut_cylinder` and `boss_union` stay red, with the same two
numbers there as on main.

**2026-12-25, SECTARMS' `sectarms/a-lofts-wall-is-its-kind`, merged with main `213e36fee7`** (not run on plain main). `loft_prism`, `nonuniform_loft` and `swept_elbow` are re-pinned there, since their walls became planes. `cut_cylinder` and `boss_union` read as above, and two bodies with no loft in them moved by one or two ulps:

    cone: want KERNEL_VOLUME_MM3=1047197551.1965975, sidecar has ["1047197551.1965976"]
    donut: want KERNEL_VOLUME_MM3=9869604401.089355, sidecar has ["9869604401.089357"]

**2026-12-26, on `export/spiric-fourth-order` merged with main
`a3abb4f5e6b`.** The row is red still, and so is
`step-export::all export::committed_fixtures_are_byte_golden`, at
`swept_elbow.step`: cap `DIRECTION`s and points differ from the committed
file in their last one or two digits. The body holds no spiric and that
branch changes the spiric's arm alone, so the drift reads as main's, with
`swept_elbow`'s volume above; it was not run on main itself.

- 2026-12-26 — Read again at `1b4bca6ef4` (OVOID, `ovoid/spheroid-step`, whose diff touches none of these bodies): `cut_cylinder` still at 1405.83, and five more sidecars are stale in their last digits, `boss_union`, `donut`, `loft_prism`, `nonuniform_loft` and `swept_elbow`.
