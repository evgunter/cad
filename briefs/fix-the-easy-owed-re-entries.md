# Fix pass: PR 10797, the easy owed re-entries

One review, of the frozen head `a5690341a93`: APPROVE-WITH-FIXES, no MAJOR, 4 MINOR, 5 NOTE, 8 style. Whole: `briefs/reports/review-pr-10797.md`. Its rows are on `scalar/review-owed-re-entries` @ `28097af092`; two are red on purpose (points 1 and 2), and all three come over with the fixes. At `f64` and point `Interval` nothing it compared moved. It ran the fast sets of `geom-brep` and `topo` on the frozen head, all green, so **stop your own runs of that head**: they answer nothing more.

All points are taken but where it says otherwise.

**1. A restated view's asked ends are not constants** (`periodic_nurbs.rs`, `restated`). The caller's `f64` ends can be read off values that move, and `T::from_f64` tells `Sym` that they do not: a span that moves by 0.25 answers the old ends quietly, where main answered none. Not knowing has to stay loud. So the asked ends enter as main had them, opaque, with the mark on the row that names what is missing (`an-edges-parameter-ends-enter-a-carrier-piece-as-constants`: the ends are to be taken at `T`), and that row gets a line that the periodic view's two ends are its as well. Then the periodic row's "Nothing is left here" is true, and says where they went. See whether `motion` is still needed after this (S7): a cut's end knot is itself such a constant, and an end that is not cut is `k + shift`, less a rounding.

**2. A parameter that swings a straight channel gets a slope that neither side has** (`pcurve_cache.rs`, `coefficient_span`). The `min`s and `max`es tie one after the other, and each tie picks for itself. A form that has one tie: a straight channel's box is the hull of its two end values, `T(t0)` and `T(t1)`, each summed whole (`c + l·t + a·cos t + b·sin t`), with no swing and no dip. At `a = b = 0` the values are today's, and each end's tangent is a true derivative of the image at an end of the span, so it lies between the sides also where `l = 0`. Check that against the review's figures (0.5416 and 1.0 for the upper end; the end value's own slope is `cos 0.9 = 0.62`), and say if it fails anywhere. The four-slot row then asserts the slopes, and not that they are finite (S5). The other arm calls `harmonic_sup_scalar`, which is the home of that root (S3).

**3. `cut_width`'s reason is false for a region of several parts** (`line_patch.rs`). `one_to_one` joins the boxes of all the parts before the determinants, so the parts' relative widths can set the sign. Give the true reason, here and in the body, and add a row that is red with `cut_width` returning 1: a region of two parts of different widths.

**4. `closed_bound::centre`.** Its doc and the body say what holds: at `f64` an end can be outside by a rounding, and at `Interval` with ends that are no points the half-width is an enclosure (`[3.95, 4.15]` for `4.15`), so a definite refusal could become an undecided one.

**5. `reduced` where no `i32` holds the count.** It returns the parameter unreduced, and the opening is then read far outside its domain. Answer loudly instead, as `clamped_view` does: poison, which the callers already pass on.

**6. A period that is not one costs more at `Interval`**: 114 views of 400 that build become 100, and the widest evaluation goes from 1.1e-13 to 7.5e-13. Say so in the body. No code.

**7.** Below about 1e-162 the squares underflow and the root is at zero again, as on main. One clause in the doc.

**8.** `form_ceiling`'s half-width is held by no row, as on main. A row that is red with it halved, if that is a few lines; else a tracker row.

**9. The sweep for the class** (a root over two zeros) left out `harmonic_sup_scalar` and `harmonic_sup`'s inner root, which is zero for every circle. Follow both to whether a dual that needs its tangent reaches them. Mend what is as easy as point 2; for the rest a row, with a witness or the words that none is known.

## Style

- **S1. Two doors for one frame** (`Real::stated_frame`, `Real::square_frame`). Try one: `Interval::square_frame` asks first whether its six inputs are stated points, and `squared_as_stated` goes. What moves then is a dual over `Interval`, whose value becomes the minted frame, as its base scalar's is. If that reddens a row or loses a tangent, keep both and say in each doc what the other is for.
- **S2. `closed_form_span_box`: argued down.** Its `None` is what `Lift::window` reads: a chain with an image that has no closed form has no window. `chart_box` would answer for such a one. Only see that the doc gives that as the reason, and no longer the bound.
- **S4.** `basis.rs`' module doc, the row's doc and its variable names: nothing is lifted there now.
- **S6.** `TurnWindow::Whole` holds its start alone, if no reader wants the other end.
- **S8.** The long line in `entered`'s doc.

The row that you filed for the cover along the axis needs a priority and a cost.

## Then

Merge main once. PR 10765 is in, and touches `line_patch.rs` and `ssi/`; PRs 10833 and 10835 are not. Run what can tell you something: clippy of the workspace with every feature, the gates, the doc gate, the fast sets of the crates in which code moved, and the parity and `revalue` rows (`revalue_boss_union_apart_to_its_parting` and `revalue_plate_param_apart_to_its_parting` are red on main too, with the same counts). Leave out the slow rows of `near_run_bodies` and `m10_10_r2_probes`. The four finished rows are closed by me, on your branch, when I merge.

Report the head, how each point ended, what is red and what has not run. I read the delta and merge on that.
