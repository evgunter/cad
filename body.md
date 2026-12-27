This carries on #11050, whose branch stands as it was: its commits are here unchanged, with main merged on top, one file of rows, its two slow ones on the list, and one tracker row. **#11002 lands after this one.**

**A pair of edges could lose a meeting, or answer over a box where one of its members does not.** When `curve_pair::meet` polishes a pair of points and the pair lands within the band of a meeting already found, it takes the pair for that meeting and reads nothing more. That is right only if nothing else is there to lose. Now it is taken for that meeting only where this is shown.

**One example.** A polyline starts on another edge, folds back within a tenth of a micron and crosses it there. Main answers with the meeting at the start alone. Here the pair refuses, and says that it could not tell. Of 16,000 readings of drawn folds main loses such a crossing in 138 at ε = 1e-9 and in 464 at 1e-6, and this branch in none.

**Letter H, dual.** Every pair with a spline or spiric edge goes through this, and every conic across another's plane.

## What was wrong

1. **The pair may belong to other pieces.** A polish that ran from one meeting's pieces into another's ring settled those pieces unread. The snap to a span's end strays as well: on a loop it takes the end nearer by parameter, which can be another point.
2. **The ring was asked about the pair's first point alone.** A pair whose first point is at a found meeting and whose second is 9 mm off was taken for that meeting.
3. **Over a box, a member's pair is not the box's.** A box's polish lands at one place, and its member's as far off as the gap over the sine. So a box could answer one meeting with nothing open where members refuse.

## The rule

- **A pair stands for its pieces** (`walk.rs`, `strayed`) where its window's basin is proved, or its pieces hold no two points within the zero, or whatever they hold is one stretch with it. Otherwise the pair as polished, before the snap, is tried. Then the pieces are cut finer, and at the band's own size the pair of spans refuses, still listing the meeting that the strayed pair stands on.
- **A piece that holds a crease is cut at the crease's knot** (`Piece::halves`), and not at its middle. **A polish that runs over a corner is held to its pieces' own leg** (`Read::on_leg`), and ends at that corner, which can be the nearest that the leg comes to the other edge. This cures the last review's major finding: a leg could settle with its corner unread, a few zeros off the other edge.
- **A ring holds a pair only where it holds both its points** (`Seat`).
- **Over a box, a ring holds a pair only where it holds every place a member's can lie** (`Seat::members`). Where nothing bounds that, the ring is open, and the box does not certify. At a point scalar a pair is charged nothing, since it is its one member's own.

**What a reviewer should attack first**: the second proof in `strayed`. Run both parameters evenly from the pair to a meeting of its pieces. The two points then part by no more than the greater of the pair's gap `g` and the zero, and how far each carrier stands from the even run along its own chord: `A·w²/8` over `w` of its parameter, `A` a bound on `|C″|` there, or half its arc's length, however it turns. The code asks `far − zero − g − Σ min(A·w²/8, l/2) > 0`.

**What still asks about one point**: a closed form's root (`Found::offer`, from `read_placed`). It is a solved point of both curves, and no search ended there. It is not shown that it needs no more.

## What the merge with main changed

Main asks each one-sided test how it is used now. Both proofs ask by `OneSided::prunes`: a box that shows one goes the short way, and one that does not goes the long way with nothing said, though some members show it. That is right only where what a box shows is so at every member. So it is drawn, over boxes against their members, with a truth of their own for the two proofs (`walk/member_rows.rs`):

| row | boxes shown, in a long run | contradicted by a member | with the rule spoiled |
|---|---|---|---|
| a strayed pair stands for its pieces | 1,936 of 20,000 | 0 | 8,958, an undecided proof taken as shown |
| how far a member's pair can lie | 12,317 of 20,000 | 0 | 7,683, nothing bounded taken for no charge |
| `meet` of a line that ends on an ellipse | 1,130 of 3,000 | 0 | on main, 35 of 1,255 hold a member that refuses, and 24 of them would certify |

The first two compare whole records too. The third compares the answers: on main as here a member's record can differ from its box's. The walk's own answer cannot show the claim: beside a meeting its `Clear` readings lie in the band and are on the record, so none of its boxes there answered with nothing left open.

The other changes are of form: places set aside go by `OpenRuns::passed`, with why, and a candidate is read in main's order (ring, window, keep).

## Drawn against main

**This branch at 98554cc9066 against the main that it had merged, aaf184d809f**, by the harnesses of the two reviews as they stand, whose truth is found without the walk. What came after is rows, a tracker row and main. Both orders of each pair.

| draws | readings | main answers | here | refused here, answered on main | the reverse | wrong on main | wrong here |
|---|---|---|---|---|---|---|---|
| creased polylines, five families, 1e-9 | 40,000 | 6,782 | 7,821 | 405 | 1,444 | 5 | 0 |
| the same, 1e-6 | 40,000 | 6,304 | 7,234 | 469 | 1,399 | 10 | 0 |
| the same, 1.37e-12 | 40,000 | 6,531 | 7,566 | 356 | 1,391 | 0 | 0 |
| nine families of #11002's review, 1e-9 | 5,400 | 3,181 | 3,202 | 7 | 28 | 0 | 0 |
| the same, every polish at a random place | 2,340 | 265 | 261 | 36 | 32 | 2 | 0 |

Wrong is a meeting lost, doubled, misplaced, or a place in the band's gap answered over. Of main's 17, 6 lose a meeting. The folds:

| folds, 16,000 readings an ε | main loses | main answers rightly | here |
|---|---|---|---|
| 1e-9 | 138 | 0 | all refuse |
| 1e-6 | 464 | 2 | all refuse |
| 1.37e-12 | 0 | 0 | all refuse |

**What is refused that main answers.** Of the 1,230 polylines, main answers both orders in 759, so it is mostly right there, and this is a cost: legs of a few zeros, which stand undecided beside a meeting. The gains are over three times as many.

**The two leads from #11050's comments.** The crossing 2.8e-4 m from a common start (draw 20068) is not lost: both meetings are read with the walk's own steps, as on main, and with every polish at a random place the pair refuses in both orders. Of the four draws that were refused on `OneStretch`, three answer in both orders. Draw 2148 is refused still, on `SpanRead::EndChord`, with both of its meetings listed. Main answers it. Its first leg is twelve zeros long.

**A refusal can list fewer meetings than main's** where the walk ends at its budget: the last review saw four such readings. What is listed is read on both spans.

**Measured on #11050 by its own lane**, at earlier heads, and not again: 144,000 lines beside a conic at three ε, none refused that main answers; 9 % more time in `meet`; over a box, 6,870 of main's 7,175 closed on ends aimed at a shallow ellipse, 296 of the 312 held open with members that all agree (`work/attempts/a-found-meetings-ring-charges-a-pair-held-at-an-end-for-places-past-it.md`, P2).

## Not in this PR

- **A strayed pair's arc is charged whole at its fastest leg**, sound and too much: the last review counted 71 refusals in 16,000 readings by it, before its major finding was cured. `work/attempts/a-strayed-pairs-arc-is-charged-whole-at-its-fastest-leg.md` (P2).
- **A box joins two span ends that a member keeps apart, and certifies.** Main does it alike. `work/attempts/a-box-joins-two-span-ends-that-a-member-keeps-apart.md` (P1); its cure belongs with #10980.
- **A piece that passes in the band's gap can settle unread** where its polish ends at a found meeting without leaving its own leg. It was shown with a polish put there by hand, and no draw above shows it. `work/attempts/a-piece-that-passes-in-the-bands-gap-is-settled-unread.md` (P2).

## Rows

Each part of the cure undone by hand turned a row red on #11050, by its lane. The rows new since its last review, each with what turns it red:

- `joint_rows::a_corner_in_the_gap_of_the_band_is_not_answered_over`: a leg's polish read where it ran over the corner.
- `joint_rows::a_corner_within_the_zero_is_not_lost`: a leg settled for standing off by less than the zero.
- `walk::tests::a_pair_is_charged_for_the_bend_of_its_pieces_and_no_more`: either charge counted at a part of itself.
- `walk::member_rows`, three: the spoiled rules above, each seen red here. With no charge at all, the second and the third are red, and `found_meeting_rows::a_box_is_open_where_its_own_pair_is_in_the_ring_and_a_members_is_not`.

## Runs

On 3e1aeefd986, with main merged at 5ad9b6fdee7:

- Hosted, the fast sets of `geom-brep`, `geom`, `geom-core` and `profile` pass (8,441 rows). Of the 710 rows of `curve_pair`, slow ones too, one is red: `two_arc_held_ellipses_through_one_point_meet`, main's, with the same message there (`work/green/main-red-two-arc-held-ellipses-refuse-a-pose-their-list-does-not-hold`).
- Hosted, the fast sets of `topo` (7,224 rows), `sweep` (3,331) and `editor-core` (3,895) pass, on the commit before, which differs in the member rows' file alone.
- Clippy over `geom-brep`'s tests, and every gate.

The slow rows outside `curve_pair` were run by #11050's lane at an earlier head, and not again: its nine reds were main's.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_013QoYWWRt3U5Qouhg3jdzjw
