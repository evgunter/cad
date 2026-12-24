# Fix pass: a spline face's side is read at a point (PR 10817)

Two reviews of `57b00f41a38`, `p` and `q`, both APPROVE-WITH-FIXES, no MAJOR. **The proof, the certificate, the winding and every side held**: some 5,700 faces and loops read against an orientation known by construction, none wrong. What did not hold is what is said of the search, what a spent cap does to the check for crossings, and rows that cannot fail. Whole: `briefs/reports/review-pr-10817-p.md` and `-q.md`. Rows: `scalar/review-spline-side-p` @ `88e6bdf437` (three red on purpose), `scalar/review-spline-side-q` @ `50193d8a` (one red, ignored). Take the rows you need, reworded as you like.

## 1. A spent cap picks an answer (`p` 1, `q` 8)

`side_at`: a point that winds otherwise and whose certificate runs out is passed over, and the side already read is answered. A figure of eight of 20,000 segments reads `Crosses`, one of 40,000 a side. Where such a point could not be tried for the cap, the answer is `RanOut`. A loop that crosses nothing has no such point, so it pays nothing.
`RanOut` itself needs a row that requires it: said as `Thin`, every row stays green.

## 2. What the search misses (`p` 2, `q` 2 and 3)

"No miss is known" is not so, and neither is "what main reads is still read".

- **An edge with corners inside it.** A room 1 cm square in the side of a strip 1.9ε wide, the side one edge: `Thin` at 40 of 95 places. The search looks from sixteenths of an edge's parameter. To the search an edge's Bézier pieces are what its edges are to a loop, so look from them too.
- **A step that keeps time with the loop.** From 257 edges up every second corner is looked from, and on a gear those are all valleys: 256 teeth at a pitch of 3ε read `Thin` or `Positive` by the vertex the loop is stated from. Corners are looked from at the first level alone; let each level take the ones that the levels before passed over.
- `best` keeps corners among the four that are moved, and a corner does not move. Keep edges alone there.

Do these where they stay small, and take the cost table again: the ordinary faces, and one face of 256 edges at opt, a read and a refusal (`q` 10). If one does not stay small, leave it, and the tracker row holds the case. The row and the body then say which misses are known, with their shapes, and what main read of them.

**`Thin` says more than is known.** The search is not proved, so "none was found" is all it can say, and PR 2 will put it to a user. Name it for that, and let its doc and the public one say that the loops may be thin or the search may have missed. `LOOKED` and its kin decide where one looks: their docs say that they are part of the construction, and no cap.

## 3. Loops that cross (`p` 3, `q` 4 and 7)

- One closed edge that is a figure of eight reads a side set by where the edge starts, 10 of 20 each way, its lobes half a metre across. Main left it undecided. Looking beside each piece should show it; if it does not, look beside no fewer than some few places of every loop.
- A second lobe 4ε wide is not seen. That stays, as evidence and no certificate, but the module docs, `clear_point`'s "is what tells a loop that crosses itself" and RESTFRONT's row all claim more than that. Say what is looked at: the points at one level, half way to the rest of the loops.
- `Crosses` is also said of a ring outside its outline, which crosses nothing. What is known is that the loops bound no one region. Name it for that, the public one with it.

## 4. Rows that can fail (`p` 4, `q` 1 and 6)

- **The rule has two homes**, `stands` for the search and `past` for the certificate, and `closing_off` spells it a third time. So the search hides whatever the certificate gets wrong. One function over the scalar, asked by all three.
- **Then rows of the certificate itself**, at places given to it and not found: yours that you hold as a patch, with points off the sheet; the same of a joint's closing.
- No row holds: the crease guard in `spot`; the seam's tie in `winds_round`; the shift in `hull_over` (its old row, `the_shift_between_held_and_chart_coordinates_rounds_outward_at_a_bracket`, went with no successor); a wound band thinner than the band; a chart of no area (`p` has a row for the last two).
- `a_loop_past_a_closed_channels_seam_reads_its_side` does not redden under its own "Breaks if". Give it the words that are so.

## 5. The proof's words (`p` 5, `q` 5 and 9)

- **A vertex** may stand ε off its edge's end, and that ε off the sheet. A point of a loop that could be carried over `q` is within ε of the normal line and as high as it stands, so `√2·ε` off for an edge and `√5·ε` for a vertex: 3ε holds, and the sentence that says why does not. Settle what holds a vertex at the code, and name it.
- **The premise** fails on a sheet that curves within a few ε, that comes that near to itself, or that folds. Say what the certificate does there.
- **The rounding.** Nothing asks a spline for its stored extent (`geom/src/cover/stored.rs:144,173`), so "no admitted run meets it" is held by the session box at the finish, and for a net that reaches far past its own face by nothing. The row's `admitted` names the wrong bound. Say this, and put a line on `work/oneround/splines-and-approx-surfaces-list-no-stored-lengths.md` that this reader rests on it.

## 6. What reads the answer

- `props/quad_lane.rs:2120` tells a user "or a chart that folds", which is no cause now, and leaves out the three that are. `loops.rs:125` drops the cause: carry it if that is a few lines, else the text covers all of them.
- A folded face **with a ring** was refused a volume on main and is not now (`p`, claim 8). The body says so.

## 7. Twice in the crate

`piece_length`, `FINEST_PIECE`, `MOST_PIECES` and the ellipse's bound stand in `loop_winding/turn.rs` and here alike. One home for each.
The planar reader keeps its own search in this PR. `the-search-for-a-loops-point-misses-pockets-and-moves-with-the-first-edge` gets a line: `clear_point` could serve it, once it no longer moves with the first edge itself.

## 8. Small

The slacks that decide get names: `inside`'s `1e-12`, `tie`'s, the corner's `1 − 1e-4`. `HALVED` names two things. The timings in `.config/nextest.toml`: dated, or out.

## 9. The body

Rewritten in place: points 1 to 3; the 21 faces, as you corrected them; the face count and the mutants, with the head that they were taken at, or taken again. Take again the mutants of what you change here.

## 10. Then

Merge main once. **PR 10675 (the cylinder) is about to land. If it is in, `LoopWindingRead::RingRun` has lost its last asker but yours: it goes with you, with `refusal_routes.rs`'s line and DESIGN's words.** If it is not in, leave it, and that PR takes it out.
Run what your changes can break and what can tell you something: the fast sets of `topo`, the slow rows of `spline_trim`, `clear_point` and `loop_winding`, clippy, the gates, the doc gate. PR 2 waits for this. Report the head, how each point ended, what is red and what has not run.
