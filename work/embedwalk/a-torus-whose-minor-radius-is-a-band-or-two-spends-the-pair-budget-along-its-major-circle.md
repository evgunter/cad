---
id: a-torus-whose-minor-radius-is-a-band-or-two-spends-the-pair-budget-along-its-major-circle
kind: issue
title: A torus whose minor radius is a band or two (the tube wall's thinnest bore) spends the pair budget: cells of its two halves across the tube, each presented by a seam side, are halved along the major circle and no separator parts them
status: closed
opened: 2026-12-10
closed: 2026-12-11
priority: P1
pr: 9027
---


## Finding

From EMBEDWALK's second residue trace of
`budget-refusals-on-valid-bodies-at-the-merged-gate` (2026-12-11),
harness `embedwalk/umbrella-trace-2-probe` (MEASUREMENT ONLY; what it
logs is on that row's `## Traced (2026-12-11, …)`). Hosted `probe.yml`
runs 48704418242 and 48707744177 (`sweep`, slow set, default ε).

**The body.** `sweep`
`verbs_tubewall_r2_probes::r2_the_bore_has_a_nonempty_escalating_zone`
builds `tube_along_arc_hollow` (major radius 2, minor 0.5) with the
wall `0.5 − gap`, walking `gap` down through the band. Each wall that
builds leaves a bore, a torus cavity of minor radius `gap`. Two of the
test's 76 asks refuse `Budget(Pairs)` on Torus `1v5` / Torus `2v3`,
the bore's two halves (windows `v ∈ [−5e-8, π + 5e-8]` and
`[−π − 5e-8, 5e-8]`), which share both seam circles (two edges, two
vertices). Receipt: 65,526 splits, 27,575 discharged, 176 certified,
37,960 abandoned. The other 74 asks, wider bores, are `Embedded`.

**What the splits are.** 65,008 of the refusing ask's splits on
`1v5` / `2v3` are departure splits with both sides presented by a seam
side (`torus:P-side`), `refine` `None`; 179 are at `zero_of`'s arm for
two opposite zero sides (`Local(Some(V))`).

**The cell pair at the budget** (depth 27): `1v5`'s cell
`u ∈ [4.82590, 4.82897]` (3.1e-3 rad, about 6e-3 m along the major
circle), `v ∈ [3π/4, π]`; `2v3`'s cell `u ∈ [4.82437, 4.82590]`,
`v ∈ [−3π/4, −π/2]`. Both `Undecided`; each holds both seams in reach
(`Local { edges: [1, 2] }`). The carriers sampled over them come within
`1.06e-8` (the cells' points at `v = π` and `v = −3π/4`, 45° apart
around the tube: a minor radius of about `1.4e-8`). The cells' carrier
hulls part by `+9.8e-9` along the best of the five directions, inside
the band, so the distance test does not discharge them either.

## Reading

The cells are about 6e-3 m long and the tube is about 3e-8 across. Every
cell of one half lies within the tube's width of the other half's
cells at the same azimuth, and no departure separator parts two cells that each hold
an arc of so thin a cross-section. `split_axis`'s metric rule halves the
cell along the major circle, which is the long side in metres. The turn
along `v` in one cell is a quarter turn or less, which is under
`TURN_FLOOR` (0.9 of a quarter turn), so the tube's cross-section is
never cut. The budget runs out while the cells are still a few
millimetres long. This is the thin-tube shape of
`a-thin-torus-whose-halves-share-both-seams-splits-along-its-major-circle-to-the-pair-budget`
(closed by #8769 for a minor radius of `1e-6` in the stored pose) and of
`a-narrow-sector-of-a-thin-tube-holding-both-shared-seams-is-halved-along-its-length`
(closed by #8939), at a minor radius of a band or two. Here both sides
are presented and the walk names no axis.

## Not determined

- Whether any cell size parts these pairs, that is whether a torus
  whose minor radius is about the escalation threshold is valid by
  `[topology.tiers]`. The door builds it (the test's `build` zone).
- The bore's exact minor radius at the two refusing asks (the test
  walks `gap` by `1/1.2` and does not log it).

## Traced (2026-12-11, validity, cause and PR 8948, `embedwalk/three-p1-probe-*`, MEASUREMENT ONLY)

**Harness.** As on
`two-lunes-of-one-balls-sphere-sharing-meridians-and-a-pole-spend-the-pair-budget`'s
section of this date: `sweep`'s probe file `three_p1_probe` walks this
test's `gap` ladder (`1e-2 / 1.2ⁿ`), logs each bore's minor radius,
and asks each build `clearance::embedded` at the gate's budgets. Hosted
`probe.yml`, `sweep`, slow set: main at default ε (48828295598), at
ε `1e-6` (48828321847) and at ε `1e-12` (48828327830); main + PR 8948
(48828514529); the monotone and `TURN_FLOOR` mutants (48828301448,
48828308184, 48828315455).

**The refusing bores, at three ε.** Each ε refuses exactly the bores
whose minor radius `r` lies between the band and `√2` bands. Every
bore past `√2` bands is `Embedded` in 454 splits, 0.1 s. The door
refuses (escalates) every bore under the band.

| ε | band | last `Embedded` bore | refused (`Budget(Pairs)` on `1v5` / `2v3`) | first the door refuses |
|---|---|---|---|---|
| `1e-9` | `1e-8` | `1.659e-8` (n 73) | `1.382e-8` (n 74), `1.152e-8` (n 75) | `9.6e-9` |
| `1e-6` | `1e-5` | `1.693e-5` (n 35) | `1.411e-5` (n 36), `1.176e-5` (n 37) | `9.80e-6` (n 38) |
| `1e-12` | `1e-11` | `1.625e-11` (n 111) | `1.354e-11` (n 112), `1.129e-11` (n 113) | `9.40e-12` (n 114) |

The default-ε receipt is the residue trace's: 65,526 splits, 27,575
discharged, 176 certified, 37,960 abandoned, 16 s.

**The body is valid.** The two halves (`v ∈ [0, π]` and `[−π, 0]`, the
seams the outer and inner equators) lie on either side of the plane
holding both seams, `z = 0` in the tube's frame. Each meets it only on
its own seams, at order one (`dz/dv = ±r` there), so they meet only on
what they share. `[topology.tiers]`'s face-level distances: neither
half has an unshared boundary piece, and each half's crown (`v = ±π/2`)
is `r√2` from the other half. That is past the band for every bore the
door builds (`r > band`), and the faces would lie wholly within each
other's band only under `band / √2`. The door's own escalation at the
band (`whether the hollow tube's wall leaves a bore is undecided`) is
the construction-side refusal, and it is placed right. So the two
refusing bores are valid bodies the walk does not certify, not bodies
construction should have refused. No re-banding.

**Cause.** `TURN_FLOOR` (0.9 of a quarter turn) halves each half-tube
across to quarter cells and then to eighths, since a quarter turn is
over the floor. Then only along the major circle (an eighth is under
it). So an eighth such as `1v5`'s `v ∈ [3π/4, π]` holds a seam, and
its partner's `v ∈ [−3π/4, −π/2]` holds none. The departure reading
puts the pair under the plane through the seams. The cell that holds a
seam meets that plane on the shared seam, but the seamless cell must
stand clear of it by more than the band, and it stands `r·sin(π/4)`
off. That is `9.8e-9` at `r = 1.38e-8`, the residue trace's best support
gap exactly. Splitting along the major circle never changes that
number, and splitting the seamless cell across keeps its edge at
`3π/4`. Its true distance to the seam cell, `2r·sin(π/8) = 1.06e-8`,
is 6% over the band, a margin the cells' sag along the major circle
(`L²/8R`, `2.3e-6` at the trace's 6e-3 m cells) cannot reach within the
pair budget. So the refusal sets in exactly where
`r·sin(π/4) < band`, that is `r < √2·band`. The table holds that to the
bore at all three ε.

**The quarter cells do not read either.** With `TURN_FLOOR` at 1.1
quarter turns (run 48828315455), every bore from `9.8e-6` down refuses
`Budget(Pairs)`, 144 certified. This is the floor's own doc's case: across
a quarter cell the chart line runs square to the seam's heading, so the
derivative the departure reads vanishes in the cell. The eighth split is
needed, and the fault is where it cuts.

**Proposed fix (EMBEDWALK, `crates/topo/src/clearance.rs`,
`split_axis` / `split_by`).** Where a touching cell holding one shared
seam is to be halved across at the turn floor, cut it off-centre: leave
the seam's side just under the floor (about 0.9 of a quarter turn from
the seam), so the seamless remainder lies at least `r·sin(0.9·π/2)`
≈ `0.988 r` off the seams' plane. That is past the band for every bore
the door builds down to about `1.01` bands, against `√2` bands today.
Splitting at the midpoint is a cost choice in the floor's doc ("an axis
choice decides nothing"), so the cut's place decides no verdict, only
which cells the readings see. The alternative is a presentation that
reads a seamless cell beside the seam within the band as reaching to it
(EMBED, `injective.rs`), which is wider. Neither was built.

**PR 8948 moves neither bore** (run 48828514529: the same two
refusals, the same receipt). Both halves lie on one torus, so their
depths about its core circle are both `r` and the radial gap is 0.
Neither monotone mutant moves them either.

**Not verified.** The off-centre cut was not built or measured. The
`r·sin(π/4)` reading of the separator clearance is taken from the
threshold's position at three ε and the residue trace's `9.8e-9`
support gap, not from a log of the departure reading's own value.

## Closed (2026-12-11, PR 9027)

`clearance::shared_cut` (EMBEDWALK, `split-cuts`): a touching cell halved
on an axis it turns between `TURN_FLOOR` and twice it, across exactly one
line of an edge the pair is near, and under four bands across that axis,
is cut `3π/8` of turn from that line instead of at its middle. The bore halves' quarter cells are then cut into
a seam part turning `67.5°` and a part off the seam standing
`r·sin(3π/8) ≈ 0.92 r` off the seams' plane, past the band for every bore
over about `1.08` bands. A named axis takes the cut too: the first build
cut only the turn rule's cells, and the second half's quarters, halved on
`zero_of`'s named `V`, stayed at their middles (log `seam=136`).

**The angle.** Cut just under the floor (`0.98` of it, `79.4°`), the wider
rung still refused: the two seam parts' departure, its sines at the far
end as low as `cos 79°`, did not part them. Measured on the gate-log
harness at the default ε (runs 48903590652, 48903600289, 48903610152,
48903618431): a seam part of `55°` or `60°` leaves the `1.15`-band rung
refused (the part off the seam stands `r·sin w` under the band), `63.4°`
and `67°` embed both rungs in 454 splits.

**Witnesses, the bore ladder's two rungs between one band and one and a
half** (`sweep` `the_walk_cuts_where_its_cells_read::a_bore_a_band_or_two_wide_is_embedded`,
the gate's budgets):

| ε | main `4e91ffa08a` | this PR |
|---|---|---|
| default | `Budget(Pairs)` `1v5`/`2v3`, 65,526 splits (48898866282) | both `Embedded`, 454 splits, 0.3 s each (48908693304) |
| `1e-6` | `Budget(Pairs)` (48898900026) | both `Embedded` (48908708748) |
| `1e-12` | `Budget(Pairs)` (48898924470) | both `Embedded` (48908727915) |

The span bound came from the slow `sweep` set. Without it, the cut also
fired on cells many bands across. A 20° sector of a thin rod
(`a_narrow_sector_of_a_thin_rod_holds_cheaply_as_built_and_holds_turned`)
cost 14,251 splits off the grid at radius `1.3e-3`, and ran out of
pairs turned, off the grid and mirrored at `1e-4`. The mirrored
bracket
(`the_bracket_a_hair_short_of_its_bands_crossing_is_embedded_as_built_and_placed`)
refused on another pair of faces (run 48908756585). Both rows pass
without the cut (48919857150).

**Residue.** Bores of 1 to about 1.08 bands still refuse. Their part
off the seam stands `r·sin(3π/8)` off the seams' plane, which is inside
the band there. The review measured `1.01` to `1.07` bands refusing and
`1.09` up embedding (run 48949978562). That residue is its own row,
`a-bore-under-one-and-a-tenth-bands-spends-the-pair-budget`, pinned at
`1.04` bands.

Main's rows stop at the first rung, the assertion's panic. The mutant
that never cuts off-centre turns the row red at the default ε (48908774378).
