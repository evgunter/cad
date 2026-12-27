The pair walk (`curve_pair::meet`) reads a span with no ends as if its spline ran on smoothly past the seam. A clamped spline does not: past its last knot it is the polynomial of its last knot span, which is no part of the loop. So a line that passes a corner at the seam in the band's gap was answered over, with one meeting or two that are not on the curve. A closed triangle, its corner 3 zeros off a line and at the seam, answers here on main and refuses with the seam at any other corner.

**Review tier: DUAL.** Every Boolean and every census with a spline edge goes through this walk, and a wrong rule here answers for a meeting that is not there.

## The rule

1. **The seam of an endless clamped spline is a full knot like any inside.** `Curve3::Periodic`, the carrier of a closed spline that does run on, reads as before.
2. **The tangent's jump at a full knot is a term of the bound, and no question.** Until now no curvature was bounded across such a knot, smooth or not, so any crossing beside one refused. Now the bound takes the curvature on each side, and the difference of the knot's two one-sided unit tangents (`Read::turns_near`). A smooth knot adds rounding. A corner's jump leaves nothing proved, and it refuses by the test that was there.
3. **A polish that runs over a full knot stands where it ends if its window bounds a reach across the knot.** Else it is held to its pieces' own leg, as on main.

One rule serves the seam and the full knot inside a spline. There is no second copy.

## For the reviewer

1. **What "its window is proved" rests on.** With `J` the jump, an arc that passes the knot stands from its tangent line by at most `K·m²/2 + J·m`, `K` the greater curvature bound of the two sides, each read to the whole reach. The basin is read with the sine less `K·span` and less `J` twice: once for the tangents' turn and once for that remainder. A proved basin keeps the two curves at an angle on both sides of the knot, so the window holds one stretch. In numbers: the way from one pair of the window to another then runs within 30° of one direction, so between two meetings within the zero the two curves stay within 1.2 zeros of each other. The same steps bound the closest pair (`placed`): `(σ + G·J/μ) / (μ − K·ρ/√2 − J − G·K/μ)`. The proof is in `pose`'s module docs, "Across a full knot".
2. **A polish that ends exactly on the knot** is a row (the crossing at 0 zeros), and so is **a line that crosses twice, once on each side**: two meetings.
3. **Over a box whose members cross on either side of the knot** the whole record holds no reading that a member's has not, so none that names a side, and what it leaves open is what they leave open. Held against three members, at the seam and at a knot inside.
4. **The ends of a seam** lie apart by rounding. That gap is charged with the slack.
5. **What a joint bears.** Crossed at 1 rad to its first leg, a joint is met once while it bends by 0.39 rad, and refuses at 0.41.

## Measured

| | main | here |
|---|---|---|
| a corner at the seam, 1.5 to 8 zeros off, degree 1 to 3 | answered, with 1 or 2 meetings | refused |
| the same, clear of the band | no meeting | no meeting |
| a meeting beside that corner | could be named at 3.00000003 on a span of (0, 3) | on the span |
| a crossing at a smooth full knot inside a spline | refused | answered |

- **Smooth loops, 6,000 readings against a line** at 1e-9, half of them opened at the crossing and half elsewhere: 8 that main answers refuse here. All 8 lean by 1e-4 and cross twice, where 738 of the 762 beside them refuse with the loop opened elsewhere too. Their cure is written in a P2 row.
- **20,000 readings of drawn creased splines** (the last review's draws and its own search for the truth, with a family of joints bent by 0 or by 1e-9 to 1e-1): 258 more answered than on main before PR 11002 (194 by this change alone), none that main answers refused, none wrong. The search names 4 answers wrong (two draws, both orders), the same on main and here. In exact arithmetic each is a true crossing: both draws have two crossings inside one of its sampling cells.

## Whether a body reaches it

No body that a test builds. With a panic wherever the walk reads such a span, and another wherever the census finds an edge on a clamped spline closed on a conventional vertex, the fast rows of `topo`, `sweep` and `step-import` pass; with the first, so do those of `editor-core` and `profile`. Reading the code leaves one way in, not built: a STEP file's edge that is a whole marched loop, which the importer cuts at the edge's vertex into a clamped spline of one turn. That one is smooth at its seam.

## Rows

Seven new in `joint_rows`, and the threshold of half the escalation in `only_an_end_or_a_meeting_at_its_root_answers`. The changed files' rows pass at ε 1e-9, 1e-6 and 1.37e-12, and the rows on smooth and bent joints read three bands of their own.

| fault put in | rows red |
|---|---|
| the seam is no crease (main) | 2 |
| no bound across a full knot | 3 |
| a polish always held to its leg | 1 |
| a polish never held to its leg | 1 (`a_corner_in_the_gap_of_the_band_is_not_answered_over`) |
| the jump read as nothing | 4 |
| the jump left out of the closest pair's divisor | 2 |
| the jump left out of the window's sine | 4 |

The table is of `e48a4bf975e`, before PR 11002 was merged in. The rest is of the head, `9be71349dd7`, with main at `82d57db537c`: `curve_pair`, slow rows too, 751 of 752; the red, `two_arc_held_ellipses_through_one_point_meet`, is main's and has a row. Clippy with CI's features on `geom-brep`, `topo`, `sweep` and `editor-core`, tests included, the gates and the doc gate's workspace pass are clean. The counts of drawn readings are of `91c6ef7ba0d` or before, and were not run again after main came in.

Hosted on the head, default ε: `geom-brep` and `geom` 5,634 of 5,634 (52150672060), `topo` and `mesh` 7,742 of 7,742 (52150688896), `sweep` and `step-import` 3,967 of 3,967 (52150705986), `editor-core` and `profile` 4,978 of 4,979 (52150724659). The one red, `every_node_refusal_renders_within_the_budget`, is main's: a refusal's text of 81 words over a budget of 75 (`green/main-red-closure-yml-is-red-after-pr-11921-merged`).

## On top of PR 11002: a found meeting's stretch over a full knot

PR 11002 settles two pieces by a meeting already found where that meeting's window over them is proved. Its proof that the way from the meeting to the pieces is one stretch needs the tangents to turn continuously. That held there, since a run that might pass a knot where the first derivative jumps had no bound. A jump of the second derivative was and is no matter: the bound is the greatest over every knot span the run meets. With the jump a term, the way may now pass a full knot, so the proof is written again, for both (`curve_pair::walk`, "A found meeting answers for its stretch"):

1. `D(τ)` is the difference of the two points on the way, `(α, β)` the arcs to run, `m` the longer, `e` the escalation. `D′` is `uα − vβ`, at least `g·m` long, `g` the sine, and what the tangents' turn adds, at most `(K·m + J)·m`.
2. The basin is `g > 2K·span + 2J`. So what is added is under half of `uα − vβ`, and `D′` stays within 30° of it.
3. Let `P` be a point of the way. `P − D(0)` and `D(1) − P` both lie within 30° of one direction. So seen from `P` the two ends stand at least 120° apart.
4. Were `|P| > e`: `|D(1)| ≤ e` puts that end less than 90° off the way from `P` to the origin, and `|D(0)| ≤ e/2` puts the other at most 30° off it. That is under 120°. So `|P| ≤ e`, and the pair is joined to the meeting within the escalation.
5. Step 4 needs `|D(0)| ≤ e/2`, so **a meeting answers only where its own two points are within half the escalation** (`at_one_place`), and not the whole of it as in PR 11002. With the whole of it the way could reach `1.155·e`. The zero would do as well and is a stronger demand than the proof makes.
6. Over a seam whose two ends lie `δ` apart, by rounding, `|P| ≤ e + 2δ`.

**What the half costs: nothing found.** Against PR 11002's own head (`36de51e57ac`), in answers:

| | readings | answered here and not there | the other way | another number of meetings | wrong, there and here |
|---|---|---|---|---|---|
| that PR's 84,000 draws, 1e-9 | 56,000 | 6 | 0 | 0 | 0, 0 |
| the same, 1e-6 | 14,000 | 0 | 0 | 0 | 0, 0 |
| the same, 1.37e-12 | 14,000 | 0 | 0 | 0 | 4, 4 (the same, a closed curve's start read a turn on) |
| its second review's draws, 1e-9 | 7,200 | 42 | 0 | 0 | 0, 0 |

In 4 of the last a meeting at a crease, listed there with its kind undecided, is a proved crossing here.

## The tracker

- Closed: `boxfinish/an-endless-splines-seam-that-is-a-corner-is-no-legs-end`.
- Filed: `boxfinish/two-crossings-of-a-near-tangent-beside-a-smooth-seam-refuse` (P2).
- Part done: `onecopy/a-crossing-at-a-splines-crease-refuses-on-its-spread`. A wide corner that the other curve crosses both legs of still refuses.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_013QoYWWRt3U5Qouhg3jdzjw
