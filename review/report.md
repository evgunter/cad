# Second read of PR 10462, `curve_pair::InOnePlane`, at `b1af4e3b87`

## Verdict: APPROVE-WITH-FIXES

Every fault that t8's review found is fixed, or is now written down where it was only a limit. I found no panic, and no missing gap check in any arm. `meet` is unchanged. Two things are left, both MINOR: the proof of what the chart moves is false for a very thin ellipse, where the door then gives a wrong answer without refusing, and the filed row on refusals at `Interval` is too narrow. Counts: 0 MAJOR, 2 MINOR, 4 NOTE.

The probes are `crates/geom-brep/src/curve_pair/plane/review_q3_rows.rs` (mine) and `curve_pair/review_{draw,probe_rows,compare_rows}.rs` (t8's, ported to the new `SketchSpan` doors). They print, and assert little. `review/mutants.sh` has the mutants. The PR's own sources are untouched but for four `mod` lines.

## MINOR

### m1. The image of a thin ellipse can leave its shadow by any number of zeros, and a whole one then answers wrongly. DEMONSTRATED (`q3_thin_ellipse_flips`, `q3_image_against_shadow`)

`plane.rs:36-55` (the module docs) says that the image parts from the shadow by "never more than `2δ`", and "so no answer flips". `Chart::placement` turns the image to agree with the shadow's tangent at the middle of the span. The proof counts what the lean takes off the arc's rise. It leaves out that the shadow's tangent also turns, and that the whole image turns with it.

The turn matters when the span's middle is near the ellipse's sharp end and that end is sharper than the band can see. For a whole ellipse of semi-axes `p` and `q` I measure a displacement of about `δ²p/(2q²)`: past `2δ` once the tip's radius of curvature, `q²/p`, is under a quarter of a zero. Each ellipse below stands within the zero of its face over its whole turn, and tier 3's read of the edge passes it.

| ε | semi-axes | tip radius, in zeros | image off by |
|---|---|---|---|
| 1e-6 | 1 m, 0.5 mm | 0.25 | 2.0 zeros |
| 1e-6 | 1 m, 0.2 mm | 0.04 | 12.5 |
| 1e-6 | 1 m, 0.1 mm | 0.01 | **49.9** |
| 1e-6 | 100 m, 1 mm | 0.01 | **49.9** |
| 1e-9 | 1 m, 3 µm | 0.009 | **55.4** |

In the last three an ellipse with no ends (`Span::endless`) gives a wrong answer in both orders, with no refusal:

- A line comes in square to the major axis at parameter −2.6, and stops 23 to 26 zeros outside the ellipse's true side. The door answers **one meeting, inside both**. `meet` answers none, rightly.
- The same line at +2.6 stops as far inside. It crosses, and the door answers **none**. `meet` refuses.

Between about 5 and 20 zeros the door escalated each time. With ends named, `EndOff` refuses every case past 10 zeros.

A short arc about the sharp end does the same where its chord is under 2 zeros (up to 5,756 zeros off, at ε 1e-6, semi-axes 1 m and 10 µm). There too the ends stand off as far as the image does, so `EndOff` refuses (by inspection; I read only the displacement for these).

**Why this is no MAJOR**: the ellipse has to be about a hundred times sharper at its tip than the band's zero, lean almost to the limit along the right line, have no vertex, and start opposite its tip. Nothing reads the door yet. But it is a wrong answer without a word, and the text says that it cannot happen. The bound should be stated with its condition, and the case refused or filed, before the census or check 9 reads this door. `chart_rows.rs` tries ellipses only at 1 to 0.4, so it cannot see this.

For circles, and for ellipses whose tip is no sharper than the band, the claim **held**: at most 1.99 zeros over the shapes tried, four places of the middle, 60 lengths from 1e-6 to a whole turn, and about 200 directions of lean, at ε 1e-6 and 1e-9.

### m2. The filed row on refusals at `Interval` is narrower than what happens. DEMONSTRATED (`q3_interval_refusals`, `big_radius_orders`)

`work/planar/the-plane-instance-refuses-plain-crossings-at-interval-and-a-fine-band.md` speaks of crossings and touches, all refused on the pair's gap. With spans up to 40 m, at a band of 1e-12 and a wide angle, the door also refuses these, which `meet` decides:

| pair, `Interval` | plane | refused, `meet` answers | on |
|---|---|---|---|
| **joint**, ellipse × ellipse | flat / tilted | 24 / 12 of 41 | `CoplanarSubSide`, as a touch |
| **joint**, circle × ellipse | flat / tilted | 21 / 7 of 44 | the same |
| **an end on the other's inside**, circle × ellipse | flat / tilted | 30 / 16 of 43 | the same |
| **the same**, circle × circle | flat / tilted | 29 / 35 of 49 | `CarrierRead::Gap`, and 3 on the pair's gap |
| crossing, circle × circle | flat | 48 of 48 | the pair's gap |

So joints refuse too, on two rows that the file does not name, and a change to how the gap is read (its "What would close it") would not cure those. A joint matters more than a crossing here: every pair of neighbours in a loop is one.

**At `f64` it is not nothing either.** A line and a circle of radius 1e4 at 1e-12: 45 of 200 refuse in at least one order where `meet` answers, 30 of them in both. The row says "none at `f64`", which is true of its own draws only.

What is not wider: at spans of 4 m and less I saw no refusal that `meet` does not share, and none at 1e-9 or 1e-6 at any size I tried (40 m). A sketch's segments (`in_sketch`) refuse no more than `meet` does on the same carriers up to 20 m; at 100 m both refuse nearly all.

## NOTE

- **n1. The two places are one point on the images, and not always on the caller's own edges.** DEMONSTRATED (`q3_gap_every_arm`, `big_radius_orders`). On the caller's carriers a meeting's two parameters named points up to 5.1 zeros apart at radius 1e4 and ε 1e-12, and 20.6 at 1e5. That is one or two roundings of a coordinate at that size, and `meet` shows 3.8 and 32.5 there. No reader could do better. But the reported margin is the image's, and says less than a zero.
- **n2. `EndOff` does not read a span with no ends** (`InPlane::span`, `plane.rs`). DEMONSTRATED (`q3_unchecked_sketches`). `SketchSpan::arc(..).endless()` takes an arc whose stored vertex is a metre off its circle, or one that is no whole turn, and answers for the whole circle. The doc says that `endless` is for a full turn, and nothing holds the caller to it.
- **n3. Broken input can refuse under an odd name.** DEMONSTRATED. An arc that starts at its own centre, or a coordinate that is no number, refuses on `EdgePairPose::Swing`, `Tilt` or `CarrierRead::Gap`, and not on `EndOff`. It is loud.
- **n4. t8's n1 stands**: a touch's arc can name another turn than its meeting. `meet` does the same. It belongs to #10332.

## The claims

1. **The gap: held.** 150 pairs in each of nine kind pairs, in eight settings of band, radius and turns (radius 1 to 1e6, spans up to 100,000 turns away), on two planes. On the images no meeting's places are more than 1.00 zeros apart, and no parameter is off its span. A wrong `ta` or `tb` straight at `read_placed`, 4,000 draws over all kinds, both sides, the arm's point on either curve or neither, spans and parameters on other turns: under a zero it meets, in the gap it escalates, past it it refuses, with no exception. Read on another turn, a gap can refuse by the rounding of the turn alone. That is loud, and right.
2. **The tilted short arc: held for circles and plain ellipses, broken for very thin ones** (m1). t8's whole table now answers as `meet` does, down to 1 mm of a 1 m circle. My 600 tilted conics in each of 18 settings, each with a joint, an end on its inside and a crossing: no meeting lost and none misplaced past 12 zeros. For a circle the ends stand at most 2 zeros off. Past 10 `EndOff` refuses, and only a thin ellipse gets there.
3. **`Span::joined`'s assertion: held.** Nothing reached it at `f64` or `Interval`: 26 broken sketch segments (points that are not numbers or infinite, a start at the centre, radii 1e-200 to 1e200, sweeps the wrong way or of five turns), nine edges off or square to the plane in both orders, and ends placed to the last bit either side of the band's edge. By inspection the check and the assertion read the same distance, and a value that is not a number passes the assertion. I did not try `Dual` or `Sym`.
4. **Wider than its row** (m2).
5. **`meet` unchanged: held.** 7,920 reads, half at `Interval`, byte-identical in answers and logs between `57bf59f0a1` and this head once `PairWalkRead::PairGap` is renamed. Those are pairs of lines, circles and ellipses. For splines I only read the code: the walk's candidate point was already the first carrier's own at its parameter, so `Pair` evaluates the same point.
6. **t8's findings**:

| | |
|---|---|
| M1 | Settled. Both orders now escalate alike: 111 to 115 of 200 for a line and a circle, 76 and 91 for a circle and an ellipse. Its cause is gone, since `Pair` takes no point |
| m1 | Settled for arcs of circles. m1 above is what is left |
| m2 | Settled: `EndOff` refuses |
| m3 | Settled: the docs say what each door is told |
| m4 | Settled as a stated duty, which is all that C5 allows |
| m5 | Settled: all ten of my mutants are red, among them the given ends ignored, the chart taking the carrier's own ends, the second edge's vertex dropped, `endless` made to do nothing, the gap read from the arm's point, and the gap read before the turn |
| n1 | Not settled, and not this PR's |
| n2 | Stands, loud |
| n3 | Stands as limits, loud; I ran that probe and did not compare its counts |
| n4 | Settled in `pose.rs`'s docs |

## Style

Questions exercised: Q1 to Q8. The first two matter most.

1. **The module docs prove what the code does not hold** (`plane.rs:33-55`). Twenty lines of argument, with a bound, a corollary ("so no answer flips") and a row said to show it tight. The row's shapes (`chart_rows.rs`) are three circles and one mild ellipse, so it could not fail where the proof does. **sure** (Q2, Q3)
2. **The caller's duty of edge-on-face is prose only** (`plane.rs`, "An edge off its face"). A reader who forgets it gets a definite wrong meeting. A type that a checked edge alone could make would hold it. **likely** (Q2, Q7)
3. **`Candidate::point` is still on whichever carrier the arm had** (`pose.rs`, `Candidate`). `Pair` now guards the readers of pairs, and the field's doc warns the rest. The trap is documented and not removed. **likely** (Q7)
4. **`InPlane::span` and `Span::joined` each state the band rule for an end** (`plane.rs`; `span.rs:844`), one as a refusal and one as an assertion. A `joined` that returned a refusal would be one rule. **likely** (Q1)
5. **`read_placed` carries a place read on one parameter and a gap read on another** (`curve_pair.rs`), with a four-line comment on why. It is right, as the mutant shows, and easy to undo by a tidy-up. **unsure** (Q2)
6. **`first_road` is borrowed from the pose for `EndOff`** (`plane.rs`), so an undecided end leaves no trace on the log. Its name says nothing of that at the call. **unsure** (Q7)
7. **A work row cites a probe on an unmerged review commit** (b3a9ac96ca), so its table cannot be taken again from the tree. **likely** (Q6)

## What I ran, and what I did not

Ran, in the `dev` profile: the probes above; t8's 14 probes; `meet` compared on both trees; the `curve_pair` rows (433 passed, 1 ignored); ten mutants against them, less the fuzz rows; `work.py lint`; `from-computed-sites.sh`. One mutant run was stopped by its time limit part way, and I ran the rest again from restored sources.

Did not run: the rest of geom-brep, topo, profile, sweep and the crates above; clippy, fmt and the doc gate; the suites at another ε; a build with debug assertions off; `Dual` past t8's one probe, and `Sym`; hosted CI. I opened no other review's branch but t8's.
