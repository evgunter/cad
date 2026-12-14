# Designer A: round 3, as delivered (2026-12-14, about 01:37Z)

Shown report B's round 2 by label (`~/.local/share/cad-work/scalar-fork-map-round3/report-B.md`), and asked what a value in `Admits` asserts, whether a lifted copy is a new value, and whether the open seam P1 changes what is sound today. Harness usage for the round (the task notification): 200,426 tokens, 30 tool uses, 410 s.

## Round 3: the question beneath

**1. What a value held in `T::Admits` asserts.**
- **Answer:** it asserts what its check checked, of exactly that value. The two readings you offered are not rivals: the second is the claim's content and the first is its only warrant.
- **The text says so** (sure). DL5.2 (`crates/geom-core/README.md:201-211`) says a proposal is `f64` "until one door admits it: the candidate and its check go in, the door enters the candidate in `T` and runs the check there (… for a fitted image, the certificate that the wall composed with it stays within the band of the carrier) … A caller cannot have the `T` without its check, so what the value claims is what was checked: … this curve serves".
  - Ev wrote that sentence in on `[ev]` PR 7176 (`770c937191b`, 2026-11-20; fork log row 293). The reading agreed there: "the check is what makes the value valid"; "the check certifies what is returned".
- **The content is the second reading:** the net together with the bound its check returned, which readers carry as their allowance.
  - DL5.2 `:231`: "Nothing is decided from an admitted proposal beyond what its check bounded."
  - `crates/geom-core/src/solved.rs:77-81`: `admit_net` "hands back the net with what that check bounded".
- **The warrant is the first reading:** the check ran on that value, at `T`. A net whose allowance is argued rather than checked (for example by periodicity, from another net's check) would claim what no check checked. The text describes no such value. (likely)
- **The `[ev]` PR 8100 history** (`0b074a8afb9`, fork log row 476) does not widen this.
  - It put proposals in `Real::Admits` for a provenance reason: a dual never runs the check, so it holds none.
  - Ev's remark there was about separate types that do or do not bundle the record.
  - Nothing there lets `Admits` carry an inferred allowance.
- **What the code's readers rely on.**
  - At this head nothing outside geom-core reads `Real::Admits` or `Real::admitted`. `Fitted` still holds `Arc<NurbsCurve2<T>>`; the migration is the unit.
  - Today's readers of a fitted or general row use only the net, as a chart curve, and the band (`spline_trim::image_pieces`, `injective`, clearance).
  - So the readers alone could not tell the two readings apart. The ratified text can, and in it the check is what licenses the allowance. Letting the content stand without the check would be a change to DL5.2, which is Ev's call.

**2. Is a lifted copy a new value?**
- **Answer:** in C4, no. In the code, yes: `Deck::apply` makes it.
- **C4's history decides what C4 means** (sure). The `[ev]` PR 5142 commit (`219345057f6`; Ev ratified it 2026-10-15, fork log row 145) *replaced* one sentence with another:
  - removed: "A row certifies modulo the chart's deck: a whole-period renaming of a certified image is the same row and certifies, read as a renaming, never decided";
  - added: "A row is its placed image: a lifted copy is the row together with a deck element and is never certified again."
  - The removed sentence is the carry's premise.
  - DR-307 (unit B2b) then made check 4 refuse a lifted copy on every analytic lane.
- **So C4 describes the second candidate:** the placed row, with an integer beside it. What is certified is the placed row; the lifted copy has no standing of its own.
- **The code stores the first candidate.** `LiftedRow` (`crates/topo/src/pcurves/lift.rs:193`) holds:
  - `lift: Deck`;
  - `pcurve`, "the image moved by `lift`", made by `Deck::apply` (`crates/topo/src/joint.rs:159`) through `shift_branch` and `map_chart`;
  - `stored`, which keeps only the stored image's coordinate line.
  - The unmoved row is not held.
- **The readers of the moved image:**
  - `pcurves_rings.rs:518,658,663`; `chart_region.rs:2788`; `chord_join.rs:4006`;
  - `spline_trim.rs:886`, which takes Bézier pieces of the moved image;
  - `cover.rs:1790` and `crates/mesh/src/memo.rs:819`, which keep moved images in maps;
  - clearance's `lifted_rows`, which feeds `row_of`, `row_at_interval` and `iso_of` (`clearance.rs:5038`);
  - `props/quad_lane.rs:1823` and `crates/mesh/src/trimmed.rs:3104`. Both refuse `Fitted` today but accept `General`, and the 9208 migration turns door-built `General` rows into `Fitted`;
  - `LiftedRow::entry_exit_points` and `LiftedRow::coordinate_line`;
  - the joint decision (`crates/topo/src/pcurves/decision.rs:1926-1938`), which moves a sheet and reads one point.
- **If each reader applied the integer itself,** lifts would need neither a carry nor a reading. But:
  - all of the readers above would change, for every row kind, since they all read the moved image today;
  - the offset would become a convention each reader must remember, and forgetting it silently reads the wrong sheet.
  - Keeping the moved image, typed as a reading of C4's pair, changes the same readers in type only. So the pair is what C4 means, and a reading is how the code should carry it. (likely)

**3. The open P1 changes what is sound today.**
- **A moved net held in `Admits` is not sound today.** It would claim the check's bound at the moved coordinates. There the kernel's composite reads the boundary cell's extension (`crates/geom-core/src/spline/compose/tensor.rs:115`), so the check as coded would not give that result.
  - On a curved closed wall it likely refuses. On a flat one it certifies against the extension. The P3 says "Nothing pins which."
  - So the carried value would claim what no check checked, and what the coded check would not reproduce. At best it becomes sound once the P1 lands.
- **A reading is sound today.** It claims nothing: readers take the placed row's band and read the moved net in chart space. It is exactly as sound as the placed row's own admission.
- **That admission has its own P1 hole** (B's point; I share it).
  - The mint can state a row that crosses the seam and runs a period past the domain.
  - It is admitted with the closed channel exempt, so the part past the rectangle was read on the extension.
  - This is independent of lifts and of this fork.
- **Not established:** which readers evaluate the wall at lifted coordinates, for example quadrature or the mesher over a region a lifted loop bounds.

**What moved me.**
- C4's diff. In round 2 I cited C4's words for the carry without reading its history. The sentence was written to retire the carry's premise, and Ev ratified that retirement.
- With DL5.2's "cannot have the `T` without its check", the carry has no footing.

**Is the other report's latest argument answered?**
- It needs no answer: I agree with it.
- B also added that a crossing to a reading needs a target scalar that certifies, since a reading at a dual would carry zero tangents, which DL5.3 forbids. That refines (i), and I take it.

## For Ev

**Recommendation (CHANGED from round 2, back to round 1): nothing maps an admitted fit, and there is no carry.** (likely)
- A body keeps a fit as it was admitted (a clone), or fits it again through the fitted lane's door.
- Anything computed from a fit is a *reading*. A reading is held in no `Admits` and never stored, and it is typed so that readers still see it is a fit.
- That includes a fit moved to another sheet of a closed wall, and a fit read at `Interval`.
- Both designers now hold this.

Terms:
- *Row*: an edge's curve drawn in a face's parameter plane, stored on the half-edge.
- *Fit*: a row the fitted lane drew (a NURBS net) and its check admitted. Per your 9208 ruling it is held in `T::Admits`.
- *Wall*: a spline surface. It is *closed* in `u` or `v` where its two ends meet, like a lofted tube's seam.
- *Sheet*: one copy of a closed wall's parameter plane, a whole number of periods along. The *deck element* is that number.
- *Lift*: how a loop that crosses the seam is read. The rows after the crossing are moved onto the next sheet.
- *Knot rectangle*: the parameter range the wall's net is defined on.

**What an admitted fit asserts (NEW).**
- It asserts what its check checked, of exactly that net: the wall, read along the net, stays within the band of the edge's curve. Readers may use that band as their allowance.
- DL5.2 gives that claim one warrant: "A caller cannot have the `T` without its check, so what the value claims is what was checked" (your PR 7176).
- A net whose allowance is argued rather than checked is not such a value. (sure on the text; likely on the reading)

**Why no carry (CHANGED).**
- In round 2 I recommended carrying the admission across a whole-period move, citing C4. C4's history says the opposite.
- On PR 5142 you replaced "a whole-period renaming of a certified image is the same row and certifies" with "a row is its placed image: a lifted copy is the row together with a deck element and is never certified again". The carry's premise is the sentence you retired. (sure on the history; likely that it settles this)
- A second reason applies today: an open P1 issue. Past the knot rectangle, the kernel reads the wall's last cell extended, not the wall a period back.
  - So the fitted check, run on a moved net, would not give the result a carry claims.
  - It likely refuses on a curved tube, and passes against the extension on a flat-sided one. (likely)

**How the lift holds a moved fit (NEW).**
- C4 means the placed row plus an integer.
- The code holds the moved image beside that integer, and about ten readers use the moved image.
- Rewriting each reader to apply the integer itself would make the offset a convention every reader must remember.
- Instead, keep the moved image and type it as a reading. (likely)

**How a reading is typed: option (i), a type parameter (CHANGED from round 2's (ii), back to round 1).**
- `Pcurve` takes, as a type parameter, what its fitted arm holds:
  - a row holds the fit in `Admits`;
  - a description holds no fit;
  - a reading holds the bare net.
- Storing a reading as a row then does not compile.
- Option (ii), one type with typed refusals, would need a second holder inside the lift that every reader unpacks. I took (ii) in round 2 only because the carry removed that need.
- With the other designer's refinement, crossing to another scalar works like this:
  - an image that holds no fit crosses at every scalar;
  - a fit crosses to a reading only at a scalar that certifies, such as clearance's `Interval`;
  - copy-out answers "a fit: derive it here".
- (likely)

**Every other operation (unchanged from round 1; both designers agree):**
- `CertifiedEnclosure::admit` becomes private, and `admit_net` returns the held form.
- Rigid motion, edge split, and carrying a row onto a rebuilt face clone the fit.
  - Split checks each child again over its own sub-span.
  - Where the edge's curve or the wall moved, the fit is fitted again.
- A stretched line is fitted again. Today it refuses as `Corrupt`.
- Chart reflections, the sphere twin and the cone offset: no fit lives on those charts, so they are excluded by type.
- The sheet move and the `Interval` read produce readings.
- Copy-out: the target fits its own; a dual target gets none.

**Worked example.** A lofted tube is cut by a slanted plane, and the cut's loop crosses the seam.
- The body stores each fit as admitted, with its deck element.
- The lift hands readers the fit moved one period, as a reading. Its arm says it is a fit, so the trim reader takes the band.
- Storing that reading does not compile, and nothing checks it again, as C4 says.

**Ratified text.** In DL5.3, after "Only the door that admits a proposal makes one", add:

> Nothing maps one. A body keeps an admitted value as it was admitted, or derives it again through that door. What is computed from one, on another sheet of its chart (C4's lifted copy) or at another scalar, is a reading of it: it is held in no `Admits` and is never stored. The door's entry returns the value already held, so no other code can make one.

This binds future work, so it needs your sign-off. C4 and DL5.2 need no change.

**Confidence:**
- No carry, and moved or crossed fits are readings: likely. This now rests on C4's history and on DL5.2, not on the knot rectangle.
- (i) over (ii): likely.
- Fit again where the inputs moved: likely.

## For the orchestrator

**What changed from round 2:**
- the carry is withdrawn;
- the typing fork moved from (ii) back to (i);
- the DL5.3 text is back to round 1's, now citing C4 for lifts;
- new this round: what `Admits` asserts, C4's history, the lift as a pair, and the P1 as it stands today.

Unchanged: `admit` made private, clones, fitting again, and the stretched-line defect.

**My round-2 reading of C4 was wrong.** I read its words without its diff. If any of round 2 went to Ev, correct it. The two reports now hold one final state; what remains between them is wording.

**For the unit under (i):**
- Take B's list:
  - `LiftedRow.pcurve`, `ChartImage`'s image arms and `derived_pcurve_of` become readings;
  - `PcurveCache.pcurve` is the row holder;
  - the description types take the description holder;
  - the checks read the net, not a `&Pcurve`.
- Add from question 2: the maps of moved images in `cover` and in mesh `memo` become maps of readings.
- `quad_lane` and the trimmed mesher accept `General` and refuse `Fitted`. The migration's re-sort of readers must decide them.

**Terminology clash.** DL5.2's table uses "lifted copy" for `f64` data entered at `T`; C4 uses it for a row moved to another sheet. That is why the proposed DL5.3 sentence says "C4's lifted copy".

**Not checked:**
- which readers evaluate the wall at lifted coordinates (quadrature, the mesher);
- whether a fit with a nonzero deck element is reachable;
- I ran nothing.

**Still to file or fold in:**
- `map_isometry` refuses a stretched line's fitted row as `Corrupt` (`UNSTRETCHED`);
- `admit` is public;
- `restated` checks a fit again where its support moved, instead of fitting again.

**Housekeeping.** I committed and pushed nothing. My only file is a copy of this report in my scratch directory: `~/.local/share/cad-work/scalar-fork-map-designer-a/round3.md`. I stopped one background `git log` search I had started.
