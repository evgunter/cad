# Designer B: round 4, as delivered (2026-12-14, about 01:45Z)

Shown report A's round 3 by label (`~/.local/share/cad-work/scalar-fork-map-round4/report-A.md`), and asked whether a moved `f64` net is a sound reading, whether the convention objection survives a typed pair, whether closed-form rows stop being moved, and whether the difference needs Ev. Harness usage, cumulative: 303,328 tokens (round 4 alone about 20,766 tokens, 3 tool uses, 108 s).

## For Ev

**Recommendation (CHANGED from round 3): I withdraw "nothing makes a moved net". The lift keeps handing readers the moved image, typed as a reading, as the other report has it. The two reports now hold one final state.** (likely)

- No carry. A body keeps a fit as admitted, or fits it again through its door.
- What a reader is handed on another sheet of a closed wall, or at `Interval`, is a *reading*: the bare net, in no `Admits`, never stored in a body, with its arm still saying "fit".
- `Pcurve` takes a type parameter with three holders: a row (the admitted fit), a description (no fit), a reading (the bare net).

Terms: a *row* is the chart image stored on a half-edge. A *fit* is a row the fitted lane drew and its check admitted. A *wall* is a spline surface; a *sheet* is one copy of a closed wall's chart, a whole number of periods along, and the *deck element* is that number. The *lift* is how a loop that crosses a seam is read.

**What changed from round 3.**
- **(a) The lift:** from "the stored row beside its integer, applied by each reader" to "the moved image, as a reading".
- **(b) Typing:** from two holders to three.
- **(c) DL5.3:** one sentence that holds under either representation, below.
- **Unchanged:** no carry; `admit` private; clone or fit again; the target fits its own at another scalar; a crossing to a reading only at a certifying target.

**1. Is a moved `f64` net a sound reading? Not to the last bit, and that does not separate the two designs.**
- **The arithmetic.** For a net, the move is `x + k·length` on each control coordinate (`Pcurve::shift_along` → `translate` → `Period::times`). At `f64` each sum rounds by up to half a unit in the last place of the result. On a unit domain moved one period that is about 1e-16 in the chart, times the wall's stretch in metres.
- **The band does not cover it by any stated term.** The check bounded the stored net. Nothing adds the move's rounding to that bound. (sure, by reading `fitted_lane` and `hull_limb`)
- **At `Interval` the question does not arise.** The sum encloses, so the moved net contains the exact one.
- **Who pays at `f64`: the reader, and only a reader that tracks rounding at all.** `f64` is the kernel's inexact scalar. One reader does track: `spline_trim`. It charges an iso row's two ends for exactly this (`rounding_charge`, in `image_pieces`). Its net arm reads the control points as exact, so the move's rounding on a net goes uncharged today, for `General` rows as well. That is a small existing gap, of the size above.
- **The pair does not cure it.** A reader that needs the whole moved curve has to add `k·length` somewhere. The rounding only moves from the lift into the reader. What a reader needs in order to pay is to know that a move happened and by how much. The lifted row already carries that: its `lift` field. (likely)

**2. Does the "forgotten convention" objection survive a typed pair? No. But the typed pair then turns into the other report's reading.**
- If the lift handed out the stored row only through accessors that apply the integer, a reader could not forget it.
- What each reader actually needs, as read in the code:

| Reader | Needs |
|---|---|
| `spline_trim` (trim chain) | The whole curve for a net (its Bézier pieces); two end points for an iso row. |
| `pcurves_rings` (`Outer::of`) | The whole image, held as a piece of a closed chain. |
| `pcurves_rings` (`reference_point`) | The whole image, sampled. |
| `chart_region` (`pcurve_entry`) | The whole image. |
| `cover.rs`, the window's steps | The whole image, kept in a map by half-edge. |
| mesh `memo.rs` | The whole image, kept in a map and folded into a cache key. |
| clearance (`row_of`) | The image's box and which axes it is monotone in. |
| `chord_join` (`RunImage`) | Two points, and the whole image when it is harmonic. |
| The joint decision; the lift's own joint points | One point. |

- Most need a whole moved curve, for every kind of row. An accessor that serves them returns a moved curve. That is the reading, made on request instead of once.
- So the difference left was only when the moved net is made. Making it once in the lift is simpler, and it is what the two maps need. (likely)

**3. Do closed-form rows stop being moved too? No. Ranked:**
1. **Every row is handed over moved; a fit's moved image is a reading.** Closed-form rows are stated data, so moving them is a restatement, not a proposal. The readers stay as they are.
2. **No row is moved; every reader goes through accessors.** One rule, and it would retire the lift's `stored` field. But it re-wraps most of `Pcurve`'s reading surface, and still makes moved curves.
3. **Only fits are unmoved.** One field would mean two things. Worst.
- My round-3 evidence was narrower than I made it. `stored` exists for one case: an iso line held at the end of a closed domain. It does not show that moved images in general are second-best.

**4. Does the remaining difference need your ruling? No.**
- How the lift holds a fit is the unit's build. Both representations satisfy one sentence.
- **DL5.3, after "Only the door that admits a proposal makes one":**

> Nothing maps one. A body keeps an admitted value as it was admitted, or derives it again through that door. What a reader computes from one, on another sheet of its chart (C4's lifted copy) or at a certifying scalar, is held in no `Admits` and is never stored in a body; its allowance is the stored value's. The door's entry returns the value already held, so no other code makes one.

- This is the other report's sentence with two changes. "Never stored" becomes "never stored in a body", because `cover` and the mesher's memo keep readings in maps for the length of a pass. And it says whose allowance a reading has.
- That sentence is what needs your sign-off. C4 and DL5.2 need no change.

**What moved me.**
- The readers. I had not opened `pcurves_rings`, `chart_region`, `cover` or `memo` before recommending the pair. They hold whole images.
- The arithmetic in 1. I had counted the pair's exactness as an advantage. It is not one for any reader that needs the moved curve.
- C4's history, from the other report: your PR 5142 retired "a whole-period renaming … is the same row and certifies". It agrees with where both reports already were on the carry.

**Is the other report's latest argument answered?** It needs none. I agree with it. I add two things:
- the rounding note in 1;
- "never stored in a body" in place of "never stored".

**Worked example.** A lofted tube cut by a slanted plane; the loop crosses the seam.
- The body stores each fit as admitted, with its deck element.
- The lift hands the trim reader the fit moved one period, as a reading with the deck element beside it.
- The reader takes the stored row's band as its allowance. At `f64` it charges the move's rounding, as it already does for an iso row's ends.
- Storing the reading as a row does not compile. Nothing checks it again.

**Confidence.**
- No carry; moved or crossed fits are readings: likely.
- The band does not cover the move's rounding at `f64`: sure on the arithmetic. That it matters only to readers that track rounding: likely.
- Three holders: likely.
- The sentence holds under both representations: likely.

## For the orchestrator

**Where round 3 was wrong.** I recommended the pair from `LiftedRow`'s fields and `spline_trim` alone, and left "which readers change" as a list of file names. Read, most of them take `&Pcurve` whole.

**Evidence, by name.**
- `crates/geom-brep/src/pcurve_cache.rs`: `shift_along`. Iso arms move the held value by `Period::moved`; every other arm goes through `translate(period.times(k), …)`.
- `crates/geom-core/src/period.rs`: `Period::moved` is exact at a domain end for `k = ±1`, and `x + times(k)` otherwise. `times` is `T::integer(k) * length()`.
- `crates/topo/src/spline_trim.rs`: `image_pieces`. The iso arm charges `rounding_charge(r.value.abs() + scale)` where `tracks::<T>()` holds. The net arm calls `bezier_pieces(&image.value_view(), …)` with no charge on control points. `tracks` is `T::WITNESS == Witness::Inexact`.
- `crates/topo/src/pcurves_rings.rs`: `Outer::of` builds `Piece::Image { pcurve: &row.pcurve, span }`; `reference_point` passes `&row.pcurve`.
- `crates/topo/src/chart_region.rs`: `pcurve_entry(image, …)` with `image = &lift.rows()[row].pcurve`.
- `crates/topo/src/cover.rs`: a `SecondaryMap<HalfEdgeKey, Pcurve<T>>` of `row.pcurve`. Its comment says the window's allowance bounds the stored rows' images, which is the allowance clause in the sentence above.
- `crates/mesh/src/memo.rs`: a `HashMap<HalfEdgeKey, Pcurve<f64>>` of `row.pcurve.clone()`, folded into the key.
- `crates/topo/src/chord_join.rs`: `RunImage::of`.

**Not re-read this round:** `props/quad_lane`, `mesh/trimmed.rs`, `replace_face`, and clearance beyond `row_of` (read in round 1). I took the other report's line references for those.

**For the unit.**
- Under three holders, the two maps in `cover` and `memo` hold readings. They live for one pass and are never written to a body.
- `spline_trim::image_pieces`, net arm at `f64`: charge the move when the row's `lift` is not the identity, as the iso arm does. This is an existing gap for `General` rows. It is small, and belongs with `a-trim-side-is-read-clear-of-the-fitted-image-not-of-the-boundary-it-stands-for` or in a row of its own. Not filed; this lane is read-only.
- Keep `LiftedRow.lift` beside a reading. It is what lets a reader pay for the move.
- Unchanged from earlier rounds:
  - the checks read the net, not a `&Pcurve`;
  - `restated` fits again where the support moved;
  - `map_isometry`'s `UNSTRETCHED` refusal of a fitted line row is a separate defect;
  - `real::Unadmitted` and `solved::Unadmitted` clash by name;
  - the P1's own hole: a seam-crossing stored fit is admitted against the extension.

**Not checked.**
- Commit `219345057f6` itself. I took its diff from the other report.
- Whether any corpus body has a fit with a nonzero deck element.
- Nothing was built or run in any round.

**Housekeeping.** Read-only. No commit, no push. Scratch is unchanged: `~/.local/share/cad-work/scalar-fork-map-designer-b/` holds `files` and `log.md`. The worktree is clean.
