# CENSUSREAD — the plan

The census's own reads at rest. `python3 scripts/work.py status --program censusread`
lists every row; this names the clusters that set the order.

## The slate

Opened 2026-11-25 with 33 rows from CONTACTHOLD, all P2 to P4. The
CONTACTHOLD cleanup checked every row against main at `6003877ad`, so the
rows here are live as of that date. Where a row was found narrowed or
needing re-measurement, its body has a dated note saying so.

## Order

The P0 and P1 rows come first, as units, each with its tier and reason in
`log.md` (2026-12-25). The machine's one cargo slot sets how many run at
once.

| unit (branch `censusread/…`) | row | waits on |
|---|---|---|
| `edge-direction-error` (PR 11070) | `a-self-touch-whose-edges-leave-off-the-tangent-plane-is-called-a-crossing` (P0) | |
| `spline-face-direction` (PR 11499) | `two-overlapping-jaws-are-proved-apart-but-for-the-bound-on-pairs`, and the spline face left by the unit above; the two land together (`the-spline-direction-and-the-sheets-proof-land-together`, P0) | stacked on `edge-direction-error` |
| `thorn-in-the-gap` (PR 11243) | `a-thorn-inside-a-voids-gap-is-called-a-crossing` | stacked on `edge-direction-error`, whose readings it shares (`rest::lensed`); reviewed |
| `runs-cover-way` (PR 11375) | a spline run's way along an edge (P3) | stacked on `edge-direction-error`; reviewed |
| `touch-ends` (PR 11102) | `a-two-carrier-curve-touch-has-no-bounded-locus` | |
| `gate-edge-face-sides` | `the-gate-reads-no-side-where-an-edge-touches-another-solids-face` | |
| `solid-cells-at-an-edge` | `a-solids-material-about-an-edge-is-read-without-its-other-wall-there` (closed: its scenes are not sound), and the two crossed edges of `a-point-read-from-some-of-its-faces-can-be-called-a-crossing` | |

Then, not dispatched:
`a-touch-by-an-edge-tens-of-eps-long-is-read-a-metre-out-and-left-undecided`,
of which PR 11081 decided a part.

`tier-3-prime-passes-a-blind-holes-end-that-stands-through-a-blends-cylinder-wall`
(P0) is parked on EMBEDGATE's gate.

The rest is dispatched by cluster: the rows in a cluster read the same
functions.

1. **The edge lying in a face** (P2, design):
   `an-edge-face-record-off-a-line-and-a-plane-has-no-curve-touch-lane`
   and its producer are REACHHOLD's since 2026-12-23. Here,
   `census-reads-a-line-edge-in-a-curved-face-only-between-two-planes`
   follows them.
2. **Residuals read before the region** (P2): `the-census-confirm-pass-and-confinement-screen-escalate-a-residual-before-the-region`
   (it absorbed the confinement-screen and vertex-cut rows),
   `the-census-pierce-refuses-a-grazing-edge-within-its-placement-span-of-the-boundary`
   (it absorbed the stored-origin residual row), with
   `ef-bound-backing-refinds-a-cuts-vertex-by-distance` on the same
   vertex-cut code. They all touch `pair_holds_point`, `pair_holds_edges`
   and `confirm_edge_face`.
3. **Material sides**: `a-point-read-from-some-of-its-faces-can-be-called-a-crossing`
   and `a-touch-in-band-beside-a-confirmed-pair-is-read-for-no-side`.
   `two-ruled-sheets-meeting-along-or-across-an-edge-read-no-side` is near it.
4. **The self-touch links**: `a-lens-candidate-dropped-in-band-refuses-unreadable`
   is one unit, on `second_order`'s `pair` and `along_a_line`; it holds
   the sheet on a whole tangent plane too. Beside them are `a-lens-of-the-wrong-kind-for-its-region-refuses-instead-of-crossing`,
   `self-touch-cause-arms-no-row-reaches`,
   `one-material-leaves-its-in-band-arm-and-one-sector-reason-unpinned`
   and `a-same-solid-self-overlap-seen-only-as-touches-is-not-a-self-crossing`.
   The last one probably only needs its fixture built.
5. The rest in any order.

## Ratified ground (cited, not re-litigated)

- `docs/DESIGN.md` D1–D10 as ratified; `crates/topo/README.md` tier 3
  and tier 3′; the at-rest record rulings ATREST builds on (PRs #5555, #5494)
  and the finished-body records HELDRECORDS builds (PR 5967).

## Review posture

The review tiers of `memories/orchestration-model.md`. The lesson
CONTACT's reviews taught still holds, so briefs carry it: **nearly every
defect was a lever or a bound that is conservative for one verdict and
unsound for another**. A brief for any unit that levers a `decide` asks,
for each verdict, which bound makes that verdict sound. A lane measures
its row's repro on current main before it builds.

## Exit

The slate is closed or re-homed. This plan sets no `## Exit criteria`.
