# Review of PR 11788 at 8087a67fff3: NOT-MERGEABLE-AS-IS

The idea holds: I found no wrong box on the head. But no box that reaches `first_landing` with a touch can certify any more, and a simple document shows it. "Plain main" below is this tree with only `first_landing`'s loop put back to `landing(y, face, m.point, band)`. ε = 1e-9 unless said.

## MAJOR

**M1. The new question is recorded over a box and not at `f64`, so every such leaf is refused `Parted`. DEMONSTRATED, sure.** (Sent early, twice.)
- `own_meeting` returns before reading at `f64` (the `T::WITNESS` return in `curve_pair/walk.rs`). At a box scalar it logs `PairWalkRead::SpeedNear`, `PolishRead::Placed` and `PolishRead::Closed`: 6 verdicts per touch in the poses read. A leaf certifies on exact `VerdictVector` equality, checks included (`drive.rs`, `FlipEvidence`; `certifying_rows_of` exempts none of this). E6: a zero-width replay records what the witness recorded.
- Document, by `editor_core::drive`: a disc r 0.5 at (0,0), height 1, less a disc r 0.5 at (0,1), height 0.5, placed 0.25 up; the variable is the first height.

| box | plain main | head | head, `own_meeting` in `unlogged_but_escalations` |
|---|---|---|---|
| ±1e-6 | 4 of 4 certify | 0 of 4 | 4 of 4 |
| ±1e-3 | 15 of 15 | 0 of 15 | 15 of 15 |
| ±0.05 | 25 of 25 | 0 of 25 | 25 of 25 |

- A cylinder through a plate's hole, tangent to its wall: at zero width the records are equal on plain main and part on the head. Its drives did not end in my time.
- At the arm, the author's own "well clear" pose: 165 verdicts at `f64`; plain main's box 165 and equal; the head's 171, at widths 0 to 2.5e-10.
- No row can see it: the new tests compare landings and escalations, never verdicts.
- The off-log door is shown to work here. Its argument at the site and its audit row are owed, and I have not judged them.

**M2. The same defect is on main already, by PR 11671. DEMONSTRATED, likely (sure of the parting; that it is new with 11671 is by reading).** The UNION of the same two discs parts at every leaf even with plain main's `first_landing` (0 of 4 at ±1e-6, 0 of 15 at ±1e-3). The first difference is `SpeedNear` in the `Check` role, which is `census::point::own_place`. A cure inside `own_meeting` would cover both callers. One at `first_landing` alone leaves this.

## MINOR

**m1. The body and the P0 row say no document is known to reach this. The one above does**, at every leaf, with a touch. DEMONSTRATED, sure. I found no document that certifies WRONGLY on main.

**m2. The cost table is short of two costs. DEMONSTRATED at `first_landing` called directly, likely to matter little.**
- An arc edge against a line in its plane, sines 1e-3 to 1: 36 boxes that plain main closes, with every member agreeing, stay open, up to 8 to 10 slides off, on `ContainRead::Edge`. "Between 4 and 8" is the ruled wall's figure.
- Sines 1e-5 to 1e-2: none of the 198 boxes that plain main closed closes, all on `PolishRead::Placed` undecided. Part of that range is a touch within ε, where no one place exists.
- On the steep wall, centred up to 2 half widths off: 30 such boxes lost, one past 12 slides.

**m3. Mutants that survive the two rows** (DEMONSTRATED, sure): `own` handed on for `m.point`; `None` read as the found place; the locus's window 1e3 longer; the refusal swallowed. Those that fail: the face asked of `m.point`, and plain main.
- The window mutant is equivalent: `own_meeting` reads the carriers and never the spans' ends (by reading `curvature_near`).
- The swallowed refusal still leaves its escalation on the log, so the box stays open.
- `None` as the found place is the one worth a row. It logs a verdict and no escalation, so nothing else would hold the box. My drives never reached a `None` in the arm.

## NOTE

- **n1.** "It is one of the places asked" (`first_landing`'s doc) is not exact: with a spline edge the found place stood up to 7e-11 m outside the enclosure. That is within ε, so harmless. DEMONSTRATED, sure.
- **n2.** `a-steep-edge-over-a-smooth-rim...`: more evidence. An ellipse edge against a circle locus leaves `PairWindowRead::Recedes` and `OffSpan` open in `meet` itself, at zero width too, while `f64` leaves nothing. Main and head alike.
- **n3.** The P0 row is still `open`, its `How` still in the present tense, and no text says what is left of it.

## The claims

1. **Holds where driven.** No member's own touch lay outside the places asked: about 3,500 member-to-box pairs (steep ellipse, arc, spline). In the critical region (slopes 50 to 300) plain main closed 13 of 185 boxes wrongly; the head closed none of those, and none wrongly in any drive. The circle locus gave no closed box, so it says little.
2. **No difference found, low power.** The ruling 1e-10 to 1e-2 from the edge's end: about 130 boxes, few closed, head and main alike in all. By reading: the edge's end is decided on or off the locus over the box, so no member's touch passes a decided end.
3. **Holds, by reading.** The split is at the found parameter `t`, `p` is used only for a node, and the found place is within ε of one asked.
4. **Holds, by reading.** `Ok(None)` is a standing deferral in `touch_on_glued_locus`, refused at `settle_deferred`, and `frontier()` in `touch_inside`. With no glued curve, `touches` is empty.
5. **Holds.** About 4,600 `f64` poses at 1e-9, 2,700 at 1e-6 and 2,400 at 1.37e-12, ends within 12 ε: no answer and no record differs. Own to found is at most 2.2e-4 ε, at the least tolerance.
6. **False as to documents**: M1.
7. **None found, by reading.** `off_the_rim` and the sectors read ends alone. `boundary_crossing` places a found crossing too, held by the boundary vertices' own readings. I did not drive it.
8. m3.

## Style (Q1, Q2, Q3, Q4, Q7, Q8)

- **Q3, matters most, sure.** The rows' `open` is `!escalations.is_empty()`, so "answers, with nothing open" stays green while nothing can certify. The class: any box row that compares a box with members and leaves the verdicts out, the census's row of 11671 included (`locus_landing_rows.rs::lands`, `census/point.rs::line_rows::read`).
- **Q1, likely.** `first_landing`'s loop and `own_place` with its caller do one thing: window, two spans, `own_meeting`, the face asked, `None` as unread. M1 and M2 are one defect in two places because of it.
- **Q7, sure.** `locus_meetings` builds the certified curve, the window and the span, and `first_landing` builds all three again, the edge's cover included. The window is not needed at all (m3). `LocusMeetings` could carry the spans, or the places.
- **Q7, likely.** "Of no glued curve no touch was read" in `touch_inside` explains an early return the types could rule out: `glued` and `touches` are always set together.
- **Q2, sure.** "The place handed on is the one found, and may be" does not parse alone. That doc is about as long as the loop it defends.
- **Q2, likely.** "No window, no touches" returns `Ok(None)`, which means unplaced, for a case the comment calls impossible.
- **Q4, likely.** The paragraph on `Interior::Unseen` is true now, and what it used to promise is gone from the code. The P0 row still tells the old story (n3).

## Ran and read

- Ran: the harness in topo's unit tests, the author's two rows under 7 modes, and the documents (`AlessB` in full for the first height; the union in part; the box on the second height did not end). `work.py lint` is clean.
- Only read: the callers up to the arms, `own_meeting`'s proof, the split. I ran no whole suite. The hosted 1e-9 run on the head passed; the 1e-6 run was still going when I looked.
- Pushed to `review/a-landing-over-a-box` at d8c0297471a: `review_landing_rows.rs`, `editor-core/tests/review_landing/main.rs`, and `probe/review-11788/logs.txt`. It puts a mode switch in `first_landing`; never merge it.

# Decisions of the orchestrator (2026-12-27, 04:45Z)

**M2 goes first, as a small PR of its own from main**, since main loses a document today (the union of the two discs parts at
every leaf). It cures `own_meeting` once, so both callers have it, and 11788 then merges main.

- **M1, M2 TAKEN. The form**: what `own_meeting` works out is where to ask, and what the record holds is the face's answer at
  that place. So its verdicts leave nothing, and what it leaves open stays. The door's argument stands at the site and in the
  audit (F102): the found place is certified within the band of the place that every member finds, at every member; what
  chooses anything downstream is the face's own answer, which is on the record in both lanes. If a caller acts on anything
  else that `own_meeting` read, that thing is named, and the form is wrong for it: tell me.
- **`None` TAKEN with it** (m3's last): once its verdict is off the record, a `None` holds nothing open. A box that finds no
  place has to be left open, by a reading that a split may settle. A row, red where `None` is read as the found place.
- **Rows** compare whole records, box against member, verdicts and roles too: both documents (`A ∖ B` and `A ∪ B` at ±1e-3),
  the cylinder through the plate's hole at zero width, the arm's own pose. **The class (Q3) is swept**: every box row beside
  these two readers that compares a box with members and leaves the verdicts out, `locus_landing_rows.rs::lands` and
  `census/point.rs::line_rows::read` included, compares them now.
- **m1 TAKEN**: body and row name the document. **m2 TAKEN**: the two costs go into the table, with the sines; no cure asked.
  **m3**: the window goes (it is not needed); the swallowed refusal's mutant is said to be equivalent for the record.
- **n1, n2, n3 TAKEN**: the doc says "within ε of a place asked"; the evidence goes on the steep edge's row; the P0 row says
  what is left.
- **Style.** Q1 TAKEN: one function for "the two spans, their own meeting, the face asked there, no place is unread", called by
  both. Q7 TAKEN: `LocusMeetings` hands on the spans it has built. Q7 (`glued` and `touches`) TAKEN if the types take it in a
  few lines, else said in the body. Q2, both, TAKEN: shorter. Q4 TAKEN.
- **Later escape** (11671 was single-reviewed): one dated line in `docs/OPUS-FIRST-LOG.md`, "Later escapes, single reviews",
  in the first PR.

The first PR: my own read. 11788's fix pass: I read the delta, and the same reviewer runs its harness on the new head (about
3,500 pairs, the documents), not the whole unit.
