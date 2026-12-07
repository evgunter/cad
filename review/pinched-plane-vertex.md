# Review B: the pinched plane vertex (PR 8651, frozen head `21991d421d`)

**Verdict: APPROVE-WITH-FIXES.** No soundness defect found: every constructed crossing refuses,
and the witness certifies only with the diff. The fixes are rows. A sector refusing `Local` and
dropped is a soundness mutant no PR row reds (M8, DEMONSTRATED). The wrap of the walk is not
exercised. Nor are the other two new `Structural` routes (more than four edges, a walk with
other than two visits). A reflex certifying row is buildable, though the PR says otherwise. One
door is starved BY-INSPECTION (`end_exit`).

Probes: `embedcorner/review-pinched-plane-vertex-b`, `injective.rs` (`rb_*` rows, `RV_M*`
switches). Dev profile; lines are the frozen head's.

## Claims

1. **Coverage: HOLDS** (likely). The arm fires only for `edges.len() == 4 && vertices == [v]`
   (:6697): a far end in the cell, the vertex off it, three rims and `v` each read `Local`
   (probed). Of 1062 cells about `v` with their balls clear of every far end, every one not read
   as four pieces was `Local` or `Vacuous`, and a blade through each sector refused in each. A
   valid face's sectors cannot overlap; an overlap would only cover twice, still sound.
2. **The visits: HOLDS** (likely), by inspection. `(arrive, next)` are consecutive in the walk,
   so the pairing does not depend on orientation; `toward_face` is per edge, as before. A walk
   `plus` disagreeing with `uses[0].plus` matches no visit: `Structural`, not a wrong pairing. A
   face with a ring has `outer: None` (:620), so a vertex on an inner loop, or on both loops, is
   `Structural`. Not probed: `sense: false` (the fixture fixes `sense: true`).
3. **Consumers: HOLDS** (sure). The readers that go through `pieces()` are: `end_parted`
   (:1674), `by_enclosure` (chart only), the corner flag (:13992), the carrier arm (:14033),
   `every_piece_pair` (:14174), the vertex-alone arm (:14260), `needs_smaller` (:14304); `stuck`
   (:14493) and `rebind` (:5656) have explicit arms. `beside_line` (:5591), the pencil (:14968)
   and :15112 take only `Of`, so `Sectors` reads "not presented": conservative. `cusp` takes any
   piece pair, but only splits or refuses. None reads the first piece, a hull or one convex
   piece. M6 (`pieces()` gives the first piece only) is red on 4 rows.
4. **The `Structural` typing: HOLDS, with one door starved BY-INSPECTION** (unsure of reach).
   No walk, more than four edges, and a walk that is not two visits are each the same in every
   cell holding `v`. That rests on `Local::of` (:1061): a ball not clear of `v` is not clear of
   an arc ending there. The carrier arm runs before the stuck check and is unchanged. Losing
   `needs_smaller`'s `true` only moves `split_by`'s lean, and with `refine: None` the partner
   cell now shrinks too. **But `end_exit` (:1614, read at :13986) refuses at once when a face is
   stuck.** Take an `End` edge where the pinched face's carrier would part a smaller partner cell
   (`second_order_edge` with `sep = x` needs only `py`): it split before (`x` was `Local`), and
   now refuses. The PR names `end_exit` but argues only the carrier arm. Not built: it needs a
   ringed plane face pinched on an `End` edge against a curved face. The rule predates the PR,
   which feeds it new sources. The census cannot see it: it holds no pinched plane face.
5. **The witness: HOLDS** (sure). I ran it on the measure branch merged with the head. Slab
   (0.3, 0.7) certifies, and the test stops at (0.5, 0.6) with
   `SelfContactUnread { 27v1, 30v3 }`. The control is the measure branch alone: (0.3, 0.7)
   refuses `EmbeddingUncertified { Uncertified { 11v1, 16v3, Vertex(55v1), Departure } }`. The
   body is embedded there by construction (the slab buries the crossing), and 3′ certifies it.
6. **Rows and mutants: HOLDS for M1–M5; FALSIFIED in part on coverage.**
   - Singles. M1 reds `..._no_walk_is_structural`. M2 and M3 red the three rows the PR names,
     plus `rb_crossings`. M4 reds `two_pinched_faces_...`. M5 reds `..._two_sectors` and
     `two_pinched_...`. All as the PR states.
   - Pairs M2+M5, M3+M4, M1+M2, M4+M5, M3+M5: each red (M2+M5, M3+M5 on the coverage row only).
   - **M8: a sector whose `pieces` refuses `Local` is dropped instead of refusing. No PR row
     reds it.** `rb_scan_cells_for_a_local_sector` certifies a crossing under it, a blade at
     62.5° in the cell u, v ∈ (−3.5, 0.05) read `Vacuous` (DEMONSTRATED, MINOR: the code is
     right, and the guard is missing).
   - M9 (drop `held != edges`) reds nothing; benign (null scaffolding only, `pieces` refuses).
   - 21 vertex-alone crossings (tilts 30°, 5°: each sector's interior and ray, 62.5°, −62.5°,
     reflex 195°, near a rim, and a wall holding rim 0 inside its sector) all refuse. None found
     that the sectors' union admits.
   - **Reflex: a certifying pair exists** (`rb_a_face_rising_from_a_gap_report`). The floor has
     sectors 90–300 (reflex) and 320–60. A face rises from a gap (75° or 310°) to `+z`, sharing
     the vertex alone. It certifies at ε 1e-6, 1e-9, 1e-12 and reds M5. The PR's reason holds
     only for shared rims (two planes' shared edges lie on one line, so no sector is reflex).
7. **Nothing certifies that should not: HOLDS where re-run; census UNSURE.**
   `presentation_rows` + `margin_rows`: 361 passed at each ε. The new rows pass at each ε.
   mesh `winding_rows`: 4 passed. I could not re-tally the census door from the lane's files:
   none are committed on the PR branch, on the briefs branch, or on a `-measure` branch.
8. **The blind spot: reachable in principle, not traced** (likely, by inspection). A chart face
   pinched by four coordinate lines has a `u = c` clip on both `XLo` and `XHi`. `move_side`
   leaves `x` with no width, so it reads `Local` (:4758) in every cell holding the vertex: the
   depth floor, never a certificate. The row must carry the shape (a checkerboard corner), that
   reading and its line, the curved and plane twins, the choice (two rectangles as `Sectors`, or
   `Structural` at the vertex), and a body search for a witness.
9. **The texts: HOLD, with one narrowing.** The comment on the final arm (:6684) says "Four or
   more line edges at one vertex". The arm also carries every other cell with four or more edges
   to `Local`, which was its old meaning.
10. **CI: HOLDS** (sure). Every check on `21991d421d` is success or skipped: lint, kernel tests,
    closure, corrupt input and gate ok.

## Findings
- **MINOR, DEMONSTRATED.** A sector refusing `Local` and dropped (M8, :6634-6636) certifies a
  crossing, and no row guards it. My `rb_scan_cells_for_a_local_sector` reds it.
- **MINOR, BY-INSPECTION.** The new `Structural` sources reach `end_exit`'s refuse-when-stuck
  (:1614 via :13986): "a relaxed refusal guarding a downstream door". Unbuilt; reach unsure.
- **MINOR.** No reflex certification row, and the PR body's reason is narrower than claimed. My
  rising-face probe is one such row.
- **MINOR.** Only the no-walk route has a row. Neither `at(v) > 4` (:6696) nor a walk with other
  than two visits does: both mutants are invisible to the rows.
- **NOTE.** The walk's wrap `(k + 1) % len` (:6615) is never exercised (visits 0→1, 2→3).

## Style
Exercised: Q1, Q2, Q3, Q4, Q5, Q7. Q8 only in part: I read `present_plane` and the
`first_order` readers whole, but not all 46k lines of `injective.rs`. Q6: nothing deferred to
schedule beyond claim 8.
- `injective.rs:2586-2589` (Q1). `Pair(Box, Box)` and `Sectors(Vec)` are two spellings of "a
  plane face in N convex pieces"; the diff adds six `Pair(..) | Sectors(_)` arms doing the same
  thing. *likely*
- `:2594` and `:2604` (Q1). `into_pieces` and `pieces` are the same match written twice, owned
  and borrowed. *likely*
- `:6638-6642` and `:6573-6577` (Q1). There are now two places that normalise a piece list to
  `Vacuous`, `Of` or a many-piece variant, by different rules. *likely*
- `:6607-6610` against `:6335` (Q1). `walked` derives an edge's traversal ends from the walk's
  `plus`. `two_edges`' `start` derives them from `uses[0].plus`. That is two sources for one
  fact, and nothing checks that they agree. *likely*
- `link.rs:1806` and `census.rs:9675` (Q1). Tier 3′ already reads "each pass of a loop through a
  point" as its own sector. This is a third reading of a pinched vertex, re-derived from
  `outer`, not shared. They are different layers, so it may be fine. *unsure*
- `:6684` (Q5). The final arm's comment names only the at-one-vertex case. *sure*
- `:20028` (Q3). The fixture's walk is not a closed loop: rim 1's far end is not rim 2's start.
  So no row reads a walk any body produces, and the wrap is unexercised. *likely*
- `:20131` (Q3). The typing row covers one of three new `Structural` routes. *sure*
- `:6579-6603` (Q2). The cover argument is longer than the code it defends. It leans on
  `pieces` ("whatever its angle"), whose two-line corner PR 8644 changes. *unsure*
- On PR 8644: nothing here reads the corner's frame or `ray_inside`. `sectors` calls
  `pieces(arrive, leave, v)` and inherits whatever it does. If 8644 changes the acute corner, the
  witness's 55° sectors are re-read. The witness and `two_pinched_faces_...` should be re-run
  after whichever lands second. *likely*
