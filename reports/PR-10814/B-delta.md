# Reviewer B — delta review of PR 10814 at 029e32609de

## Verdict: APPROVE-WITH-FIXES

At f64 the new rule held against everything I ran, and both of my first-round MAJORs read right. One thing to fix: at `Interval`, `Leaving::of` can give an answer that a member of its box denies (finding 1).

Probes: `review/10814-X-delta` at `4b2883fd1d3` (`arc_interiors/x_delta_rows.rs`, `curve_pair/x_meet_rows.rs`). They print and do not assert. The `r1(n)` switch is mine, not for main. I opened no other reviewer's report or branch.

## Findings

**1. MAJOR. DEMONSTRATED, sure that it happens; not shown on a body. A box is read as "sixty degrees round or more" when that was never proved.**
`census.rs:2431`, `:2467`, `:2480`.
- Cause: `near` is `proved(cos − ½)`. `!near` then means "not proved near", but the code takes it as "proved far" and returns `Round`. `Round` puts the ray in the far sector, so the order is built on something no reading said. At f64 the two are the same thing.
- Shown at `Leaving::corners_meet`, four straight rays, each direction component boxed by ±w, against 40 sampled members a box. 60,000 boxes:

| w | answered and held | denied by a member | refused |
|---|---|---|---|
| 0.001 | 10,080 | 0 | 45 |
| 0.02 | 9,015 | 0 | 892 |
| 0.1 | 1,473 | **33** | 8,467 |
| 0.2 and up | 0 | 0 | all |

- Both ways round: some say shared where a member is apart, some the reverse. Example, w 0.1, ray angles 0.0897, 0.4668, 0.7927, 5.1863: box `true`, member (−0.0095, 0.5058, 0.9330, −1.0587) `false`.
- It takes direction boxes of some ±6°. I did not find a body that reaches it, so if you know that no census box is so wide, MINOR is fair. It is still what 2e says cannot happen.
- Trial: ask for "far" to be proved too, else `Open`. Denials go to 0. `Open` is blunt: at w 0.02 refusals rose from 892 to 3,779. `Unread` where the sine allows it may be cheaper.
- The same premise is in `Leave::Round`'s doc and in the audit row for `RaysNear`/`RaysRound` ("no margin near either bound matters"). `a_corner_of_boxes_answers_as_its_members` boxes the ends by 0.01ε, not the directions, so it cannot see this.

**2. MINOR. DEMONSTRATED, sure. Planted faults that survive** the arc, order and overlap rows:
- a corner whose own two bounds run together answers "do not share" (`ray_order.rs:236`). **The one that matters:** in my survey it turned 345 refusals into answers, and such a corner can be the whole turn. Survives the slow rows too;
- `Open` not refused (`agree`). The author reports a like survivor; no wrong answer in 5,000 draws;
- `shares` takes an unread pair as along (`touch_arc.rs:442`); slow rows too;
- a shared-run meeting read by tangents (`census.rs:3039`); slow rows too;
- an end not proved inside the arc taken as inside (`parts`); fast rows only;
- a touch left opposite ways read by its directions; fast rows only;
- `half_angle.rs:892` asked at one turn, not three; and `whole: false` (`:905`) set true. Targeted geom-brep rows and the fast topo rows only.
Two more survive and look harmless: the pass's own touch skipped in `reads` (the carriers say the same), and the check of each pair against the final order in `places` (survey unmoved).
The body says three of thirty-six survive. My faults are others, so this adds to that and does not refute it.

**3. NOTE. BY-INSPECTION, sure. Prose left behind.**
- `ray_order.rs` header: a pair "says one of four things"; `Leave` has five, as the PR body says.
- `touch_arc.rs:12` and `:181` still say the carriers are asked "whole"; `carriers_meet` now asks a window about the point.

**4. NOTE. No hosted test ran on this head either.** Still a draft: only `gate ok`, `change filter` and `merge ref` ran, the rest were skipped.

## 1. First-round findings

| | |
|---|---|
| 1 kiss by a horn off its extremum | **closed**. m = 1.05 to 2.1: `cones_meet`, closure, pass and faces all say apart, both orders. m = 2.4: cones, closure and pass are unread, faces say apart; the line runs about 1.2ε deep there, so that is the band's gap |
| 2 all but a horn, and the regression | **closed**. Both poses read shared |
| 3 needless refusal past a refused pair | **closed**, by the rule (an unread pair is tried each way) and its row. I did not rerun the old count |
| 4 four unheld parts | **moved**. That code is gone; see finding 2 here |
| 5 README marker | **closed** |
| 6 tilted wide circles | **closed as filed**; the row states it fairly |
| 7 no hosted run | **open** |

## 2. Falsification
- **a. Held.** `meet` on arcs of ellipses against circles and ellipses, with a near pass of up to 15ε and arc ends placed by it: 21,000 draws, both orders, ε 1e-9, 1e-6 and 1.37e-12, against sampled distances. 0 missed meetings, 0 reported off the curves. In a matched 1,500 draws, 196 refusals became answers. Control: with the off-arc check forced true, 199 misses in 2,500 draws. By reading: a piece ends where the residual is definite, so I see no way for a stretch to run out of it. Not run: step-import's and the loft's own callers.
- **b. Held.** 6,000 draws at ε 1e-9: line, circle and ellipse in every pairing, bending either way, touch, near miss and slight crossing up to 1.5ε, radii down to 15ε, runs of 0.05 to 40 arcs, against 4,000 samples of the run. No wrong side; no `Along` where the two part or `Beside` where they do not. Some `Along` fell in my "0.9ε to 10ε" bin; I did not split it at 1ε.
- **c. Held at f64.** No answer changed with the order of the two faces, and none was wrong. I found no pose where trying the unread pairs dropped an admitted order.
- **d. Held** for radii from 15ε: 9,000 draws, none wrong. Tighter was not tried.
- **e. Fell for directions** (finding 1). **Held for touches**: 4,000 boxes of ends, point and gap through `about` and `beside`, 678 answered, 0 denied.

## 3. The survey claim: held
36,000 draws of corners and edges at one point, 40% of the edges stopping within 30 arcs. ε 1e-9 (twice, once with radii from 15ε), 1e-6 and 1.37e-12. The reference reads each pair by its distance at every radius while both run, and takes no tangent.

**38,885 right, 0 wrong after adjudication, 2,393 unread.** Control: with every touch taken as parted, 52 wrong in 5,000 draws.

What I flagged and withdrew:
- My first version flagged 70 readings. It ran short tight edges on past their own end, where they had come right round. I read several by hand and the kernel was right; holding each ray at its end cleared all but one pose.
- That pose, ε 1e-6: corner (3.14159265, κ 1489.72, length 5.37e-4) to (3.13381872, κ −20.18, 3.97e-2), against corner (3.14535120, κ −0.530, 4.81e-2) to (3.14159265, κ 3764.77, 2.12e-4). Kernel: shared. **It is right**: the second corner sweeps across the first's leading edge, and between that edge and its own second bound the gap passes 10ε at about 1e-4 out, while both run. My reference had both tight rays held at nearly one angle, so rounding ordered them.

The surveys use lines and circles. Ellipses are in 2a and 2b only.

## 4. Do the rows hold the new code?
Mostly. Red when planted: unread taken as along, loosened ties dropped, contradiction across the cut, one-place consistency, the round-order branch, disagreeing orders, `parts` always true, greater end for lesser, running out of the arc, a line that does not stop, tight bends, the lesser lever, window clearance (two strengths), window made whole, its half-turn limit, the off-arc check, the reading past a refusal. Survivors are in finding 2.

## 5. Made worse?
- No caller found left behind. `rim_wedge`'s fallback losing its row is disclosed.
- The filed rows do not understate, as far as I checked. My numbers agree in kind: ellipse against ellipse or circle is unread far more often than circle against circle or line.
- The P3 strip row's new expectation is still loud (unrecorded contacts, then undecidable), so it hides nothing.

## Sweep, not run by the author
646 rows chosen by name (touch, tangent, kiss, overlap, flush, horn, 4704, 4831, ellipse, oblique), slow ones included: 637 pass outright, 3 more pass given longer. The rest are the same on the merge base `7904e2a0d8`:
- 5 red, same panics: `a_spline_seams_end_in_band_of_the_face_it_lies_in_refuses_typed`, `an_hourglass_touches_at_the_apex_alone`, `review_4781_touch_pairs_every_op`, `planes_nearly_along_the_axis_through_a_seam_vertex_split`, `near_misses_answer_by_the_closed_form_distance`;
- 1 past 15 minutes on both, not settled: `a_rod_turned_in_the_tangent_plane_builds_in_every_order`.

## Heads and limits
Kernel code is 029e32609de; my probe commits add test modules and the switch, which is off by default and was off for the sweep run.

**Not checked:** full fast sets of topo and geom-brep, the rest of sweep, editor-core, step-import, demos, Python, clippy, `run-gates.sh`, the doc gate, the author's rows at other ε, whole bodies at `Interval`, corners on curved faces, splines, `fate`/`slit`/`section_cones`/`link`.

