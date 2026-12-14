# Designer A: round 5, as delivered (2026-12-14, about 01:50Z)

Shown report B's round 4 by label (`~/.local/share/cad-work/scalar-fork-map-round5/report-B.md`), with the same four questions. Harness usage for the round (the task notification): 299,252 tokens, 11 tool uses, 186 s.

## Round 5: answers to the coordinator

**1. The facts the two reader tables disagree on.**
- I read the calls each reader makes on the moved image. The other report read what each reader holds: the field's type, and the maps it is kept in.
- By the calls, the four readers in dispute need only points, boxes, lines, and views of closed forms. None of them does a whole-curve operation on a fit. (sure, by reading)

- **`pcurves_rings`** (`Outer::of`, `Piece::Image`, `reference_point`):
  - It never meets a fit. Its doc calls it "an analytic face's outer loop as the ring rule reads it"; spline faces go to `spline_trim` instead (`crates/topo/src/pcurves_rings.rs:435-437`, `surface.spline_chart().is_none()`).
  - `Piece::Image` holds `&Pcurve`, but makes only these calls on it:
    - `chart_box(s0, s1)` (`:558`, `Piece::bbox`, through `ChainPiece::boxed`);
    - `eval` (`:602`, `ends`);
    - a split of the span parameter, which makes no call on the image (`:614`, `halves`).
  - `ray_parity_as` reaches the image only through those three (`chain_parity.rs:111`).
  - `reference_point` → `pick_reference` calls `eval` only (`:532`).
  - So it needs points, and boxes over sub-spans.
- **`chart_region::pcurve_entry`** (`crates/topo/src/chart_region.rs:2696`):
  - It returns one point, the entry, which goes into a polygon.
  - Iso rows give the lift's joint point, or `eval`.
  - A harmonic row gives that point from `coordinate_line()` or its channel coefficients.
  - `Fitted` and `General` are refused (`:2731`, `:2736`).
  - So it needs one point, and refuses a fit.
- **`cover.rs`'s map** (`:1787-1790`):
  - It holds moved images for one pass.
  - The window step (`PeriodicChartWindow::step`, `:1450-1470`) calls only `closed_form_span_box`, `harmonic_form`, `iso_line_form`, `iso_arc_segment` and `eval` (`:1849-1857`).
  - A net has no closed-form span box, so a fit abandons the window ("any other image … abandons it").
  - So it needs boxes, points and closed-form views, and refuses a fit.
- **mesh `memo.rs`** (`:815-820`):
  - It clones the moved images into a map and writes each whole image into the memo key (`w.pcurve(p)`, `:947-952`).
  - That is a whole-image read, but only as an identity. The pair (the stored image's bytes plus the deck element) identifies the same thing.
  - The lane it keys is the trimmed mesher, which refuses `Fitted` (`crates/mesh/src/trimmed.rs:3104`).
- **Whole-curve readers that can meet a fit on a spline wall: three.**
  - `spline_trim::image_pieces`: the net's Bézier pieces.
  - clearance's `row_at_interval` → `injective::ChartCurve`: the curve at `Interval`.
  - `props/quad_lane`: subdivides a `General` net today, and meets fits after the 9208 migration.
- **Every other reader** needs a point, a box, a line, a closed form handed on (`chord_join`, `cover`), or an identity (`memo`). The other report's "most readers need a whole moved curve" is not what the calls show.

**2. Can each representation pay the shift's rounding? Yes, both can.** (likely; the bound is standard)
- **Under the moved image, no pre-shift values are needed.**
  - The moved coordinate is `c' = fl(c + fl(k·L̂))`, where `L̂ = fl(hi − lo)`.
  - Its distance from the exact `c + k(hi − lo)` is at most `u·(|c'| + 2|k|·|L̂|)`, with `u = 2⁻⁵³`, because rounding to nearest gives `|fl(x) − x| ≤ u·|fl(x)|`.
  - Every term is available to a reader holding the reading, its `lift` field and the chart's period. The chart's stretch converts it to metres.
  - `spline_trim`'s iso arm already charges this way, from a value's magnitude (`rounding_charge(r.value.abs() + scale)`). Its net arm would add one charge per control point wherever `lift` is not the identity.
- **Under the pair, the accessors pay,** through tracked arithmetic or by rounding boxes outward.
- **Neither is unable to pay.** My round-4 claim that a moved net hides its rounding beyond any reader's reach was wrong: `lift` beside the reading is enough to bound it.

**3. One sentence we can both sign.**
- **"Never stored in a body":** I take it. `cover` and `memo` hold readings in maps for one pass, and DL5.2 uses "stored" for what a body stores.
- **"Its allowance is the stored value's" is wrong as written at `f64`.**
  - By the arithmetic in 2, a moved net lies up to `u·(|c'| + 2|k|L)` times the stretch from what the band bounds, so the clause needs the computation's rounding beside it.
  - At `Interval` that rounding is zero, because the computation is enclosed.
  - DL5.2 already says a rounding pad is carried as an allowance term.
- **The text I would put to Ev,** in DL5.3, after "Only the door that admits a proposal makes one":

> Nothing maps one. A body keeps an admitted value as it was admitted, or derives it again through that door. On another sheet of its chart it is read beside its deck element (C4), and at another scalar only where that scalar certifies; what a reader computes from it there is held in no `Admits` and is never stored in a body, and takes the stored value's band as its allowance, with the rounding of that computation beside it. The door's entry returns the value already held, so no other code makes one.

- **It holds under both representations.** A moved net with `lift` beside it is "read beside its deck element", and so is a stored row behind accessors. "What a reader computes" covers a moved net, a moved point and a moved box alike.

**4. My recommendation for the unit's build: the moved image as a reading, with three holders.** This is the other report's round-4 representation. (likely)
- **My round-4 case for the pair rested on two points, and both are gone.**
  - I said the moved net's rounding could not be paid; question 2 shows it can, from `lift`.
  - The convention objection fell away under a typed pair. That made the pair possible, not better.
- **What is left is cost.**
  - Under the pair, every reader of `LiftedRow.pcurve` is rewritten to use accessors: about 12 production sites, for every row kind. The three whole-curve readers also need new paths for moved pieces or a (curve, shift) pair.
  - Under the moved image, readers change their type only.
  - The other report's reason (most readers need a whole curve) is wrong on the facts, but its conclusion holds on cost.
- **The pair's other gain is available here too.** The pair keeps every read of the wall at stored coordinates. Under the moved image, a reader that must read the wall reduces its point by `lift`, as `pcurves_rings`' `sheet_v` already does (`pcurves_rings.rs:745`).
- **We no longer differ.** The choice is reversible: it lives in topo's `LiftedRow` and the holder parameter, with no stored data and no design page.
- **One reading would reopen it.** If a reader of a lifted row evaluates the wall at lifted coordinates without reducing them, on a closed spline wall with a nonzero deck element, that reader must reduce by `lift`, or the unit moves to the pair. The candidates are `props/quad_lane`'s trimmed engine and the mesher's `General` path.

**What moved me.**
- The other report's round-4 arithmetic, together with your question 2. Followed through, the bound shows a reader can pay from `lift`, so my round-4 "nobody can see it" was wrong.
- The other report's representation argument was right on cost, though its reader table was not right on the calls.

**Is the other report's latest argument answered?**
- On the facts, yes: the four disputed readers call only point, box, line and closed-form methods, and three of them never meet a fit.
- On the recommendation, I agree with it.
- On its sentence, I add one correction: the rounding clause beside "its allowance is the stored value's".

## For Ev

**What you are asked to rule on: one sentence in DL5.3.** It goes after "Only the door that admits a proposal makes one". It binds future work, so it needs your sign-off. C4 and DL5.2 need no change.

> Nothing maps one. A body keeps an admitted value as it was admitted, or derives it again through that door. On another sheet of its chart it is read beside its deck element (C4), and at another scalar only where that scalar certifies; what a reader computes from it there is held in no `Admits` and is never stored in a body, and takes the stored value's band as its allowance, with the rounding of that computation beside it. The door's entry returns the value already held, so no other code makes one.

Both designers agree on everything else, and the remaining build choices are the unit's.

**Terms:**
- *Admitted value*: a number or curve the kernel proposed and one check accepted, held in `T::Admits`.
- *Fit*: such a curve, an edge drawn in a spline wall's parameter plane.
- *Sheet*: one copy of a closed wall's parameter plane, a whole number of periods along. The *deck element* is that number.
- *Reading*: a value a reader computes from an admitted one.
- *Band*: the bound the check decided against.

**What the sentence settles:**
- **No map and no carry** (likely). A fit is kept as admitted, or fitted again.
  - Your PR 5142 retired "a whole-period renaming of a certified image is the same row and certifies".
  - DL5.2 says a caller "cannot have the `T` without its check".
- **A move to another sheet, or a crossing to another scalar, gives a reading** (likely). A reading claims nothing of its own and is never stored in a body. A crossing goes only to a scalar that certifies, because a reading at a dual would carry made-up zero tangents.
- **A reading's allowance is the band plus the rounding of the computation that made it** (CHANGED from both designers' earlier drafts; sure on the arithmetic, likely on the size).
  - At `f64`, moving a net `k` periods rounds each control point by up to about 1e-16 of its size.
  - That is normally negligible, but the period count is uncapped by design.
- **`CertifiedEnclosure::admit` becomes private** (likely). The door's entry returns the fit already held.

**The unit's build, not yours** (both designers agree; reversible):
- The loop lift hands readers the moved curve, typed as a reading, with its deck element beside it.
- `Pcurve` takes a type parameter with three holders: a row (the admitted fit), a description (no fit), and a reading (the bare net).

**Confidence:** the sentence, likely. That nothing else needs your ruling, likely.

## For the orchestrator

**What changed from round 4:**
- The representation is back to the moved image as a reading, with three holders, matching the other report.
- I withdraw my round-4 claim that the moved net's rounding cannot be paid.
- The sentence takes "never stored in a body" and adds the rounding clause.

**The settled reader facts, for the unit's reader re-sort** (by the calls, not by what is held):
- points and boxes: `pcurves_rings` (analytic faces only);
- one point, fit refused: `chart_region::pcurve_entry`;
- boxes, points and closed-form views, fit refused: `cover`;
- identity bytes, for a lane that refuses fits: mesh `memo`;
- whole curve: `spline_trim` (pieces); clearance `row_at_interval` → `injective::ChartCurve`; `props/quad_lane` (after the migration).

**For the unit:**
- In the net arm of `spline_trim::image_pieces`, at `f64`, charge `u·(|c'| + 2|k|·|L̂|)` per control point wherever the row's `lift` is not the identity. This also closes the existing gap for `General` rows. Not filed, since this lane is read-only.
- Keep `LiftedRow.lift` beside the reading.
- The maps in `cover` and `memo` hold readings.
- Under three holders, clearance's crossing of a fit to `Interval` opens the fit and crosses the bare net to a reading at a scalar that certifies.

**What would reopen the representation:** whether `props/quad_lane`'s trimmed engine, or the mesher's `General` path, evaluates the wall at lifted coordinates without reducing by `lift`, on a closed spline wall with a nonzero deck element. Not checked.

**Still to file or fold in (unchanged):**
- `map_isometry`'s `UNSTRETCHED` refusal of fitted line rows;
- `restated` checks a fit again where its support moved, instead of fitting it again;
- the P1's own hole: a stored fit that crosses the seam is admitted against the extension;
- the name clash between `real::Unadmitted` and `solved::Unadmitted`.

**Housekeeping:** read-only; nothing committed or pushed. My only scratch file is this report, at `~/.local/share/cad-work/scalar-fork-map-designer-a/round5.md`.
