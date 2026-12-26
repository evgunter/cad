# Re-reading of M1, PR 10651 at c91d3edd81

**Verdict: M1 is closed. The PR as it stood has another MAJOR, `cut_deep`, which drops real crossings.** A one-line trial fix in a scratch
copy left none in any draw. Old = 4f54eab5d0, head = c91d3edd81. Judge: my own, exact roots at 60 digits, checked against a brute sign
scan (400 corners, 0 mismatches).

## Findings

### MAJOR 1. `cut_deep` places the two crossings a turn out, and they and the touch are lost. Demonstrated

crates/geom-brep/src/curve_pair/pose.rs:4075-4093, used by `subdivided` at 4026-4047.

- `Touch::clear` may be a whole turn from `Touch::at` (half_angle.rs:293-298: "a reader names them about `at` first"). `cut_deep` does not
  name it, so `t.at + (clear - t.at) * share.sqrt()` has a turn too much. Both crossings are placed where the curves are not, and drop out.
  `subdivided` has put them in the touch's place, so nothing is left.
- It needs a walked ellipse sweeping more than about 5.5 rad, and the touch near its start: the walk's last piece runs up to about
  0.39 rad past `mid + pi`, and `at` alone is brought back by the turn.
- The touch arm bounds the lobe between the two crossings by eps. Nothing ties that lobe to the corner.
- `cut_deep` is in no version on the local origin/main (546ee65d11f), so this PR brings it. 4f54eab5d0 has it too. I did not run main.

Inputs (A = a b centre r sweep; E = a b centre p q tilt t0 t1), eps 1e-6, through `on_record`, wrong at `f64` and at a box of no width:

1. Ellipse x ellipse, shared ends `10`. Excused; the curves part by 44.6 eps between the corner and the crossing, 74,751 eps away.

       E -0.8914687768644554 0.055806346169654325 -0.9417398992832863 0.04139745415725252 -0.8552694468076942 0.3367273877270409 0.36476098286646563 0.21885658971987937 0.7883784949080206 -2.234659704184931 3.87732137182449
       E -0.9417398992832863 0.04139745415725252 -0.8133537461184214 0.09368155679191784 -0.9009056027118242 0.2839814488459423 0.2067993882340053 0.31019908235100796 2.217368903741046 2.5275166926154413 2.996769330687522

2. Ellipse x circle, no shared vertex (run at `f64`). Said to meet nowhere; they cross twice, 0.394 eps deep between, and run 17,740 eps apart.

       E -0.958445723290999 -2.165626855507607 -0.9654857754489197 -2.256837456090626 -1.3550557548382551 -1.6395619299471416 0.7767057292540259 0.23301171877620777 2.0191484906295036 -2.5529747824346956 3.5080413164177173
       A -1.0131968492027903 -1.9358401983508133 -0.9730327040937345 -2.3073048068740474 -1.5244838497613127 -2.179026117490635 0.5661746976049092 -0.6725217329869573

3. The first candidate, circle x ellipse, shared `00`; crosses 4,337.66 eps off after a lobe of 0.309 eps (within the ruling by itself).
   Named at an ellipse stop of 5.2 and below, excused at 5.5 and above.

       A 0.4124258324321939 0.5691441326538493 0.33452656422814236 0.6013710915354703 -0.16326793191412864 -0.7121691569167782 1.404701870395826 0.060023363105030474
       E 0.4124258324321939 0.5691441326538493 0.4125406040076934 0.5690917988073142 -0.2311683827259878 -0.7050151871676438 1.4047015291580953 1.474936605616 1.7261407108271305 -0.6001401956180252 5.682958290710814

Trial fix: at the head of the closure, `clear = t.at + (clear - t.at).reduce_periodic_centred(T::tau())`.

| draws | pairs | head wrong, f64 / Interval | trial wrong |
|---|---|---|---|
| touches passing by up to 1.1 eps at the head of a long sweep, corner elsewhere or none; eps 1e-6, 1e-9, 1.37e-12 | 37,500 | 65 / 29 | 0 / 0 |
| lobes of 0.05 to 50 eps at the corner, near-equal bends, long sweeps, circle x ellipse and ellipse x ellipse; same eps | 72,000 | 19 / 10 excused beside a crossing, lobe at most 1.51 eps | 0 / 0 |
| two shared vertices, near-full turns; same eps | 72,000 | 6 / 4, lobe at most 0.76 eps | 0 / 0 |

- In the first set the curves part by up to 3.9e12 eps between the corner and the dropped crossing.
- In the second no lobe above 2 eps was dropped. The one above 1 eps is 1.507 eps, at 1.37e-12.
- No draw showed a second route to a dropped crossing: the trial took every one away.
- The trial moves some near-tangent corners between excused and refused. At 1e-9 I read these: 1 at `f64` and 6 at `Interval` become refusals
  with no crossing past 10 eps on the spans (the second root is just off a span), and about a dozen refusals become answers.

A test needs a sweep above 5.5 rad and a touch near the start. Input 2, with no shared vertex, is the plainest.

### MINOR 1. The circle x circle arm of the M1 fix is pinned at one tolerance only. Demonstrated

pose.rs:3949. Old rule back in that arm alone: the three new tests stay green at every eps and seed, and so do the profile suite at 1e-9
and 1e-6 and the geom-brep plane rows (48). At 1.37e-12 one row goes red,
`rejections::every_row_shows_the_differences_it_lists` (`a_joint_at_a_crossing_of_near_concentric_carriers_is_a_corner`).
The hole is real: 4,000 arc x arc boxes give 44 wrong at 1e-6 and 131 at 1e-9, up to 574,605 eps off. The new tests box only the
leg's far end (`judged`, crates/profile/src/plane_differential.rs:488), which moves no arc's carrier. Boxing the vertex or a radius would pin it.

The ellipse arm (pose.rs:3632) is pinned by nothing, but it hardly matters: over 12,000 boxes the old rule differs on 5, one of them a crossing, 10.29 eps off.

### MINOR 2. Ordinary corners refuse over a box, and the row says none does. Demonstrated

work/ovoid/the-plane-reader-refuses-corners-and-pairs-that-seg-answers.md:51 ("None is an ordinary corner"); also pose.rs:970 and
crates/geom-brep/README.md:531, which speak only of corners near a tangent.

- A line of length L at 45 degrees to an arc of radius r refuses (`PairGap`) once the half-width passes about 0.18 eps x L/r. For r = 1,
  legs of 1, 0.1, 0.01, 0.001 refuse at 0.3, 0.03, 0.003, 0.001 eps. `seg` is clear on all of them, and the old head excused them.
- Corners at any angle, half-width 1e-3 eps: 614 of 3,958 that the old head excused are lost at 1e-6, 616 of 3,961 at 1e-9, 676 of 3,758
  at 1.37e-12. There, 236 of 3,773 go at 2 ulp and 42 of 3,804 at no width. Nearly all have a line.

They refuse loudly, so nothing is unsound; the stated cost is too small.

### NOTE. pose.rs:954 runs well past the page's line width.

## Question 1: over boxes, is a corner still excused that crosses past its band?

**Not by M1's mechanism.** What is left is MAJOR 1.

| draws | excused by the head | crossing outside the two classes: head | old |
|---|---|---|---|
| single corners, 300,000 boxes, 3 eps | 145,556 (765,986 members judged) | 0 | 3,931 more boxes |
| aimed, crossing 5 to 300 eps off, 54,000 | 17,764 | 0 | 1,685 |
| two shared vertices and near-full turns, 72,000 | 26,936 | 4, all `cut_deep` | 926 |

In the first row 6,456 were touches and 6 within the stored rounding. No panics. Both of the earlier review's M1 inputs now refuse
(`PairGap`), through the sketch and the record.

## Question 2: `f64` against 4f54eab5d0

**No verdict changed.** 720,000 single corners and 72,000 of the two-vertex and near-full kind: every answer has the same text but one, where both refuse
and a different undecided reading is named. Of 502,936 excused, 83,808 were judged: 3 cross, all by `cut_deep`, in both versions.

## Question 3: do the new tests go red under the old rule?

**Yes, all three**, with the old rule back everywhere, and also in line x conic alone: `a_boxed_corner_off_its_arc_is_not_the_corner_alone`
(in_one_plane_rows.rs:1824), and `a_joint_that_the_instance_excuses_has_no_crossing_but_its_own` and
`a_corner_in_a_box_that_crosses_beside_itself_is_not_excused` (plane_differential.rs:380, 419) at 3 eps x 3 seeds. At the head all are green.
Circle x circle or the ellipses alone: MINOR 1. The head passes the profile suite at all three eps (131 and 905 tests).

## Not run

The full geom-brep and workspace suites (the slow `curve_` suite was started and stopped); clippy, fmt, the gates; topo's use of the
reader; tilted planes; boxed sweeps and ellipse angles; `Sym` and dual scalars; the row's own table; main itself; any test with the trial fix in
(only my draws); the lane's own fix, which I have not seen.
