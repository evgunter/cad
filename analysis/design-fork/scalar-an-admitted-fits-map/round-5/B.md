# Designer B: round 5, as delivered (2026-12-14, about 01:50Z)

Shown report A's round 4 by label (`~/.local/share/cad-work/scalar-fork-map-round5/report-A.md`), and asked to settle the reader facts by the calls, whether each representation can pay the rounding, one sentence, and a final representation. Harness usage, cumulative: 318,299 tokens (round 5 alone about 14,971 tokens, 4 tool uses, 64 s).

## For Ev

**Recommendation (CHANGED from round 4, back to round 3 with the other report's amendments): nothing makes a moved fit.** A loop that crosses a closed wall's seam is read as each stored row, exactly as admitted, beside its whole number of periods. Readers reach the row only through accessors that apply that number to what they read. The two reports now agree on this, and on the one sentence you are asked to rule on. (likely)

Terms: a *row* is the chart image stored on a half-edge. A *fit* is a row the fitted lane drew and its check admitted. A *wall* is a spline surface; a *sheet* is one copy of a closed wall's chart, a whole number of periods along, and the *deck element* is that number. The *lift* is how a loop that crosses a seam is read.

**What you rule on: one sentence in DL5.3**, after "Only the door that admits a proposal makes one":

> Nothing maps one. A body keeps an admitted value as it was admitted, or derives it again through that door. On another sheet of a closed chart it is the row beside its deck element (C4). What a reader computes from it there, or at a scalar that certifies, is held in no `Admits` and is never stored in a body; a decision on it takes the band the stored value was admitted against, with the rounding of the reader's own computing beside it. The door's entry returns the value already held, so no other code makes one.

- **"Never stored in a body", not "never stored".** A pass may keep what it computed for its own length (the mesher's memo keys on it). What must never happen is that it becomes a row.
- **The allowance clause is corrected.** My round-4 wording, "its allowance is the stored value's", was wrong at `f64` by my own arithmetic. The band was decided for the stored net; a move rounds, and no term of the band covers that. So the reader's rounding stands beside the band. DL5.2 already says a rounding pad is carried as an allowance term.
- The sentence holds whichever way the lift is built. C4 and DL5.2 need no change.

**What is the unit's build, not yours.** How the lift holds a row, and how many holders `Pcurve` has. No design page describes either.

**1. The fact our two reader tables disagreed on: the other report's table is right.** In round 4 I read the field's type and where it was handed on, not what was called on it. Read by use:

| Reader | What it calls on the moved image |
|---|---|
| `pcurves_rings`: `Outer::of`, `Piece::Image`, `reference_point` | `eval` and `chart_box` over sub-spans. Points and boxes. |
| `chart_region::pcurve_entry` | `eval` and `coordinate_line` on closed forms. It refuses `Fitted` and `General`. |
| `cover.rs`, the window's steps | `iso_line_form`, `iso_arc_segment`, `eval`. Forms and points, on closed forms only. |
| mesh `memo.rs` | Nothing. The image is a field of a cache key. |

Whole curves are needed by three readers only:
- `spline_trim` (Bézier pieces);
- clearance's read into `injective::ChartCurve`;
- `props/quad_lane`.

(sure for the four rows above; I took `quad_lane` from the other report.)

**2. Can each representation pay the move's rounding? Both can. The pair pays it better.**
- **A moved image with the deck element beside it.** A reader can bound the rounding from the moved value, `k` and the period alone: about one part in 2^53 of the moved coordinate, plus twice that of `k` periods. It does not need the pre-move values. But every reader that tracks rounding has to remember to add it. Today the one that tracks, `spline_trim`, does not do so for nets.
- **The pair.**
  - A box accessor can round outward.
  - A reader that cuts pieces (`spline_trim`) moves them in its own tracked arithmetic from the exact stored numbers, so the charge is exact and nothing is left to remember.
  - A bare `f64` point still carries no charge. A reader that tracks must pay there under either design.
- **Neither is unable to pay.** The pair has two further gains:
  - Every read of the wall stays at the stored coordinates, inside its own parameter range, so it is clear of the open P1 about the wall's extension.
  - The tree already reads this way in two places: `injective::ChartCurve` applies a lap's deck element at read, with the shift enclosed, and the lift's `stored_corners` re-applies the integer to the stored value.

**4. Final recommendation for the build (likely).**
- The lift holds each stored row and its deck element, private, read through accessors that apply the element: a point, a box over a sub-span, a coordinate line, a closed form, Bézier pieces.
- One interface for every kind of row. Inside, a closed form may be held already moved, since stated data may be restated freely. A fit is held as admitted.
- `Pcurve` takes a type parameter with two holders:
  - a row, which holds the admitted fit;
  - a stated image, which has no fit arm.
  There is no reading holder, because no moved fit exists. Clearance's read at `Interval` opens the fit and encloses the net locally.
- We no longer differ, so no measurement is needed to decide it. The choice is reversible: a lifted row lives for one read and is never stored, and behind accessors its inside can change without touching a reader.

**What moved me.**
- Reading the calls. My round-4 reason for keeping the moved image was "most readers need a whole curve". That was false.
- The other report's point that the move count is uncapped by design. At a very large count the rounding passes the band at the tightest tolerances. Small, but it is a term nothing pays.

**Is the other report's latest argument answered?** It needs none. I accept all four of its reasons, having checked the first and the fourth in the code.

**Worked example.** A lofted tube cut by a slanted plane; the loop crosses the seam.
- The body stores each fit as admitted, and the integer 1 on the rows past the seam.
- The trim reader asks the lift for a row's pieces. It gets the stored fit cut into pieces and moved one period in the reader's own tracked arithmetic.
- It sees a fit, so it takes the band, with its rounding beside it.
- No moved net exists, and no door is asked about one.

**Confidence.**
- The sentence: likely.
- The reader table in 1: sure for the four readers named.
- The pair behind accessors, and two holders: likely.
- That the accessor set covers every reader: likely. I did not read `quad_lane`, or clearance beyond `row_of`.

## For the orchestrator

**What changed from round 4.**
- (a) Back to the pair, now with private fields and deck-applying accessors (the other report's amendment).
- (b) Back to two holders.
- (c) The sentence: the other report's, with "in a body", "a scalar that certifies", and the allowance clause rewritten.

**I crossed twice.** Round 3's pair was right for a reason I had not checked. Round 4's reversal rested on reading `LiftedRow.pcurve`'s hand-offs without following them to their calls. Treat my round-4 reader table as wrong.

**Evidence, by call.**
- `crates/topo/src/pcurves_rings.rs`: `pick_reference` calls `pcurve.eval(T::station(…))`. `Piece::Image { pcurve, span }` is read by `pcurve.chart_box(span.0, span.1)` and `pcurve.eval(span.0 / span.1)`, and split into two `Piece::Image` halves over sub-spans. `Outer::of` calls `row.pcurve.eval(entry / exit)`.
- `crates/topo/src/chart_region.rs`, `pcurve_entry`: `pcurve.eval` at one end; matches `IsoLine`, `IsoArc` and `Harmonic`; `Pcurve::Fitted(_)` and `Pcurve::General(_)` both return `Err("… is not a straight segment")`.
- `crates/topo/src/cover.rs`, after `face_window_steps`: `image.iso_line_form()`, `image.iso_arc_segment()`, `image.eval(*t0 / *t1)`.
- `crates/mesh/src/memo.rs`: `pcurve: lifted.remove(&hek)` into the per-edge key struct. Its comment says the key "folds the image the lane reads". Under the pair that is the stored image plus the deck element.
- `crates/topo/src/spline_trim.rs`, `bezier_pieces`: control points enter as `Tracked::exact(c.x) * w`, so a pre-moved net's rounding is not charged.
- `crates/topo/src/injective.rs`, `ChartCurve` and its `deck`: "the same row moved by its closing deck element", with "an enclosure of the shift a lap read across the join is moved by".
- `crates/geom-core/src/period.rs`: `Period::times` is `T::integer(k) * length()`. `Period::moved` is exact only for `k = ±1` at a domain's end.

**The rounding bound in 2.** For `fl(c + fl(k·fl(hi − lo)))`: the sum rounds by at most `u·|result|`, the product by `u·|k|L`, and the length by `u·L·|k|`, with `u = 2⁻⁵³`. So `u·(|c′| + 2|k|L)` in the chart, from the moved value `c′`, `k` and `L`. Times the wall's sup stretch for metres. I derived it by hand; nothing was run.

**For the unit.**
- `LiftedRow`: private stored image and deck; the accessors named in 4. `stored` and `stored_corners` fold into the coordinate-line accessor. `Lift::joint_point`, `exit_point` and `entry_exit_points` become point accessors.
- `Pcurve::shift_branch(_v)` and `shift_along` are then called only inside the lift, for closed forms if the type keeps those moved. A net arm is no longer needed.
- The joint decision (`decision.rs`, spline branch): evaluate the stored image, then move the point with `Period::moved`.
- `spline_trim::image_pieces`: takes the stored net and the deck, and moves control points as `Tracked` values. This closes today's uncharged-shift gap for `General` rows too.
- Carried over from earlier rounds:
  - the checks read the net, not a `&Pcurve`;
  - `restated` fits again where the support moved;
  - `map_isometry`'s `UNSTRETCHED` refusal of a fitted line row is a separate defect;
  - `real::Unadmitted` and `solved::Unadmitted` clash by name;
  - the P1's own hole: a seam-crossing stored fit is admitted against the extension.

**Not checked.**
- `props/quad_lane`, `mesh/trimmed.rs`, clearance's `row_at_interval` and `iso_of`. I took the other report's reading of those.
- Commit `219345057f6`, and DR-263's "no cap". I took both from the other report and the review log's summary line.
- Nothing was built or run in any round.

**Housekeeping.** Read-only. No commit, no push. Scratch is unchanged: `~/.local/share/cad-work/scalar-fork-map-designer-b/` holds `files` and `log.md`. The worktree is clean.
