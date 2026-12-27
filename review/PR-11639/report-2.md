# PR 11639, second look

**Verdict: APPROVE**, on head `1757f3ad55`, once the lane's suites are green. I did not run them.

The first report's MAJOR is cured. The head between, `5ad5e6ec09`, had a new
one (below), cured in `1757f3ad55`. No finding is open. The notes are for the
PR's text and for later.

"Main" is `d5627c4755`, the base of `5ad5e6ec09`. `1757f3ad55` has a newer main
merged in, and I compared it with the older main's results.

## The new MAJOR, found and cured (sure, demonstrated)

On `5ad5e6ec09`, a loft whose seam turns from convex to concave, cut by a box
and united, refused: "whether two edges meeting at a vertex on one curve are one
edge is undecided". Main builds it, with its vertices.

| ε | lost of main's results on ten lofts | |
|---|---|---|
| 1e-9 | 29 | all of them on three lofts, each with a turn |
| 1e-6 | 31 | the same three |
| 1.37e-12 | 21 | the head's run stopped before its end |

`rectangle_to_split_circle(-30.0)` is one of the three. The join asked whether
each row touches along its whole length. The whole-edge fold answered in the
band, and `joinable` passed that on as a refusal. One operation at a time was
not affected, only the union.

**The cure reads right.** `geom_brep::touches_throughout` takes the fold first.
Where that is in the band, one definite corner at any station answers "no", else
it refuses as before. My witness is green at all three ε. The lane reports the
whole loft set as main's, line by line; I did not repeat that.
`a_body_with_a_turned_seam_is_cut_and_united` holds two such lofts in both
operand orders. I read it and did not run it.

**Can a crease be missed between stations?** Not into a wrong join, by reading.
"Touches" is answered only where the contact reader proves it over the whole
span. If that reader finds a crossing the stations missed, the fold is `Mixed`,
which is "no". If nothing decides, the join refuses.

## The draw again: main against `5ad5e6ec09`

| ε | cases on both | refused, now builds | built, now refuses | volume moved | census moved |
|---|---|---|---|---|---|
| 1e-9 | 2259 | 248 | 0 | 0 | 1 |
| 1e-6 | 720 | 95 | 0 | 0 | 0 |
| 1.37e-12 | 444 | 25 | 0 | 0 | 0 |

- **The one census is a gain.** The mirrored three-leg pipe, met with `nib2`,
  has one edge and one vertex fewer (E9 V6 for E10 V7), at an equal volume. Main
  left a smooth joint in two rows.
- The rest differ in stored descriptions, joint verdicts or which refusal. No
  refusal on this head names a shared row, and none is the join's.
- No row is untrue, lifted or off its edge. 800 sums of parts against wholes
  agree (522, 180 and 98).
- 1.37e-12 is partial: my time limit stopped three of its eight shards on this
  head. The other two ε are complete. As before, they ran without the shells
  and on four bodies only.

On `1757f3ad55` I ran the reunions of five bodies again at 1e-9 and 1e-6, and
part of them at 1.37e-12: every census is the earlier head's and main's.

## The joining rule, from both sides (on `1757f3ad55`)

**Rows that should join.** I split every shared row of 24 bodies at seven
places and joined it again, at 1e-9:

| | main | PR |
|---|---|---|
| whole again | 850 | 1284 |
| left split | 414 | 4 |
| join undecided | 1 | 1 |
| split refused | 37 | 13 |

Nothing that was whole on main is anything else on the PR. Every smooth seam
joins: round and rounded lofts, straight and curved, round, square, rounded and
D-shaped pipes. So do creases that dip to 1e-7 in the middle, die at an end, or
turn elsewhere. The four, and the undecided one, are main's too (note 1).

**Vertices that should stay.** All stay: the turns of three lofts, cut and
united by six boxes on `5ad5e6ec09` wherever it answered; and a boss or a notch
on the joint, or with an edge along it, five places on two bars. With the boss
taken off or the notch filled, the bar is whole again wherever main's is.

**Rows of two families.** By reading: they answer "no", since the two edges are
compared on one wall at a time. I built no body with two such smooth rows.

**Mixed joints.** A swept half united with a half glued from a bar and a bend
joins as on main. In the order glued, then swept, it refuses on both trees: an
older fault, "the shared row's image is not the edge", not looked into.

**Files.** STEP files written on main with a joint left split (12 files, four
pipes) import with the joint whole. None refuses at check 11.

## `repin`

The new text holds in what I tried. Partial revolves of a tube with a rounded
edge (0.9, 2.5 and 4.4 rad, native and read back) store both smooth rims as
tangencies. Their shells, and moves of either end, build with the same census on
both trees. So do rims where arcs of nearly one radius meet (0.25 and 0.25 plus
1e-3 to 1e-7): those that build store no row, and their end moves and shells refuse on both trees.

## The first report's findings

| | |
|---|---|
| MAJOR 1, the square bar | cured, both operand orders, three ε |
| MINOR 2, loop joints | cured: no wrong verdict in the pipes' draw, 413 results with one on main |
| Note 3, `placed` replaces and does not check | stands, harmless |
| Note 4, the axial door | answered, above |
| S1, S4, S5 | answered |
| S2, a second call kept by hand | the texts now say so; still by hand |
| S3, two copies of placing; S6, a test on `Debug` strings | stand, not blocking |

## NOTES

1. **A crease that goes flat and stays on one side can keep a vertex** (sure,
   older than the PR). Split a row within the band of the end where its crease
   dies, and it stays two edges, on both trees. DESIGN `[topology.conventions]`
   says that such a stretch ends no edge. The PR asks "touches throughout" where
   DESIGN asks "changes sign". It loses nothing of main's, but a row is wanted.
   I reached it only by splitting there by hand.
2. **The PR body is behind.** "No body I built reaches [the join] with a shared
   row" is no longer so: the square bar and the split joints both do. "All four
   tests" are five. The suites' results are still named for `5ad5e6ec09`.
3. **One cost may be low.** `a_joint_splits_anywhere_along_it` took 4.8 s here
   on a busy box, against an entry of 2.8 s; it joins now as well. The other two
   match (14.3 and 30.3 s).

## Run, and not run

Run: `probes-2.patch`, which holds the first patch too and applies to
`1757f3ad55`. The witness is
`review_11639_2::a_turned_loft_cut_and_united_is_the_loft_again`, about 4 s. The
author's five pipe tests pass at 1e-9 on `5ad5e6ec09`.

Not run: topo's, sweep's and geom-brep's suites, clippy, `Interval` and duals,
the demos, and the full draw on `1757f3ad55`.
