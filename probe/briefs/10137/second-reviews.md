# PR 10137: the two second reviews, as delivered

Review 1 (branch review/readers-1), its reading of the body, then review 2 (branch review/readers-2).

# Second review of PR 10137 at c911669b1 (whole change against main) — verdict: APPROVE-WITH-FIXES

Without point 7 (the body), as agreed. No `f64` verdict turned in anything I built, and the direction is taken only where it joins both vertices. The fixes are A (F64's argument has a limit it does not state), B (claim 5 is not true as framed) and C (one production change has no row). Probes: `review/readers-1`, commit 28fd3e16a (never-merge; not rebuilt after I dropped the mutant switches).

## Claim 1 — the first review's findings, one by one
- **M1** (base-decided pairs undecided at head): partly cured, the rest accepted. The miss is now charged per end (`census.rs:550` `on_line`), so the start's readings are uncharged. Same search: 2,694 lost near a threshold (was 6,258), none clear of thresholds.
- **M2** (`miss/s` no bound on chord against held): argued down at `census.rs:7575-7584` ("the two lines the edges are read on"), and the row now checks against the exact lines (`segment_fuzz.rs:490`). I accept it for the enclosure. I do not accept it for F64: see A.
- **M3** (all-straight loop on chords): cured for the boundary pass (`containment.rs:1311`; row red with the chord). The ray walk still reads the vertices' polygon: see B.
- **M4** (tie, tilt cap unpinned): cured. My three rows are in `certify`, and each dies with its mutant on this head. `span_reach`'s share is still unpinned.
- **M5** (`one_line` "one `u` more"): cured; the doc now says `h·θ` is uncharged and why.
- **N1** (three readings of one edge): partly. The module lists two stored readers; see B.
- **N2** cured (`edge_links`). **N3** moot (the ruled face is back on the chord, on a row). **N4, N5** stand. **N6** moot. **N7** stands (Style 8).
- **Style**: 1, 2, 3, 5, 6, 7, 8, 9 cured; 4 rewritten and fair; 10 and 11 stand (11 improved by `on_line`).

## Findings

**A — MINOR, demonstrated, sure. The two lines are not "one" to a crossing reader at a small sine (claim 3).**
`rv_base_against_head_crossings`, 400k pairs through `crossing_reading`, chord against stated direction of the same two edges, both decided and opposite:
| angle between the edges | flips | where |
|---|---|---|
| 1e-4 .. 1.5 rad (two runs) | 0 | — |
| 1e-5 .. 1e-3 rad, edges ≥ 1 cm | 47 | all 600 m or 1000 m out |
| 1e-7 .. 1e-5 rad, edges ≥ 1 m | 665 | from 30 m out |
- Hundreds of the flips are pairs placed clear of every threshold (gap 0 or half a zero).
- F64 (`predicate-dimension-audit.md:2806-2812`) says a member on the other line "reads nothing that the box's reading does not hold". Here a box on chords and a member on its planes decide a crossing oppositely.
- The regime is the one `work/censusread/a-crossing-read-…-small-sine.md` already calls wrong on main, so the head is not worse against the truth. What is missing is the limit in F64, and in that row the fact that the two readings also disagree with each other there.
- I found no reader that asks a different question of one line than of the other.

**B — MINOR, by inspection, sure. Claim 5 is false as framed: most stored-line and chord readers are unnamed.**
- `boolean/overlap.rs:533` `half_plane` reads the stored carrier, and is handed a point that `edge_witness` now takes off the course (`overlap.rs:440`). The point can stand off the stored line by what the two lines differ.
- `census.rs:8384` `curved_edge_at` takes `curve.carrier().deriv(t)` with a `t` that `curved::read` found on the course. Harmless for a line (its derivative does not depend on `t`), but it is a parameter of one line handed to the other.
- `containment.rs:801` `polygon_walk` and `:2053` `ray_crossings` walk the vertices' chords for in or out.
- The test at `census.rs:27993-27997` hands a stored `t` to `edge_halves`, which now reads the course.
- Beyond these, about 200 `as_line()` / `Curve3::Line` sites in `topo` and `sweep` (`boolean/mod.rs` 17, `reduce.rs` 14, `replace_face.rs` 14, `injective.rs` 10, …) are in no list. The module names two (`straight_edge.rs:22`), the README four.
- Checked and consistent: `meetings`, `face_cone`/`edge_halves`, `curved::read`'s other consumers, `FaceBoundary::courses` against `stored_spans` (the kept split parameter is stored-on-stored). A sub-agent traced these; I verified the two mixes above myself.

**C — MINOR, demonstrated (mutant), likely. `edge_cover`'s change (`session_box.rs:314`) has no row.**
Reverting it passes all 6,052 `topo` ci tests, the seven `certify` rows, the flush-union row and the box-on-chords row. It is also not a reader of a direction: a straight edge's cover no longer holds its stored line, which `line_passes`, `stored_spans` and `half_plane` still read, by up to the band's zero where that line is not the chord. I did not trace a consumer that this breaks (unsure).

**D — MINOR, by inspection, likely. The miss is dropped at the door (claim 4).**
`carrier_read` (`straight_edge.rs:72`) returns the line and `(0, length)` and no miss; `LoopEdge::Straight` readers ignore it too. Only `EdgeGeo` carries it. Every `carrier_read` consumer reads `line.at(length)` as the end. That is rounding of the vertices' own size, as the old argument had it, but nothing at the door says so. Of the mutants, "miss zero" and "miss at the wrong end" die only in `segment_fuzz.rs:490`.

**E — NOTE, measured. Claim 6 holds on what I built.** Sixteen unions (a skew block with four bricks: through its side, flush with its top, on its floor, a millimetre thick; at home, turned, 600 m out, and scaled to millimetres far out). Head against "every edge on its chord", "no planes' direction", "stored carrier at the door" and "old cover": records identical in all 64 comparisons (1,658 to 6,915 verdicts each, no escalation), results equal to 5.7e-14 m, one ulp at 500 m.

**F — NOTE, measured. Claim 2 holds.** 200k pairs of planes, 1.5 rad down to 1e-9, 0 to 1000 m out:
- taken at `f64` / `Interval`: 99 % / 99 % at 1.5 rad, 75 % / 60 % at 1e-2, 42 % / 32 % at 1e-5, 24 % / 14 % at 1e-7, 3 % / 0.01 % at 1e-9;
- where taken, the line passes the second vertex within the miss plus two roundings;
- `Interval` never took it where `f64` did not; `run_along`'s two readings never came apart.
- A zero-length edge and a box over zero length fall to the chord (NaN, as before). Coplanar is by the description (row red with "any two plane faces").
- Mutants: chord, held-regardless, tie, tilt cap, rounding bound, ×1e6, no `run_along`, unclamped `run_along` each die in a named row. `run_along` clamped to zero passes every PR row and all of `topo`, and is loud only in my probe (`meet_readings` panics), so the clamp is pinned from above only.
- Over `Sym<Interval>` I ran no search of my own: the PR's rows and their mutants only.

**G — NOTE, measured.** The flush-union row (`editor-core`) is red with the chord, with no `run_along`, and with the stored carrier at the door, as it says. The box-on-chords row (`topo`) is red with held-regardless and the tie, and passes with the stored carrier at the door.

## Style
Most important: 1, 4, 6.
1. **Q1, sure.** One course has four holders, each computed apart: `EdgeGeo` (`census.rs:2859`), `LoopEdge::Straight` (`containment.rs:1489`), `BoundaryEdge.course` (`face_boundary.rs:51`), and `carrier_read` afresh at every call. `face_cone` calls it and then `edge_halves` calls it again for the same edge (`census.rs:2200`, `:2248`), a `choose` each time. This is the second copy the brief asks about.
2. **Q1, likely.** "An edge's two end points" is spelled in `straight_edge.rs:52`, `census.rs:2842`, `curved::stored_ends` and `half_plane`'s closure.
3. **Q1, likely.** The integration row's `on_chords` re-derives `planes_direction` by hand, since the door is `pub(crate)`.
4. **Q2/Q7, sure.** "A pass whose caller keeps the parameter reads `stored_spans`, any other `courses`" (`face_boundary.rs:64-80`) is held by a comment. Both return the same type, so the wrong one compiles. B's two mixes are this class; look at every `(Curve3, (T, T))` pair.
5. **Q3, likely.** The box-on-chords row tries two motions at ordinary angles, so it cannot see A.
6. **Q4/Q5, sure.** "An edge stores the chord between its vertices" (`geom-brep/README.md:1111`, `straight_edge.rs:4`) against "The line it stores may stand off them by up to the band's zero" (`session_box.rs:299`). Both are new in this PR.
7. **Q5, sure.** `straight_edge.rs` calls itself "the one door" and lists who reads the stored carrier instead: two of many (B).
8. **Q6, likely.** `certify.rs:5208` "owed a re-posing" has no row. The small-sine row says of its own table "nothing on main re-takes".
9. **Q7, unsure.** `edge_cover` still computes the carrier's cover for a line, only for its error, then discards it.
10. **Q7, unsure.** `point_in_loop_projected` checks `verts.len() < 2` after the boundary pass has read the loop (`containment.rs:1898-1903`).
11. **Q6, unsure.** The README paragraph "Which way does a straight edge run?" is new text on a design page. I did not check whether it needs Ev.

Questions exercised: Q1 (asked first, by reading and by the call-site list; the `rg` prose patterns not run), Q2, Q3, Q4, Q5, Q6, Q7. Q8 partly.

## What I ran
- **Measured:** the crossing search at four angle ranges (ε 1e-9 only); the planes probe; the sixteen-union comparison under five builds; 17 env-switched mutants against the seven named `topo` rows; five of them against all of `topo` ci; eleven against the seven `certify` rows; six against the flush-union row.
- **Read:** the whole diff against a8726a0f7; `straight_edge.rs`, `line_along`, `run_along`, `line_through`; the census, containment, overlap and face-boundary changes; F64; the six rows filed; the style brief again.
- **Read by a sub-agent, spot-checked by me:** the parameter hand-off audit in B.
- **Not done:** point 7; slow sets; `sweep`; `geom-brep`'s full ci; the four `DESIGN.md` clauses; a `Sym<Interval>` search of my own.

## Ratings
- **Idiom and structure: 3.** One clear decision (`line_along`) behind one module, but four holders of its result and a stored-or-course choice that only a comment keeps.
- **Test quality: 4.** Every `line_along` mutant but the zero clamp dies in a named row, and the miss row now checks against exact lines; `edge_cover` and the small-sine limit have none.
- **Honesty of docs and comments: 3.** M2 and M5 are now stated squarely; F64's "reads nothing that the box's reading does not hold", "the one door" and "an edge stores the chord" claim more than the tree gives. The PR body not read.

---

# PR 10137, point 7 — the body against the tree at c911669b1 (verdict unchanged: APPROVE-WITH-FIXES)

Read after the rest, as asked; no comments on the PR. Most of the body is what the tree gives. Six sentences claim more or say it loosely, and none of the measured gains could be re-taken by me.

## Where the body claims more than the tree gives

1. **"Who reads what" is not the whole list — MINOR, by inspection, sure.** It omits readers my report's finding B names:
   - `boolean/overlap.rs:533` `half_plane` reads the stored carrier, inside the "overlap's witness search" that the table puts on the door;
   - `census.rs:8384` `curved_edge_at` reads the stored carrier;
   - the point-in-loop walk is on the door for its boundary pass only; `containment.rs:801` `polygon_walk` and `:2053` `ray_crossings` walk the vertices' chords;
   - `face_reading` is on both: `boundary.located` reads courses, the kept parameter is read on the stored carrier.
   The table reads as exhaustive and is not.

2. **"No reader asks another question of one than of the other", "either line is sound" — MINOR, demonstrated, sure.** True of the questions; not of the answers at a small sine (finding A: 47 and 665 opposite verdicts in 400k under 1e-3 and 1e-5 rad, none at 1e-4 rad and above). "Not in this PR" cites the small-sine row as "on main as here", which is right about the truth, but nothing says that the two readings this PR chooses between disagree with each other there.

3. **`span_reach` "at the far end alone" — NOTE, by inspection, sure.** That is `ee_lines_closest`. `span_reach` (`census.rs:5032`) adds `e.miss` to its charge whatever the span's ends. Its share is still held by no row.

4. **"The run's admission rule holds it" — NOTE, by inspection, likely.** The admission floor is `16u` of the box's extent, 1e3 m a coordinate. The miss's bound is `16u·(|a| + |b|)`, up to `2√3` times that at a far corner. So at the least ε the bound does not fit between ε and Kε by that factor. The real miss is usually a few `u·|p|`, far under its bound, so this is the sentence being loose and not a failure I built.

5. **"Every edge keeps the chord between its vertices" against "A stored line may stand off its vertices by up to the band's zero" — NOTE, sure.** Both are in the body, as in the tree (Style 6). The cover paragraph rests on the second, the "nothing new is stored" paragraph on the first.

6. **The cover — MINOR, demonstrated, likely.** The body states the rule and argues it ("meters it there"). The tree has no row for it: reverted, everything I ran passes (finding C). The rows table has none either.

## What checks out
- **The rule's four bullets** match `straight_edge.rs`, `line_along`, `run_along` and `edge_cover`.
- **`curve_pair`'s screens hold the miss**: `produced` is `2|o| + |t0| + |t1|` a line (`curve_pair/pose.rs:1708`), which for a course is `2|a| + len ≥ |a| + |b|`. Read.
- **`on_one_line`**: as the doc now says. Read.
- **The flush union at one corner**: the row passes, and is red with the chord, with no `run_along`, and with the stored carrier at the door. Measured.
- **Rows**: all exist; "four more" is four. Topo's 6,048 matches my 6,052 less my four probes.
- **"Not in this PR"**: all five rows are filed.

## Not re-taken by me
- `#v18` / `#v19` at `4275ae3bbe`: that commit is not on the remote under that name, so I could not fetch it. Not run.
- The 2,000 and 1,289 draws, and the times. Not run. The body is candid that the second family predates the fallback's change and that the speed-up's cause is not traced.
- "Beyond them it gains little" is the body's own measure; my sixteen `f64` unions agree that nothing moves at `f64` (finding E), which says nothing about the box.

## For the *red with* column, from my runs on this head
| row | red with (measured) |
|---|---|
| flush union (`editor-core`) | the chord; no `run_along`; the stored carrier at the door |
| box on its chords | the direction taken regardless; a tie taking the direction; the chord |
| `a_straight_edge_is_read…` | the chord; regardless; rounding bound dropped; bound ×1e6 |
| `a_nearly_flat_pairs…`, `a_shallow_pairs…` | regardless (both); rounding bound dropped and ×1e6 (shallow) |
| `a_box_that_leaves_the_miss_open…` | the tie; regardless |
| `a_short_edge_tilted_past_the_cap…` | the tilt cap dropped; ×1e6; regardless |
| `a_long_edge_off_past_rounding…` | rounding bound dropped; ×1e6; regardless |
| `a_direction_is_as_tight…` | the chord; no `run_along`; `run_along` unclamped |
| `an_edge_between_coplanar_faces…` | no planes' direction (the mutant its doc names, "any two plane faces", I did not build) |
| `a_short_edge_far_out…` | the chord; no planes' direction |
| `a_stated_directions_miss…` | miss zero; no end charged; the miss at the wrong end; the chord |
| `a_straight_edge_over_a_box…`, `an_all_straight_loop…` | the walk on the chord; the chord; no planes' direction (the loop row) |
| `a_straight_loops_edge_holding_the_point…` | not killed by any mutant of mine (none aimed at the climb) |
Dying in no PR row: `run_along` clamped to zero (loud only in my probe), `span_reach` without the miss, the old cover.

Ratings unchanged but one: **honesty of docs and comments 3 → 3**, now with the body read: it is candid about what was not gained and not traced, and over-claims in the reader table and the two "holds it" sentences.

---

# Second review of PR 10137 at c911669b1 (whole change against its merge base a8726a0f7)

Claim 7 is left out, as you asked: I have not read the PR body.

**Verdict: APPROVE-WITH-FIXES**, with finding 1 to settle before merge. At `f64` the change is as safe as claimed. Over a box, one reader now loses what the base certifies, and it is the reader that was moved to cure my own first finding. My advice there was incomplete.

Rows: `review/readers-2`, `crates/topo/src/census/review_10137b.rs` (two rows, both red on the unmodified head) and `crates/editor-core/tests/review_10137_moving_side.rs`. Never merge.

## Findings

**1. MAJOR, demonstrated, sure. An all-straight loop read along its planes' direction leaves boxes open that the base certifies** (`containment.rs:1206`, `:1311`).
- **Row:** an outer block whose far side moves by ±1e-4, and a block flush with its floor and top. Union, intersection and subtraction all certify on the base build. All three are open on the head, first at `LoopRead::PolygonBoundary`.
- **Random draws** at `Sym<Interval>`, the driver's budget and rules. Four seeds without the retry ladder: with every edge forced onto its chord 23 certify, and the head certifies 12 of them and none of the others. With the shipped `kept_atom` ladder the two seeds that I repeated give the same picture. On the real base those two seeds lose nothing.
- **Two of the lost draws part with nothing left open**, which E6 calls a kernel defect.
- **It is this one reader.** With `on_straight_edge` alone on the chord, all 5 losses in the repeated seeds come back, and so do the row's three.
- **Why:** the planes' normals are computed from corners that move. `n₁ × n₂` over its own length does not cancel in the leaf's algebra, so an edge exactly along x reads `x ∈ [−1.0016, −0.9984]`. The chord's distance is an identity there. `run_along` (`certify.rs:5231`) meets the two *values* and keeps the first one's *expression*, so "as tight as the tighter of the two" holds for the interval and not for what a leaf decides.
- **Reach, which limits it:** I showed this only on bodies from `test_support_fixtures::prism_ops`, whose planes come from `newell_plane`. That has no production caller. Through the document (extrude, then union and intersect) the same blocks certify on the head as on the base. I did not find a production door that stores such normals, nor rule one out (a cap, a loft, a shell).

**2. MINOR, demonstrated for the first, sure. Readers of a chord that nothing names (claim 5).** The module lists two readers, and the README and the row four. Also there, in production:
- `star/departure.rs:81`: how every straight edge leaves a vertex. Row b5: the course has width 0, the corner's direction 1.3e-4. It feeds the star's walk, `fate`, `validate` and the sector readers.
- `census.rs:4922`: `span_clear_as` builds a face's sides with `segment((p, q))` and reads them against a stretch on the course. So the census reads one edge both ways.
- `boolean/reduce.rs:2244` (`held_at_corners`), `boolean/overlap.rs:539` (`half_plane`, in the file whose witness search moved), and `census.rs:8400` (`curved_edge_at`).

**3. MINOR, by inspection, sure. One parameter does cross from one line to the other.** `curved::read` hands out course parameters, and `curved_edge_at` (`census.rs:8400`) evaluates the stored carrier's derivative at one. It is harmless, because a line's derivative is constant. `EdgeSpan` is crate-public and now carries course parameters with nothing in its type or doc saying so. I read its other callers and `FaceBoundary::read` / `located`'s: none keeps an edge parameter for a stored carrier.

**4. MINOR, by inspection, sure. My first review's finding 8 is not cured.** `line_along` (`certify.rs:5209`) still decides on a rounding charge at `f64`, and `site-rounding-charges-owed-a-re-posing.md`, which the gate says lists every such file, still does not name `certify.rs`.

**5. MINOR, by inspection, sure. `edge_cover` changed for every straight edge, and its docs say the old thing.** `session_box.rs:314` now answers the segment alone. Its own first sentence and `cover.rs:2487`, `:2787` still say "hulled with its two end vertices". At `f64` it moved nothing in 664 booleans. I know of no row that reds without it.

**6. NOTE, demonstrated, sure. The open row on the four corners is wider than corners.** In the document, with the *whole* far side moving and both blocks flush on both long sides, the head's union parts with nothing open: `SpanRead::On`, Zero against Positive. The base leaves 6 open there. So neither certifies, but an undecided leaf has become a parted one.

## The claims
1. **First review's findings.** Cured: 4 (each end charged its own; the residue is now a filed row), 7 (contract text), 9's tilt cap (a row now holds it). Cured for its symptom, at the cost of finding 1 here: 1. Partly: 2. Argued, and I accept it: 3 (what remains is the miss's own size), 6 (the price is stated in `line_along`'s doc). 5: the new editor row reads at the leaf's scalar, which answers it. Not cured: 8. 10 is moot, since the ruled face is back on `on_segment`.
2. **Holds.** 8,136 random poses at `Sym<Interval>`, sines 1e-5 to 1, up to 100 m out: in the 703 where the planes were taken, no member's own direction, length or miss fell outside the box's. The coplanar and shallow rows read right to me.
3. **Holds at `f64`, not over a box.** 664 random booleans, 605 built, turned and up to 500 m out, each run again with every edge on its chord, with a random half on it, with the old cover, and with finding 2's sides on the course. No outcome, point, open count or record differed. Over a box the choice of line does change the record (finding 1), so F64's "the pick leads to no other question" is true of one scalar only. I found no box that certifies what a member would deny.
4. **Holds, by reading.** `carrier_read` drops the miss, but its readers decide against the band or join the end to its stored vertex.
5. **False:** findings 2 and 3.
6. **Holds:** the same 664.
7. Not done.

## Style
- **(matters most)** Q1, sure: yes, there is a second copy. `CarrierLoop::on_straight_boundary` is `ray_walk::on_boundary`'s climb again (`ray_walk.rs:634`), with its own pin. The old pair, `point_in_vertex_polygon` and `loop_points`, stays behind `#[cfg(test)]`, so tests keep a walk that production no longer has.
- Q1, likely: `EdgeLinks` repeats six of `EdgeGeo`'s fields; `meetings` still spells its own chord beside `line_through(None, ..)`.
- Q4, sure, a class: prose from the old reading. `census/curved.rs:235` ("the snapshot's chord first"), `containment.rs:1487` ("its segment is its two end vertices'"), and `edge_halves`' "at the carrier's parameter `t`", which is now the course's.
- Q5, sure: `straight_edge`'s header says "the one door that hands a reader that direction". True of the direction, but a reader will take it to mean that readers use it.
- Q7, likely: two frames of parameter for one edge, told apart by which method was called. A type would hold it.
- Q3, sure: the row on chords against planes varies a skew block whose record agrees either way. No row has a moving wall beside a flush one built from its corners, which is where it parts.

Exercised: Q1 to Q5, Q7, Q8.

## What I ran
- **Measured:** everything marked demonstrated. The forced readings used switches in a scratch copy; both kernel rows and the document row were also run on the unmodified head. On the base I ran the first kernel row's case and the two repeated seeds (from a longer version of the same file), and the document row.
- **Read:** the whole diff, every caller of `course`, `carrier_read`, `edge_span` and `face_boundary`.
- **Not run:** the slow sets, the suites, the PR's own mutants (you said the implementer has them), `kitchen_sink#v18`, sweep, curved bodies in the random draws.
- About half of my random boxed bodies did not build at all, at either reading (`newell_plane`'s residual open over the box), so the random counts rest on the rest.

## Ratings
- Idiom and structure: 3. A clean module and a sound door, but a second climb and two parameter frames.
- Test quality: 4. The certify rows separate the readings well; the gap is finding 1's shape.
- Honesty of docs and comments: 3. The limits of `line_along` are stated candidly; the lists of who still reads a chord are not complete.

---

# Review 2, continued: the body, and a correction that withdraws its finding 6

# PR 10137 at c911669b1: point 7, and the correction finished

**Point 7: the headline holds for `#v18`; for `#v19` it credits the PR with something that I could not see it do. In one place the body claims too little.** The verdict is unchanged: APPROVE-WITH-FIXES, with finding 1 of my second report to settle first.

## The body's claims, taken again

I built `4275ae3bbe` (it is c911669b1 merged with the deletion) and drove `kitchen_sink` in one leaf. "Off" is `line_along` answering nothing, so every reader takes the chord.

| variable | half-width | reading on | reading off |
|---|---|---|---|
| `#v18` | 5e-5, 1e-4 | certifies | **refuses** |
| `#v18` | 5e-4, 1e-3 | certifies | not run |
| `#v19` | 6.25e-5, 1e-3 | certifies | **certifies** |
| `#v19` | 1e-4, 6.25e-4 | certifies | not run |

- **MINOR, demonstrated, sure: `#v19` does not need the planes' direction** at the two widths that I tried off. The first sentence says that the PR "lets `#v18` and `#v19` keep certifying". Either say `#v18` alone, or say what of the PR `#v19` needs. My switch leaves the new `edge_cover` in, so I have not ruled that part out.
- **MINOR, demonstrated, sure: "no reader asks another question of one than of the other" is not true over a box.** That is finding 1 of my second report. The two draw tables (0 lost of 2,000 and of 1,289) are not in conflict with it, but their families do not reach the shape that loses: a wall whose plane is computed from corners that move, beside a flush block.
- **MINOR, by inspection, sure: "Who reads what" is incomplete**, by the readers in finding 2 of my second report (the vertex star, `span_clear_as`'s sides, `held_at_corners`, `half_plane`, `curved_edge_at`).
- **Not taken again:** both draw tables, the times, the suites, the 14 draws of 1,455. The *red with* column is empty as you said.

## The four corners: the tracker's table measured the wrong box for two of them

**MAJOR for the tracker row, MINOR for the PR; demonstrated, sure.** `BoxAxis::Varying` holds offsets, and the row's test spells `lo: x - w, hi: x + w` (line 102). For the corners with x = 2 that boxes the corner about x = 4. The union on c911669b1, with nothing else changed:

| corner | offsets `± w` (right) | offsets `x ± w` (as spelled) | the tracker says |
|---|---|---|---|
| (0, 1) | whole | whole | whole |
| (0, 0) | 2 open | the same | 2 open |
| (2, 0) | **4 open** | nothing open, `Parallel` Negative against Positive | nothing open, Negative against Positive |
| (2, 1) | **6 open** | 2 open, `SpanRead::On` Zero against Positive | 2 open, `SpanRead::On` Zero against Positive |

- So the parting with nothing undecided, from which the row argues that "the two lanes ask in another order", and its advice to try PR 10372 first, come from the wrong box. All three are plain undecided readings, first at `EdgePairPose::Parallel`.
- "One corner of four, where main has none" is right: on the base the four leave 4, 8, 8 and 4 open.
- The committed test is right as it stands, because x is 0 there. It will mislead whoever extends it to four corners, which is what the row's *Done* asks for.

## A gain that the body does not mention

Demonstrated, sure. Two blocks flush on both long sides, with the **whole far side** of the outer one moving by ±1e-4: the union leaves 8 open on the base and takes the `f64` record whole on the head. That is a more ordinary dimension than one corner. The row is `review_10137_moving_side.rs` on `review/readers-2`, and it is green on the head.

## My second report, corrected

I made the same mistake with offsets, in that row.
- **Finding 6 is withdrawn.** With the right box that union certifies whole on the head. It is the gain above.
- **Finding 1 stands, and so does its limit, now measured properly.** Through the document, four pairs with a moving side or corner lose nothing on the head against the base. The loss is shown on bodies from the raw prism builder only.
- `review_10137b.rs` is unaffected: it uses no `BoxAxis`.
