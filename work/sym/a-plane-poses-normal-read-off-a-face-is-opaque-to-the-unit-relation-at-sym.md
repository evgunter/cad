---
id: a-plane-poses-normal-read-off-a-face-is-opaque-to-the-unit-relation-at-sym
kind: issue
title: A plane pose's normal read off a face is opaque to the unit relation in the Sym replay
status: open
opened: 2026-10-23
priority: P2
cost: M
---

Found by the designer pair on MSOLVE's `a-plane-poses-foot-outgrows-the-coincidence-doors-budget` (record on `analysis/design-fork/msolve-plane-foot-sym-budget`), and filed by its implementer on PR 5624.

The tier folds `|n|² = 1` for a unit vector built from plain symbols. It does not fold it for the normal of a plane pose read off a face in the `Sym` replay. That normal is the carrier's stored normal, minted by Newell's method (`work/lathe/an-extrudes-cap-carrier-is-minted-by-newell-not-by-its-frame.md`) and normalised again by the pose read (`read_off` in `crates/editor-core/src/eval/wire/pose.rs`, through `pose_unit`).

Measured on PR 5624's branch:
- The split tool read off a box's cap has a normal whose `x` and `y` have value `0.0` but are not the literal zero node.
- The reunion's four crossing-vertex `OnCarrier` margins (281-node DAGs) do not discharge at 256, 300, 384 or 512 terms. They do discharge at 2048.
- On designer A's probe (a split on another body's top face, `coincidence_door::a_split_on_a_faces_plane_lays_its_crossings_on_that_face`), the crossings' margins do not discharge even at 16384 terms.

So this is not a budget problem.

Suspects, unmeasured:
- `pose_unit`'s re-normalisation of an already-unit carrier normal;
- a frozen node on the Newell sum;
- an entry of `scripts/gates/from-f64-sites.tsv`'s `launders(…)` class on the carrier path.

PR 5624 makes rung 1 prove these rows without the replay, so no row depends on this today.

**Done when** a plane pose read off an extruded cap has, in the `Sym` replay, a normal on which `|n|² − 1` discharges, or the reason it cannot is stated with its site.

## 2026-12-23: on a turned face the Newell normal freezes at the coefficient cap

Measured from PR 10004, on `prism_ops` faces (`topo` test support, whose
planes are minted by Newell's method too), at `Sym<Interval>` with one
corner moving by ±1e-4, the prism turned about `z` by a sine and a cosine
taken as `f64` numbers. Four starting corners for each pose:

| sine, cosine | `n·n − 1` | `u·v` (`v = n × u`) | a shared edge's side, true value zero |
|---|---|---|---|
| `0, 1` and `0.5, 0.5` and `0.625, 0.75` | zero, all four | zero | zero |
| `0.6`, `0.8` rounded to 24 bits | undecided, all four (±3.7e-7) | undecided from two | undecided from two |
| `0.6, 0.8`, and `sin`, `cos` of `0.7` | undecided, all four (±3.7e-7) | undecided, all four | undecided from two |

`u·u − 1` is zero in every case. With `rational::COEFF_BITS` (256) at 2048
and nothing else changed, every entry of the table is zero. A larger term
and degree budget (4096, 64) changed none of the undecided sides.

So here the normal is lost to the coefficient cap: Newell's sum and its
length multiply several 53-bit coordinates. That is the second suspect
above, a frozen node on the Newell sum. It was not measured on this row's
own probe, which reads an axis-aligned box; the pose read normalises the
normal once more there.

What it costs: over a box, on a face turned off the axes, a reading that
rests on `v` or `n` being a unit keeps an enclosure of zero. The chart
region's side readings are one (8 of 32 arrangements of a side-by-side
pair at ±1e-4).

Two ways out, neither tried: a normal minted from the frame the body was
swept in, whose unit relation needs no such product
(`work/lathe/an-extrudes-cap-carrier-is-minted-by-newell-not-by-its-frame.md`);
or a wider ring, which is known to cost time and to lose other discharges
(`work/sym/coefficient-ring-width-is-not-monotone-in-reach.md`).

## 2026-12-23: a line along two such normals' cross freezes too

Measured from PR 10183. A line through a face's edge along `n₁ × n₂` over
its length has `n₁·d = 0` exactly, and on full-mantissa boxes the certificate
cannot show it together with the start's height: one identity of both parts
freezes at 256 bits, where each part is decided alone. The cost of a wider
ring on four documents, and what it decides, are on
`work/sym/coefficient-ring-width-is-not-monotone-in-reach.md`.

**The same direction's `|d|² − 1` is lost too**, and with it any reading
that rests on `d` being unit. On random splits and booleans over a box
(`review/held-line-1`'s draws, the drive's rules with no retry), an edge
held on its two planes' line had its end check undecided 178 times. In 138
`|d|² − 1` was undecided, and in 136 so was the part along the line,
`t − w·d`, whose true value is zero. Two of them:

| `|d|² − 1` | `t − w·d` | `t` |
|---|---|---|
| ± 5.9e-9 | ± 5.9e-9 | 0.92 m |
| ± 1.1e-6 | ± 2.1e-5 | 3.3 to 3.4 m |

A ring retry at 1024 bits brought back 71 of the 235 draws that such edges
lose against main, with the drive's own retry in both (861 draws).

## 2026-12-24: an extrude's planes are frames, and their unit relations discharge

From LATHE (`lathe/extrude-cap-is-the-frames-plane`). The first way out
above is already taken for sweeps: since PR 6972 an extrude's caps and
line walls are its frames, not Newell planes, so the LATHE row it names
closed. On a slab whose sketch plane is turned by full-precision `f64`
sine and cosine (0.7 rad and atan2(0.6, 0.8), about `x` and about `z`),
corner a free symbol, in a deferring `Sym<f64>` session at 256 terms,
every cap's and wall's `n·n − 1`, `u·u − 1` and `n·u` decide Zero and
discharge (`a_sweep_keeps_the_frame_it_is_handed::a_turned_slabs_planes_keep_their_unit_relations_as_identities`).
The 2026-12-23 table above is on topo's `prism_ops` faces, which
`test_support_fixtures::plane` still mints by Newell; it says nothing
about a swept body. Whether this row's own probe (a pose read off an
extruded cap through `pose_unit`) now discharges was not measured.
