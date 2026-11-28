# M17 — a centred (mean-value) reading of the undecided margins

Trees: all runs on `boxfinish/probe-switch-off` (box arm off, today's main, head
fa5b1c4886); probe code also on `boxfinish/probe-side-reading`. **Measured**
unless marked *inferred*. Tables: `probe/m17/`.

## What the probe does

For each ask the value leaves undecided (not a domain violation), in
`geom_core::sym::m16::probe17`, on the margin's EXPRESSION GRAPH:

- **c**: the midpoint of every moving bracket (PR 7712's `point_of` is not here).
- **One forward pass over the graph, per leaf**: each node carries its enclosure
  over the WHOLE box, the enclosure over the whole box of its gradient per moving
  parameter (forward mode, interval intermediates), its enclosure at c, and five
  `f64` members; remembered per leaf in a thread-local table keyed by node id.
- Kinks (`abs`, `min`/`max`, a straddling `Select`, a hull) and declines (`sqrt`
  reaching 0, a quotient over 0, `atan2` over its cut, `Free`, opaque) as specified.
- The reading `m(c) + Σ G_i (X_i − c_i)` ∩ value, at the decision's band;
  **bisected**: the box halved once along the parameter carrying most radius.
- **"Tightened", added by me**: each node's box enclosure is intersected with that
  node's own centred form before its parents use it.

*Caveat I am flagging:* a straddling `Select` is not continuous in general, so the
hull-of-derivatives rule is not a proof there; 21,436 of the drive's asks read
through one. No soundness difference showed, but that is a sample.

## The verdict question

The tour's first drive, each run whole, leaves compared by box:

| run | certified | refused | splits | leaves | leaf time | wall |
|---|---|---|---|---|---|---|
| observe only | 211 | 301 | 511 | 1,023 | 1,452 s | 394 s |
| centred ON | 211 | 301 | 511 | 1,023 | 1,498 s | 399 s |
| tightened centred ON | 211 | 301 | 511 | 1,023 | 1,472 s | 390 s |
| tightened + one bisection ON | 211 | 301 | 511 | 1,023 | 1,523 s | 404 s |

**No leaf changes its verdict in any run; none turns.** And none should:

**The 301 refused leaves, by their deciding node's last undecided margin** (the
node the leaf's `Bisect` names; with the tightened reading on):

| reason | leaves |
|---|---|
| `assert_bound`: the range crosses the band at the box's corners, derivative tight: a real flip | 301 |
| a margin that still straddles with members agreeing | 0 |
| a value with no expression / a hull / `atan2`'s cut / not a margin | 0 |

`assert_bound` is a document assertion's measured-versus-bound comparand. Its
gradient is tight (e.g. `(1.98…2.02, −1, −1)`), m(c) is a point, so `c ± radius`
is attained at the box's corners: of its 812 asks, 796 hold both definite signs
inside the leaf. The five members lie on the box's diagonal, where the terms
cancel, which is why M16b's sample showed "members agree" for most of them.
**So the drive's 301 refusals are the assertion's own boundary, reached at the
depth budget; no reading certifies them.**

## The cumulative table's new rows (37,278 undecided asks reaching the tier)

| reading | sign | zero in band | sliver | straddles | declines | empty | µs/ask |
|---|---|---|---|---|---|---|---|
| (M16b) form, all atoms + frozen opened | 1,964 | 0 | 0 | 22,812 | 12,442 | 0 | 39,355 |
| centred | 1,164 | 0 | 0 | 6,640 | 29,526 | 0 | 521 |
| centred, bisected once | +868 | | | | | | |
| centred, tightened | **23,144** | 0 | 0 | 8,132 | 6,002 | 0 | 597 |
| tightened, bisected once | +1,084 | | | | | | |

Declines: centred — `sqrt` over an enclosure reaching 0: 19,164; `atan2` over its
cut: 10,362. Tightened — `sqrt`: 6,002. No empty intersection. **`Free` in the
graph: 0 asks. Hull-carrying: 13,152** (tightened: 2,788 sign / 7,316 straddle /
3,048 decline). **Invalid margins (never reach the tier): 35,044 more**
(`curve_carrier_clear` 13,392; `curve_pair_span_end_chord` 8,928;
`side_at_infinity_winding` 8,260; `curve_carrier_gap` 4,464).

By predicate, tightened (n | sign / straddles / declines | medians: value width,
m(c) width, radius `Σ|G_i|·half-width`, members' range):

| predicate | n | sign | straddles | declines | value | m(c) | radius | members |
|---|---|---|---|---|---|---|---|---|
| `curve_carrier_clear` | 12,552 | 9,504 | 0 | 3,048 (sqrt) | 2.1e-3 | 8e-17 | 1.8e-6 | 1.8e-6 |
| `azimuth_near_cut_side` | 5,476 | 5,476 | 0 | 0 | 2.7e-6 | 4e-19 | 4.7e-9 | 7.0e-9 |
| `period_near_mark` | 5,452 | 2,264 | 3,188 | 0 | 53 | 50 | 1.0e-3 | 1.7e-5 |
| `curve_carrier_gap` | 4,820 | 3,736 | 1,084 | 0 | 5.1e-3 | 2.9e-3 | 9.7e-5 | 1.8e-6 |
| `curve_pair_span_end_side` | 3,048 | 0 | 3,048 | 0 | 7.1e-2 | 7.1e-2 | 6.8e-5 | n/a |
| `side_at_infinity_winding` | 2,954 | 0 | 0 | 2,954 (sqrt) | 1.4e-2 | – | – | 2.3e-5 |
| `curve_face_pose_disc` | 1,516 | 1,516 | 0 | 0 | 4.7e-3 | 8e-17 | 8.6e-6 | 7.4e-6 |
| `assert_bound` | 812 | 0 | 812 | 0 | 2.0e-5 | 3e-18 | 1.0e-5 | 5.0e-6 |
| `bool_ruled_region_frame` | 648 | 648 | 0 | 0 | 2.0e-2 | 4e-16 | 1.0e-5 | 7.5e-6 |

Untightened, the same predicates: `curve_face_pose_disc` radius 2.7e-4 against a
member range of 7.4e-6, `azimuth_near_cut_side` 1.2e-6 against 7.0e-9: **the
derivative's enclosure is loose by dependency in the node enclosures it is taken
over** (and most asks decline first, a `sqrt` or `atan2` argument reaching 0 or
the cut for the same reason). Tightening each node by its own centred form
removes that: radius ≈ the members' range.

## Where it still fails (tightened), one line each

- `period_near_mark` (3,188) and `curve_pair_span_end_side` (3,048): **m(c) is
  wide** (50 and 7.1e-2: a hull node at the centre itself); G is small.
- `curve_carrier_clear` (3,048) and `side_at_infinity_winding` (2,954): decline, a
  `sqrt` argument's enclosure still reaches 0.
- `curve_carrier_gap` (1,084): m(c) wide (hull-carrying, 2.9e-3); one bisection of
  the reading decides all 1,084.
- `assert_bound` (812): the margin's true range crosses the band (above).

## Soundness

Five members per decided ask: centred 744 asks, 0 differ (420 more not
evaluable); tightened **20,356 asks, 0 differ** (2,788 not evaluable, hulls).
Fixtures 122 and 172, slab/verb 40 and 58: 0 differ. Document replay at `f64`
members of newly certified leaves: **not applicable, no leaf is newly certified.**

## Form against centred, ask by ask (fixtures, slab, verb-built)

Fixtures (329 undecided; form decides 319): centred reads the same on 122, straddles
48, declines 149 (`sqrt` reaching 0); tightened: same 169, straddles 69, declines 81.
**The in-band zeros split by shape.** Where the margin is a polynomial residual the
derivative cancels exactly (radius 0) and the centred reading is the point
reading, in band: `pm_census_ef_residual` 24/24 Zero (the tilted cap),
`pcurve_line_chart_incident` 32/32, `pcurve_point_chart_incident` 24/24. Where it
is a norm at zero it declines: `carrier_endpoint_end` 64, `bool_contact_vertex`
17 (`sqrt` over an argument reaching 0). `pm_census_ef_residual_side` (least
band): centred straddles all 24, so it makes none of M16's 17 differing calls.
Census with the centred reading on: tilt (0.3, 0.2) 0 / 0 / 0 / 8 findings, tilt
(−0.45, 0.6) 0 / 0 / 3 / 8 (off: 6 / 6 / 6 / 14 and 6 / 6 / 9 / 14).

Slab + verb-built (180 undecided; form decides 144): centred the same on 40,
tightened 58; the rest straddle. Verb-built with it on: ± 0.05 builds; ± 0.1 and
± 0.25 still refused at `bool_join_nearest` (tightened: past the join, refused
`positive_volume_exact`); ± 0.45 refused. Door slab: refuses at 0.6 and 0.9 (off:
from 0.488).

## The invalid margins, traced (35,046 asks; your note of 20:40, read late)

Run on the same graphs (`m16::invalid_trace`): the deepest node whose enclosure
over the box is no value while its children's are.

| predicate | asks | the operation | its operand over the box | at five members |
|---|---|---|---|---|
| `curve_carrier_clear` | 13,392 | a quotient (`Inv`) | denominator [−5.4e-5, 3.4e-4] | 1.874e-4 … 1.920e-4, definite |
| `curve_pair_span_end_chord` | 8,928 | the same quotient | the same denominator | the same |
| `curve_carrier_gap` | 4,464 | the same quotient | the same denominator | the same |
| `side_at_infinity_winding` | 8,262 | `atan2` | y [−2.9e-12, 1.4e-13], x [−1.8e-12, 1.3e-12] | y −6.9e-13 … −7.6e-13, x −4.1e-14 … −4.5e-14 |

In each the operand is definite at every member and the violation is the
enclosure's width (960 of the quotient asks first meet a `sqrt` reaching 0). The
three curve predicates share ONE denominator; the winding's `atan2` is of a vector
1e-13 long at every member. **Not traced:** which stored value that denominator
is, or the function that mints it (the predicates are `geom`'s `on_carrier` and
the curve pair's span end; the winding is `solid_contain`'s loop turn).

The centred reading: untightened it declines all of them (quotient over 0 25,824;
`atan2` over its cut 8,262; `sqrt` 960). **Tightened it reads all 26,784 of the
three curve predicates Positive** (m(c) e.g. 7.47e-3, members 7.38e-3 … 7.56e-3)
and still declines the winding's 8,260 (`sqrt` reaching 0).

They sit in two document nodes (19,466 and 15,578 asks) and in 977 of the 1,023
leaves, **199 of the 211 certified leaves among them**: the builds tolerate them.
**No refused leaf's deciding node holds one** (all 301 name a third node, whose
last undecided margin is `assert_bound`).

M16b's two notes: answered in M16b's section 7. Not measured: members off the box
diagonal; the tour past its first drive; a `Select`-safe derivative rule.
