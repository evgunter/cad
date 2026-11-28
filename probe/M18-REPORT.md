# M18 — what makes the drive split, and what the invalid margins are

Tree: `boxfinish/probe-switch-off` with today's main merged (PR 7712 in), box arm
off, head after ad5c95f23d. No reading tried: one observe pass and one clean
timing pass of the tour's first drive (211 / 301 / 511 both). **Measured** unless
marked *inferred*. Tables: `probe/m18/`.

Members are now sampled at the **eight corners** of the box's three parameters
plus five points on its diagonal (13 per ask), as `f64` evaluations of the
margin's expression graph.

## 1. The splits table (511 splits)

Every split's parent names the same deciding node (one document node), and its
last undecided margin is the same predicate, **`assert_bound`** (a document
assertion's measured-versus-bound comparand).

| kind of the parent's deciding margin | both certified | one certified | both split or refused | leaf time under the children |
|---|---|---|---|---|
| (a) crosses: corner members hold both definite signs | 0 | 145 | 300 | 1,142 s + 3,490 s |
| (a′) reaches the band from one side: a corner member sits at 0 (2e-19), the rest one sign | 0 | 66 | 0 | 149 s |
| (b) straddles, every sampled member agreeing | 0 | 0 | 0 | – |
| (c) INVALID | 0 | 0 | 0 | – |
| (d) declined by the tier for another reason | 0 | 0 | 0 | – |

(The times are from the observe pass, summed over the whole subtree under each
split, so nested splits are counted more than once; they order the rows only.)

**No split has two certified children, and no split's margin fails to cross:**
there is no split a better reading or a better value would have saved. In all 511
the assertion's boundary passes through the parent's box (in 66 of them, through a
corner).

**Is 512 a depth budget or a work cap?** A work cap: the tour's driver sets
`max_leaves: 512` (`demos/tour/src/tolerance.rs`; the per-axis depth budget is the
default 24). Terminal leaves sit at different depths: certified at 1 (1 leaf), 4
(3), 5 (2), 6 (2), 7 (9), 8 (6), 9 (9), 10 (22), 11 (25), 12 (84), 13 (48); refused
at 12 (87) and 13 (214). So boxes do certify above the bottom level, and the 301
refusals are boxes the cap stopped on the assertion's boundary.

## 2. The invalid margins, traced (35,054 asks in this pass)

`m16::invalid_trace`: the deepest node whose enclosure over the box is no value
while its children's are, and one step back from its operand.

| predicate | asks | operation | operand over the box | at 13 members (corners included) |
|---|---|---|---|---|
| `curve_carrier_clear` | 13,392 | a quotient | denominator [−5.4e-5, 3.4e-4] | 1.874e-4 … 1.920e-4 |
| `curve_pair_span_end_chord` | 8,928 | the same quotient | the same denominator | the same |
| `curve_carrier_gap` | 4,464 | the same quotient | the same denominator | the same |
| `side_at_infinity_winding` | 8,270 | `atan2` | y [−3.1e-12, 1.2e-13], x [−1.9e-12, 1.3e-12] | y −7.6e-13 … −8.3e-13, x −4.5e-14 … −4.9e-14 |

**No member reaches the violation in any of the four**: it is the enclosure's
width only.

One step back:

- **The shared denominator is `sqrt(…) − (a sum)`.** The root is
  [5.6e-5, 2.4e-4] over the box (1.874e-4 … 1.920e-4 at members). The sum is
  **[−9.5e-5, 1.1e-4] over the box and −1.4e-20 … 6.8e-21 at every member**: a
  value that is zero at every member, read on the value channel as wide as the
  box, subtracted from a stored root. *Inferred, not re-traced here:* this is
  M12's finding, `geom_brep::quartic::quadratic_roots` dividing by `√disc − b`
  with the wall quadratic's `b ≡ 0` reading ± 1e-4; the shape and the sizes match.
- **The winding's `atan2`** takes `0 − (a difference)` for both arguments: each
  difference is [−1e-13, 3e-12] or so over the box and 4.5e-14 … 8.3e-13 at
  members: a vector about 1e-12 long at every member, three decades inside the
  band. The function is `solid_contain`'s loop turn (the predicate's site); which
  stored values the two differences are of was not traced.

They sit in two document nodes, in 977 of the 1,023 leaves (199 of the 211
certified ones); no split and no refusal has one as its deciding margin (M17).

## 3. The hull at the centre

For `period_near_mark` and `curve_pair_span_end_side`, the hull nearest the
margin's root joins two values whose node ops are `Sub` and `Add`:
`−1.5707963…` and `4.7123889…`, i.e. **the same angle and that angle plus one
period**, each a point at every member (corners included) and over the whole box.
In the deeper graphs (`curve_pair_span_end_side`, `curve_carrier_clear`) the
joined pair is [−26.7, 23.6] and [−20.4, 29.8], again one period apart, their
members not evaluable (hulls under hulls).

The shape is `Period::run_from` (`crates/geom-core/src/period.rs`): at a tie of
`period_run_behind` it returns `ahead.enclosure_hull(behind)` with
`ahead = n − from` and `behind = n + period − from`. So the hull is the join of
two candidates of a span selection's tie, **the two differ at every member by
exactly one period** (they are never the same number), and which one is right at
a member is decided by the sign of `n − from` there. *Not traced:* why the lane's
`period_run_behind` margin ties where the probe's own pass reads `n − from` as a
point; and whether every hull in these graphs is this one site
(`enclosure_hull` has no other caller in `period.rs` outside its tests).

## 4. How the leaf time divides (PR 7712 merged, clean pass, no sink)

| | leaves | leaf time | share | per leaf |
|---|---|---|---|---|
| leaves that go on to split | 511 | 215 s | 55 % | 421 ms |
| leaves that end certified | 211 | 80 s | 20 % | 380 ms |
| leaves that end refused | 301 | 97 s | 25 % | 321 ms |
| the first drive | 1,023 | **392 s** | | wall 107 s |

Before PR 7712 the same drive's leaf time was 1,452–1,546 s and its wall 394–404 s
(M16b, M17): about 3.8 times less leaf time now, same verdicts.

## Not measured

- The stored values behind the shared denominator and the winding's differences
  (one step back only; the function for the first is M12's, by shape).
- Why `period_run_behind` ties in the lane; hulls from sites outside `period.rs`.
- Members beyond 8 corners + 5 diagonal points; the tour past its first drive.
