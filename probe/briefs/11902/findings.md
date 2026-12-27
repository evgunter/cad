# Review of PR 11902 at 05ef7bf511

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. I found no moved answer, no lost certificate and no false certificate that main does not already give. The fixes are to the title and body, one row, and one sibling of the same defect to cure or file.

Rows and probes: `review/a-face-pair-by-any-one-test`, 595d3a593c (`census/face_parted_review_rows.rs`, `probe/11902-review/`). One of its rows is red on purpose (MINOR 1).

## MINOR

**1. The depth attempt still reads its own sites as steps of one attempt, so the title is not true.** DEMONSTRATED at `Sym<Interval>`, sure. Main has it too.
- `depth_gap::apart_in_depth` is `gaps_in_depth(..).any(clears)` inside one frame. A site left undecided stays beside a later site that clears.
- The pair: the lower half wall of a pin (r 0.2495) in a half-round cradle (r 0.25), lifted by 0.3 to 0.7 mm. Every member read is apart.
- Cradle handed in first: one `Apart`, nothing open. Pin first: `Some(true)` with three `DepthGapRead::Gap` open. So the order of the pair decides whether it certifies.
- Narrowing to 0.49 to 0.51 mm does not help.
- Red row: `a_depth_that_clears_leaves_no_other_depth_open`. It goes green when the depth attempt drops its undecided gaps where one clears (scratch, `MUT=9`).
- Same class in the plane attempt: `apart_in_plane` tries `standing` in both roles in one frame. The hunt met `Some(true)` with `InPlaneRead::Side` open twice, at plain `Interval` only.

**2. The document of the author's row does not certify, and neither the body nor the row says so.** DEMONSTRATED, sure.
- Tree: the head, main 5e4db1abc3 and `delete-sweep-leaf-switch`; ±0.1 mm, 16 leaves.
- The assembly alone: main 14 certified and 2 refused, head 1 whole leaf. This is the body's table, reproduced.
- The same under the union, which is what `a_pin_that_slides_across_a_bore_...` builds: 14 and 2 on BOTH.
- What is left on the head is 8 `geom::CarrierRead::Clear` at the Union node, margin [0, the box's half width], still there at ±1e-6. Sliding along x leaves none.
- The row filters for `SeparatingRead` and `DepthGapRead`, so it passes over them. I found no row in `work/` for this document. State it, and file it.

**3. No row holds `left`.** DEMONSTRATED, sure.
- `reads.and(within)` (forgets `along`) and `reads.and(along)` (forgets `within`) each pass the PR's rows and all 451 neighbouring topo rows I ran.
- `None` turned into `Some(false)` was caught only by my new row, `a_pair_with_an_uncovered_face_is_refused_and_not_answered`.
- `along.and(within)` (forgets `reads`) passes the PR's rows and mine. I did not run it on the 451.

## NOTE

**4. A box can answer "not shown apart" with nothing open while a member is apart.** DEMONSTRATED at plain `Interval`, sure. Not from this PR: in each of the 37 member reads, main's box also leaves nothing open.
- In 16 member reads, other members of the same box agreed with it. Seed 4000054, width 1e-5, plane against sphere.
- Likely cause, by reading: `cover::constraint` drops an undecided `NearestFoot` placement as superseded, so the box reads a looser floor.
- Never met at `Sym`, but that sample is small (about 1,500 box pairs). Worth a row.

**5. A refused reading ends `Unread`**, which the door defines as "read nothing at every member". A cover refused over a box with no escalation, beside another stage's sliver, would then be final. BY-INSPECTION, unsure; `parted_by` does the same on main.

**6. A refused pair now leaves no entry**, where main left two `Apart` Negative. The census, the separation doors and the operand gate mark such a candidate `Unread`. `draft` goes on to the clearance engine with nothing said. BY-INSPECTION, unsure that it matters.

## The claims

1. **No answer moves: holds.** About 58,000 `f64` pairs, 3,300 `Interval` and 1,500 `Sym` box pairs; `Some(true)`, `Some(false)` and `None` compared apart; 0 moved. Seven shapes, whole and partial turns; parallel, square, skew and 1e-9 to 1e-4 off; many placed at the edge of being apart; widths 1e-6 to 0.1; own error and sweep pad; no axes or the world's. Not covered: spline, spindle and spheroid faces, and an operand pair's own normals as axes.
2. **What a box drops: holds, but for NOTE 4.** Boxes answered by stages 4, 5 and 6 had members answered by 2 and 4, with the same record.
3. **What stays open: holds.** No certificate lost. By reading, where nothing answers something is open exactly where main left something open.
4. **Undecided directions: holds.** Each gap is decided by itself along whatever was aimed.
5. **`None`: holds** path by path, and in the hunt. See 3 and 6.
6. **Callers: hold.** Stale text is under Style.
7. **The document**, no union, ±0.1 mm unless said:

| case | main, certified/refused | head |
|---|---|---|
| along y, along x, diagonal | 14/2 each | 1/0 each |
| ±0.01 mm | 14/2 | 1/0 |
| clearance 0.02 mm, ±0.015 | 14/2 | 1/0 |
| nominal at one end | 13/3 | 1/0 |
| nominal 0.2 mm off | 1/0 | 1/0 |
| tilt 1e-6 | 0/16 | 1/0 |
| tilt 1e-3, along y; along x | 13/3; 14/2 | 1/0; 1/0 |
| touch at one end | 14/2 | 15/1 |
| touch at both ends | 12/4 | 14/2 |
| overlap past the end | 11/5 | 8/8 |

   No touch certified whole. In the one-end case the refused leaf is the one that holds the touch.
8. **The rows can fail: yes**, but for `left`. The aims read on the record: 4 of the PR's rows red. All dropped though nothing answered: 1 red (`a_final_offset_beside_a_wide_gap_...`).
9. **Today's main: holds.** Merged with 5e4db1abc3, the PR's topo rows pass at ε 1e-9, 1e-6 and 1.37e-12, and 451 neighbours at 1e-9. Main then moved, so I merged 788af6757c too: it merges clean and topo and editor-core type-check, tests included. No rows run on that one.

**Price:** no difference on a 36-hole plate (`f64`, 0.16 to 0.32 ms) or a 9-hole one (`Sym`, 5.5 ms main, 5.1 head), order swapped. This is my own wall, not the heaviest of sweep's corpus.

**CI:** 52118181419, OUTSTANDING in the body, is green at the frozen head. 52111113961 was still running when I looked.

## Style

Exercised: Q1, Q2, Q3, Q4, Q6, Q7, Q8. Those that matter most come first.

- **Q1, several tests as steps of one reading.** Besides MINOR 1: `edges_apart.rs` `Reach::apart` (three world ranges by `.any`, then `parted_by`) and `shell.rs` `boxes_apart` (gaps joined by `||`). Likely the same class; not run. The body reports no sweep for the shape.
- **Q4, `DepthGapRead::Toward` is on no pair's record now.** `face_pair` is the only caller of `depth_gap::proposed` I found, and it drops the aims' frame. Still saying otherwise: `toward`'s doc in `depth_gap.rs` ("what the record says"), F91 in `docs/predicate-dimension-audit.md`, and the header of sweep's `a_touching_pair_is_asked_no_gap_over_a_box.rs`. Sure. `off_all`, built so that this entry is alike at every member, may now be more than its use needs. Unsure.
- **Q7, state handed on through captures.** `dirs`, `reads` and `proposed` run between stages, and `left` is built from `reads`, `along` and `within` after the door. The door's doc says that an attempt hands nothing out through a capture that the caller builds from. I found no wrong read: each is written before it is read, and `left` is used only where nothing answered. But the order of the array is all that holds it. Likely.
- **Q7, two stages that can never answer.** `Normals` and `Aims` are attempts only to get a frame that is dropped. It works, but reads as a trick. Unsure.
- **Q3, the sliding pin's row** asserts on two name prefixes, so any other open reading passes unseen (MINOR 2). Sure.
- **Q2, history in a comment.** `a_revolved_clearance_fit_certifies_in_one_leaf` cites PR numbers and "late December 2026". The implementer discipline keeps PR tags and history out of comments. Sure.
- **Q2, one argument three times**: `faces_apart`'s doc, the comment above the stages, and the stages' own comments. Likely.

## Ran and read

Ran: the hunts, the cradle, 15 drives on each side, 6 mutants, the price, the topo rows above. Only read: the callers, `k_stats`, `in_plane`, the DESIGN and ERROR-DESIGN clauses. Not run by me: the editor-core rows as tests, any slow set, the tours. About 120 of the hunt's draws panicked and count for nothing; those I looked at were my fixtures failing to build over a box.

# Decisions of the orchestrator

- **1 TAKEN, in this PR.** Each depth gap that clears speaks for the pair, so
  the order in which the two faces come in decides nothing. The same for
  `apart_in_plane`'s two roles. The red row comes over from the review's
  branch, asked both ways round.
- **2 TAKEN.** The body and the row's comment say what still keeps the
  document from certifying; a P1 row for the eight `CarrierRead::Clear` at
  the union, with the cause in ten lines if it is quickly found. The row of
  this PR names every reading that it lets stand, and fails on any other.
- **3 TAKEN.** Rows that go red for each half of `left` forgotten.
- **4: a P2 row**, with the seed.
- **5, 6: an answer each, five lines at most**: whether a refusal over a box
  can end final where a smaller box would read it, and whether `draft` acts
  on a refused pair. A fault is cured here if it takes ten lines, else a row.
- **Style.** Q4 taken, `off_all` made simpler if its use allows it. Q7, the
  captures: the door's contract says that an attempt hands nothing out so;
  the directions and the proposed aims are made by the tool that is there for
  a proposal, ahead of the door, unless that moves a record (then say how).
  Q3 with finding 2. Q2 taken, all three.
- **Q1's siblings** (`edges_apart.rs` `Reach::apart`, `shell.rs`
  `boxes_apart`): run each over a box against its members. One row for the
  class, P2, or P1 if a document reaches it. The body reports the sweep.
