# Designer A: round 4, as delivered (2026-12-14, about 01:47Z)

Shown report B's round 3 by label (`~/.local/share/cad-work/scalar-fork-map-round4/report-B.md`), with the same four questions. Harness usage for the round (the task notification): 261,620 tokens, 53 tool uses, 767 s.

## Round 4: answers to the coordinator

**1. Is a moved `f64` net a sound reading of the admitted fit? Not the way the code makes it.** The placed row's band does not cover the rounding of the shift, and no reader can see that rounding to pay for it.

- **What the shift computes.** For a spline row, `Deck::apply` (`crates/topo/src/joint.rs:159`) goes through `shift_along` to `translate` (`crates/geom-brep/src/pcurve_cache.rs:1458`, `:2051`). That adds `Period::times(k)` to every control point. `times(k)` is `k·length`, and a knot domain's length is `hi − lo` (`crates/geom-core/src/period.rs:231`). So each moved coordinate is `fl(c + fl(k·fl(hi − lo)))`.
- **How large the error is.**
  - Per coordinate it is at most about `u·(|c| + 2|k|L)`, where `u = 2⁻⁵³` and `L` is the period length.
  - When `lo = 0` the length is exact, but the sum `c + kL` still rounds.
  - B-spline basis functions are non-negative and sum to one, so the curve moves by no more than that in each chart coordinate. Multiplying by the chart's sup stretch gives metres.
- **The band does not cover it** (sure on the code). The check decided the stored net's envelope against the band, so the band says nothing about any other net. Nothing in the moved net records its rounding.
- **Readers treat the moved numbers as exact.** `spline_trim::bezier_pieces` enters each control point as `Tracked::exact(c.x)` (`crates/topo/src/spline_trim.rs:1393`). It charges its own arithmetic, not the rounding already done upstream.
- **Size** (likely).
  - At `k = 1`, on a unit knot domain and a wall about 1 m across, it is about 1e-16 m, roughly 1e-7 of the default band.
  - But `k` is uncapped by design (DR-263: no cap on a branch, decided out to `i32::MAX`). At `k ≈ 1e6` on a 10 m wall it is about 1e-9 m, which is past the band in the 1e-12 sweeps.
  - So the term is negligible in practice, but nothing pays it. DL5.2 says a rounding pad is carried as an allowance term, not assumed away.
- **By scalar.** At `Interval` the shift is enclosed, so the moved net is a sound enclosure. At `Sym` it is exact. Only at `f64` is it unpaid.
- **What a reading would need, and who pays.**
  - It would need an allowance for the shift's rounding, in chart units, converted to metres by the stretch.
  - Only the maker, `Deck::apply`, knows that allowance. It would have to travel with the moved net as a second field that every reader adds to the band.
  - That is the same "remember the offset" convention I raised against the pair, turned around.
- **Under the pair, the rounding is paid where the shift happens.** The reader applies the integer in its own tracked arithmetic, or rounds a box outward. The tree already does this in two places:
  - `injective::ChartCurve` reads "the same row moved by its closing deck element", with "an enclosure of the shift a lap read across the join is moved by" (`crates/topo/src/injective.rs:474-480`, `:9635-9648`). It also applies an affine `frame` to every value it reads (`:482-486`).
  - `LiftedRow.stored` and `Lift::stored_corners` (`crates/topo/src/pcurves/lift.rs:207-213`, `:601`) exist because "the moved one is a sum".
- **A second soundness gain** (likely). Under the pair, every read of the wall stays at the placed coordinates. Under the moved net, such reads happen past the knot rectangle, which is the open P1. The lever in `pcurves_rings` already reduces its point to the sheet (`sheet_v`, `crates/topo/src/pcurves_rings.rs:765`).

**2. Does the convention objection survive a typed pair? No.**

- Suppose `LiftedRow`'s fields are private, and its only image accessors apply the deck element: a point, a box over a sub-span, a coordinate line, Bézier pieces over a span, and a closed form. Then no reader can forget the offset, because it is never handed anything unmoved.
- Readers that must read the placed sheet (a read of the wall, a stored corner) take the stored row through a separately named accessor.
- My objection held only against a pair whose stored field is public. (Sure by construction; likely that the accessors below cover every reader.)

What each reader of `LiftedRow.pcurve` needs:

| Reader | What it needs |
|---|---|
| `pcurves_rings.rs:518,658,663` (`Outer`, `pick_reference`) | points, and a box over each sub-span (`Piece::bbox`, split by halving) |
| `chart_region.rs:2788` (`pcurve_entry`) | points; it refuses `Fitted` and `General` |
| clearance `lifted_rows` / `row_of` / `iso_of` (`clearance.rs:5038`) | points, a box at `Interval`, the coordinate line |
| `cover.rs:1790` (window steps) | span box, iso form, points, harmonic form (closed forms only) |
| `chord_join.rs:4006,4012` | two points, and the whole harmonic form (closed forms only) |
| the joint decision (`decision.rs:1926-1938`) | one point: evaluate the stored image, then move the point |
| `LiftedRow::entry_exit_points`, `coordinate_line`; `Lift::joint_point` / `exit_point` / `stored_corners` | points, and a held value moved by `Period::moved`, which makes `stored` unnecessary |
| `crates/mesh/src/memo.rs:819` | a key: the stored image's identity plus the deck element |
| **whole curve:** `spline_trim.rs:886` (`image_pieces`) | Bézier pieces, each control point moved in its own tracked arithmetic |
| **whole curve:** clearance `row_at_interval` → `injective::ChartCurve` | the curve at `Interval`, plus a shift; `ChartCurve` already holds a frame and a lap's deck element applied at read |
| **whole curve:** `props/quad_lane.rs:1823` | the net, subdivided; it refuses `Fitted` and accepts `General` today, and meets fits after the 9208 migration |
| `crates/mesh/src/trimmed.rs:3104` | refuses `Fitted` |

Only three readers need a whole curve. Each can take moved pieces or a (curve, shift) pair, and `ChartCurve` already takes the pair. Every other reader needs only points, boxes and lines.

**3. Closed-form rows: one rule at the readers' interface, for every row kind.** What the type holds inside is the unit's choice. (likely)

- Every reader reads a lifted row through accessors that apply the deck element.
- A closed form is a stated image and may be re-derived freely, so the type may hold it already moved or move it on request. A fit must be held as admitted; with no map on `Admits`, nothing else is possible.
- I rank this above "fits only" for three reasons:
  - Two paths in every reader (a moved image for stated rows, a pair for fits) brings back the forgettable convention, this time as a forgotten branch.
  - `stored_corners` and `stored` fold into the accessors.
  - The unpaid `f64` rounding from question 1 applies to every moved row: a harmonic's phase plus `kτ`, and an iso held value, which is exact only one step off a domain's end.
- The cost is about the same either way, because each reader matches on the row kind. Under one rule, the readers that only see analytic rows (`chord_join`, cover's torus arm, `injective`) also change.

**4. The remaining difference is the unit's build, not something Ev must rule on.**

- No design page describes how the lift is represented. I searched the crate READMEs, DESIGN.md and PCURVE-UNIFY for `LiftedRow` and for moved or lifted images.
- C4 already says the lifted copy "is the row together with a deck element".
- The number of holders follows from the representation: with no moved fit there is no reading holder, so two holders are enough.
- One DL5.3 sentence holds under either representation:

> Nothing maps one. A body keeps an admitted value as it was admitted, or derives it again through that door. On another sheet of a closed chart it is the row beside its deck element (C4); what a reader computes from it there, or at another scalar, is held in no `Admits` and is never stored. The door's entry returns the value already held, so no other code can make one.

- Ev rules on that sentence, because it binds future work. "No carry" is already agreed.

**What moved me.**
- The arithmetic in question 1: a moved `f64` net hides a rounding that no field records and no reader charges.
- Question 2: a typed pair removes my objection.
- What the tree already does: `injective::ChartCurve` moves a row by its deck element at read, with the shift enclosed, and `stored_corners` exists because a moved value is a sum.

**Is the other report's latest argument answered?** No. I accept it, with three amendments:
- typed accessors, so the stored row cannot be read as if it were moved;
- one rule at the interface for every row kind;
- each accessor pays the shift's rounding.

## For Ev

**Recommendation (CHANGED from round 3): nothing ever makes a moved fit.** (likely)
- A loop that crosses a closed wall's seam is read as each stored row, exactly as admitted, beside its whole number of periods.
- Readers see the row only through accessors that apply that number to whatever they read: a point, a box, a line or a piece.
- There is no carry (unchanged). Both designers now hold this representation.

Terms:
- *Row*: an edge's curve, drawn in a face's parameter plane and stored on the half-edge.
- *Fit*: a row the fitted lane drew and its check admitted.
- *Wall*: a spline surface. It *closes* where its two ends meet, like a tube's seam.
- *Sheet*: one copy of a closed wall's parameter plane. The *deck element* is how many whole periods along that copy is.
- *Knot rectangle*: the wall's own parameter range.

**Why, from the arithmetic (NEW).**
- Today the lift adds `k` periods to every control point at `f64`. That rounds by a tiny amount per point, and nothing records it.
- The fit's band was decided for the stored net, not the moved one, and readers treat the moved numbers as exact.
- Normally the error is about 1e-7 of the band and harmless. But the number of periods is uncapped by design, and at around a million periods it exceeds the band at the 1e-12 tolerance.
- A reader that applies the shift itself pays the rounding in its own tracked arithmetic. One part of the code already reads rows this way.
- It also keeps every read of the wall at the stored coordinates, inside the knot rectangle, so those reads do not land on the open P1 issue. (likely)

**Why my objection falls (CHANGED).** I had argued that asking readers to apply the offset is a convention they can forget. If the stored row is private and handed out only through accessors that apply the offset, readers never get an unmoved value to forget it on.

**One rule for every row (NEW).**
- After a lift, every kind of row is read the same way, not only fits; otherwise every reader carries two paths and can miss one.
- Closed-form rows may still be held already moved inside the type, since stated geometry may be re-derived freely. That is the build's choice. (likely)

**Typing (CHANGED: two holders, not three).** `Pcurve` takes a type parameter for what its fitted arm holds:
- a row holds the admitted fit;
- a stated image has no fitted arm. Stated images are descriptions, shared rows, and everything the chart maps take or return.

With no moved fit there is no third, "reading" holder. Clearance's read at `Interval` opens the fit and encloses the bare net locally. (likely)

**What you are asked to rule on.**
- How the lift is represented, and how many holders there are, is the build's decision. No design page describes either, and C4 already says "the row together with a deck element".
- What binds future work is one DL5.3 sentence, written to hold under any representation. Insert it after "Only the door that admits a proposal makes one":

> Nothing maps one. A body keeps an admitted value as it was admitted, or derives it again through that door. On another sheet of a closed chart it is the row beside its deck element (C4); what a reader computes from it there, or at another scalar, is held in no `Admits` and is never stored. The door's entry returns the value already held, so no other code can make one.

C4 and DL5.2 need no change.

**Unchanged from round 3 (both designers agree):**
- no carry;
- `admit` becomes private, and the door's entry returns the held form;
- motion, split and carrying a row clone the fit, and the fit is redone where the edge's curve or the wall moved;
- a stretched line is fitted again;
- at another scalar, the target fits its own;
- a crossing to a reading happens only at a target scalar that certifies.

**Confidence:**
- The stored row with its deck element, read through accessors: likely.
- The band does not cover the shift's rounding: sure on the code; the size estimate is likely.
- One rule for every row kind: likely.
- Two holders: likely.
- Apart from the sentence, this is the build's decision: likely.

## For the orchestrator

**What changed from round 3:**
- the lift is now the typed pair, where before it was a moved image typed as a reading;
- three holders became two;
- the DL5.3 sentence now holds under either representation;
- new: the rounding finding, one rule for every row kind, and the reader table.

Everything in the For Ev "unchanged" list stands.

**For the unit:**
- `LiftedRow`'s fields become private. Its accessors:
  - `point(t)` and `entry_exit_points`;
  - `chart_box(s0, s1)`, rounded outward or enclosed;
  - `coordinate_line`, through `Period::moved`, which absorbs `stored_corners`;
  - `pieces(span)`, moved in tracked arithmetic, for `spline_trim`;
  - a moved closed form, for `chord_join`, cover and `injective`;
  - `stored()`, named, for reads of the wall.
- `injective::ChartCurve` takes the deck element beside the curve, as it already does for a lap.
- `quad_lane` and the trimmed mesher must be decided in the migration's re-sort of readers, because once door-built `General` rows become `Fitted` they will meet fits.
- For a fitted row, `row_at_interval` gets "this is a fit" back from the row's scalar crossing. Clearance then opens the fit and crosses the bare net to `Interval`, and `ChartCurve` holds either a stated image or a net, in a local enum.
- `Pcurve::shift_branch` / `shift_branch_v` / `shift_along` and `Deck::apply` lose their production callers. The joint decision evaluates the stored image and moves the point.

**Candidate issue (not filed; I am read-only).** At `f64`, `Deck::apply` rounds every lifted row's numbers (`c + k·L`, `phase + kτ`), and readers take those numbers as exact (`spline_trim::bezier_pieces` uses `Tracked::exact`). `k` is uncapped (DR-263). This exists today, independently of fits.

**P1.** Under the pair, reads of the wall stay at the placed coordinates. Whether quadrature evaluates the wall over a lifted region past the knot rectangle remains the P1's own question.

**Still to file or fold in:**
- `map_isometry`'s `UNSTRETCHED` refusal of fitted line rows;
- `admit` is public;
- `restated` checks a fit again where its support moved.

**Not checked:**
- the accessor set against test-only readers (the test `Deck::apply` sites in `quad_lane` and `replace_face`);
- whether a fit with a nonzero deck element ever occurs;
- I ran nothing.

**Housekeeping.** Read-only; nothing committed or pushed. A copy of this report is at `~/.local/share/cad-work/scalar-fork-map-designer-a/round4.md`.
