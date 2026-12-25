
## Verdict: NOT-MERGEABLE-AS-IS

One regression against main in the direction the row's P0 names (finding 1). Everything else is an improvement on main or a refusal. Isolation: I read nothing of the other reviewer's, no `analysis/` branch.

## Findings

**1. MAJOR. Two faces that abut along edges lying wholly inside one touch's arc read as sharing material, by every reader. DEMONSTRATED, sure. A regression: main says "apart".**
`census.rs:2525-2537` (`ray_pair`, `Ordered` from the parting), `census.rs:2398` (`Corner::holds`, a touched bound answers alone), `touch_arc.rs:178` (`reads` → `shares`).
The touch's side is taken as material. It is material only where an edge runs on out of the arc. Where both edges stop inside it, the "crescent" between them is thinner than ε everywhere.
Case (`scripts/review/x_10814_cases/abut.txt`, row `review_10814_x_rows::faces_that_abut_within_a_touchs_arc_share_nothing`, red at ε 1e-9, 1e-6, 1.37e-12): unit circle, and one 1000ε smaller touching it inside at the top; face X under the unit arc, face Y over the smaller arc, both edges starting at the touch, same way, 0.3 of the reach long. Oracle: deepest shared point 0.04ε. 
- Head: `cones_meet(Asked)` Ok(true), `meets_at` Ok(true), `in_overlap_closure` Some(true) (so the contact is dropped in silence), `face_interiors_meet` Ok(true), `arc_interiors_meet` Ok(true), and the Boolean's `overlap` door Ok(true) in half the variants.
- Main, same 62 cases (R = 1, 10, 1000; d/R 1e-6 to 1e-4; edge 0.1, 0.3, 0.6 of the reach; vertex on vertex or on an edge; vertex at the touch or 0.2 off): corner, `meets_at`, closure all Ok(false); faces/arcs false or unread; door false or unread.
With edges 30 reaches long (crescent 900ε) "shared" is right, and the row asserts that too. Normal-size version exists (Δκ≈1, edges under ~4e-5), not run.

**2. MINOR (main has it too; claim 6 false). A horn whose two bounds cross twice within the band reads a third edge that leaves the opposite way as inside it. DEMONSTRATED, sure.**
`census.rs:2516` and `validate.rs:11906-11907`: the census's `ray_pair` never returns `TwoRays`, so `wedge_holds_tied`'s horn arms are dead for it; with `turn = Ordered(Positive)` and both sides read by tangents, "left of a and right of b" is the antipodal sliver between the two tangents, which at a crossing in the band are in the reversed order. Cases `horn2x_*` in `horn.txt`: unit circle, inner 0.4 circle 0.5ε or 0.85ε past touching, horn's vertex at one crossing, other face on a 0.7 circle through it leaving the other way. Truth apart; head and main both Ok(true) for corner, `meets_at`, closure. 8 of 96 such poses. Other horn poses: head 490 right, 0 other wrong, 10 unread; main 258 right, 110 wrong.

**3. MINOR. A corner is left unread for something far from it (claim 8 false). DEMONSTRATED, sure.**
`touch_arc.rs:130-137`: any refusal or undecided meeting anywhere on the two whole carriers makes the point `Undecided` unless a touch holds it. Case `far_near_miss.txt`: a circle crossing an ellipse 1.3×0.6 as a secant 30ε deep; at the crossing `about` says `Tangents` when the two carriers pass 0.5ε, 30ε or 3000ε apart a third of a turn away, and `Undecided` at 3ε or 6ε there. Through `cones_meet` (opposite facing): unread at 3ε/6ε, answered otherwise, tangents (main's reading) answer all. Secants 15ε and 20ε deep refuse whatever is far off (`carriers_meet` Err).

**4. MINOR. Refusals the PR body does not list (claim 11 incomplete). DEMONSTRATED, sure.**
Survey, 10,000 poses, overlap's closure, both orders: main right → head unread 793 of 14,524 (5.5%). By kinds, of main's right corner answers: two ellipses 15%, circle/ellipse 12%, circle or line pairs 2-3.5%, crossings near 1e-4 rad up to 50%. Causes (403 poses traced): `carriers_meet` Err on the pair across the faces 237, on a face's own two bounds 68, both 93; faults `Touch(Indeterminate)` 218, `Escalated` 258, `Unsettled(Tangency)` 16. So: (a) a plain kiss of a circle and an ellipse in general position 0.5ε apart is unread (10% of 120 random kisses say `Undecided` at the touch itself); (b) a face whose own two curved bounds leave at a shallow angle makes every reading at that vertex unread, whatever the other face. The body names only carriers 5ε apart and a spline.

**5. MINOR. Parts of the change no row holds (claim 13). DEMONSTRATED, sure.** 22 mutants planted by env switch on the head (`x_10814_mutants.patch`), touched rows run under each. Survive: the "one horn twice" shortcut removed (`census.rs:2605`); `About::Along` read by tangents; `Corner::holds`'s `Along` arms removed; `Refused` not counted in `apart` (middles asked beside a refused pair); the `alike` check (the author's known one). 17 killed. `corners_meet`'s middle rule (M4, M22) is held by one row only, the thin corner.

**6. NOTE. Two rows over the gate's bar, off the slow list, on this box**: `a_chords_midpoint_by_a_slanted_ellipse_answers_as_the_touch` 0.59 s (main 0.55), `a_midpoint_within_a_touchs_arc_answers_as_the_touch` 0.375 s (main 0.358). Main's, not edited here; the PR adds ~6%. New rows: 0.14 s at most; the wide one 11.5 s, listed. sure.

**7. NOTE. `Runs::Line`'s span is (−1, 1)** (`census.rs`, `Runs::course`). Against a spline `carriers_meet` meets over the spans, so the line's own ends can list `AtEnd` and unread the pair. BY-INSPECTION, unsure.

**8. NOTE. `reads` returns `says`'s error before asking the carriers** (`touch_arc.rs:174`): an unsettled list of the edges' own meetings refuses though the carriers could say. BY-INSPECTION, likely. On the survey the door's answers are identical head and main, so it costs nothing seen.

## Claims

1. Fell in part. Lines, circles, ellipses (general position, slanted touches), inside or beside, both orders, gaps 0, ±0.5ε, ±0.85ε, point anywhere in the arc, thin, reflex and two-arc corners: 10,000 poses, corner readers 16,779 right, **0 wrong**, 1,139 unread against an independent geometric oracle (tangents: 3,016 wrong). Fell on finding 1. Run at ε 1e-9 only.
2. Held: 0 wrong in the survey; mutant kills it (the joint row).
3. Held as tested: 0 wrong; thin corners down to 1e-5 rad in the survey. One row holds it; `Refused` in `apart` unheld.
4. Held: 15,516 traces where `about` said `Touch`, `at_an_angle` true in none.
5. Not settled; no counter-example. 862 probes of a circle touching a slanted ellipse and crossing it again 1 to 30 reaches on: at the crossing `Undecided` up to 15 reaches, `Tangents` beyond; never the touch.
6. Fell: finding 2.
7. Not settled. By inspection the drawn line is a secant under 0.9ε deep, read as the touch. Only the author's row ran; no offset wall tried.
8. Fell: finding 3; and finding 1 is the wrong-answer side of the same whole-carrier read.
9. Held for `touch_arc::about` only: 4,536 boxes at arc ends and 480 at the touch, half-widths 0 to 1e-7; no box answered otherwise than a member. At half-width 0.1ε 93 of 108 touches are `Undecided`. `ray_pair`/`corners_meet` over `Body&lt;Interval&gt;` not run.
10. Held on the survey (19,098 right on both, 812 unread on both, no difference at all, so no new answer beside an end was exercised either). Fell on finding 1's poses (main false → head true).
11. Fell: finding 4, and finding 1 ("apart" → "shared" for a pair with no crescent).
12. Not settled. A grep of census.rs for tangent readers found only what the lever row names (`half_edge_tangent` feeds `link`). That row is by the author's own account a possible silent wrong answer in the cut's fate, the slit, the split and the link, with no pose; I built none.
13. Fell in part: finding 5. Every new row goes red under some mutant; with `ray_pair` off, 14 rows are red.
14. Mostly held. `crates/topo/README.md` says nothing of the new rule (no `ray_pair`, `about`, carriers); geom-brep's README has one sentence. The body's "A horn is ordered the same way" and "No length is measured" are true of the code and are the cause of findings 2 and 1.

Framing correction: "a wrong answer in either direction" was found only as kiss/abutment → shared. Four apparent "overlap read as apart" hits were my oracle's scale (a second crossing 2 reaches from the point); the kernel was right.

## Style
Exercised Q1, Q2, Q3, Q4, Q5, Q7.
- **Q7/Q1, matters most.** Two enums say one thing: `About` (`Tangents/Touch/Along/Undecided`) and `RayPair` (`Unread/Ordered/Along/Refused/TwoRays`), mapped by hand in `ray_pair`, with `TwoRays` unreachable from the census. Finding 2 lives in that gap. likely.
- **Q1.** `Corner::holds` (`census.rs:2398`) pre-empts `wedge_holds_tied` with its own arms for the same `TiedPairs`; two readings of one triple, and the survivor mutants are all at that seam. likely.
- **Q2.** `corners_meet`'s doc argues at length why a middle may be skipped; the code is one `same` flag, and half of it (`Refused`) no row holds. likely.
- **Q2.** `touch_arc::holding`'s "well within it or well out" is an invariant nothing enforces for a point asked past a span's end. unsure.
- **Q3.** `overlap_touch_rows`: the arm `TouchUndecided =&gt; false` now asserts an absence, and the count that proved the pose was reached is deleted; the row can no longer show it exercises a middle beside a vertex. likely.
- **Q3.** `a_touch_answers_only_within_its_arc`: `Along | Undecided =&gt; false` is fine, but the tip case only asserts `Undecided`, which gets easier as the reader gets worse. unsure.
- **Q4.** `MeetingAsked::Whole` lost a caller (`touch_answers`); the audit doc was updated. Clean. sure.
- **Q5.** `whole.rs`'s header promises a reader "places the end in its arc by `Parting::ends`"; the placing is in topo. Minor. sure.
- **Q7.** `Angles::Decided/Asked` is a boolean knob threaded through `cones_meet`; `Runs::Line` fabricates a curve with an arbitrary span to reuse `about`. unsure.
- **Q7.** `census.rs` is 30,762 lines; the new corner reading could live beside `touch_arc.rs`. sure.

## Ratings
- Idiom and structure: 3. One home for the touch reading is real; the `About`/`RayPair` seam and the pre-empting arms are where both wrong answers sit.
- Test quality: 4. Rows are red under mutants and name their reds; five parts unheld, and no pose with short edges.
- Honesty of docs and comments: 4. Limits and unrun things are stated; the refusal list and "no length is measured" understate the cost.

## Deviations from the row
Reported: `AtEnd` does not carry the arc (carriers met whole instead), with reasons. Silent: none found. The row's "done when" poses are met.

## What I ran
Read CLAUDE.md, the three briefs, PR body (no comments exist), row, diffs. Built head and main (95e9e9737) with a case runner. Survey 10,000 poses + 6,000 earlier, head and main, corner readers, faces' search, closure, overlap door. Special sets: abut (62), far near-miss (30), touch-then-cross (431), horns (264), interval boxes (~5,000). 22 mutants. Touched rows at ε 1e-9, 1e-6, 1.37e-12: 30 pass at each (author's rows). Timings.

## Not checked
The hosted gate's run (not looked up; verdict does not rest on it). Clippy, `run-gates.sh`, doc gate, sweep's slow rows, editor-core, demos, Python. Survey at ε other than 1e-9. Splines and spirics beyond the author's row. Line contact beyond inspection. Vertex passes 1/2/2′ directly (only through the closure). PR 10741. Six "faces say shared, oracle says none" hits: three rechecked (two were my oracle's miss, one is a 0.25ε sliver, same on main); three not rechecked after a worker restart, all identical on main.

