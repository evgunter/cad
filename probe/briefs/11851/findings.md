# Review of PR 11851 at b8d0befb5e4

**Verdict: APPROVE-WITH-FIXES. The MAJOR has to be fixed before the merge.**

The cylinder's foot holds up, and so does the gain on press fits. The first change, in `passes`, is argued for every carrier but is true only for lines, and for circles smaller boxes than their radius. On an ellipse's or a spiric's edge, a box now reads clear and leaves nothing over members that read the edge met. Main leaves the reading there.

Probes are pushed to `review/a-press-fit-in-an-extruded-bore` at c2d5e4592b1: one red row in `/root/.local/share/cad-work/rv-11851/crates/topo/src/solid_contain/curved_edges.rs`, and the drives under `probe/reviews/11851/`. The `sweep` red about the order of what is left (`a_corner_of_two_arcs_undecided_past_the_counts_turn_is_on_no_record`) is being cured elsewhere, so I did not look at it. The paths below are from `/root/.local/share/cad-work/rv-11851/`, with line numbers of the frozen head.

## MAJOR

**M1. A box reads clear of an ellipse's or a spiric's edge, with nothing left, over members that do not. DEMONSTRATED in the kernel's own `passes`, sure. Claim 1 is false.** (`crates/topo/src/solid_contain/curved_edges.rs:384-419`)

- **The argument that fails.** The comment, the `why` and the body all say that where the second reading is clear too, every member ends alike. That needs the second reading to hold every member's own. An ellipse's or a spiric's foot is searched from the box's middle and admitted as one number, so the box can read clear on the middle's foot while an end member's foot is within the band.
- **The red row**, on the frozen source at ε 1e-9:

| edge | box width | box here | box on main | member at the near end |
|---|---|---|---|---|
| ellipse 0.35 × 0.25 | 2.3 ε | clear, 0 left | clear, 1 left | inside (met), 1 left |
| spiric, torus 2 / 0.5 | 1.5 ε | clear, 0 left | clear, 1 left | inside, unplaced, 2 left |

- **How often.** I drew boxes that hold a member not shown clear, 20,000 per kind at Interval, on a copy of `passes`. Those where main leaves the reading, this PR leaves nothing, and a member is not clear:

| edge | such boxes | how narrow |
|---|---|---|
| ellipse | 432 | 2 are a few ε wide, the rest 0.06 or wider |
| circle | 509 | none narrower than about its radius (it needs the circle's axis in the box) |
| spiric | 285 | 10 are a few ε wide |
| line | 0 | none |

  At Sym over Interval, 1,500 per kind, the ellipse gives 30, of which 11 are a few ε wide. The ones a few ε wide matter most, since a subdivided leaf reaches that size.
- **It undoes the tracker's account.** `work/attempts/a-rays-walk-past-a-spline-edge-forgets-the-reach-that-parts-its-members.md` (P1, "It certifies wrongly, and is reached") says the closed-form arm is safe because it asks `answers`, "so only the walked carriers are left". Here that sentence stops being true.
- **What I could not show.** No body comes out wrong. In `point_in_solid` on a pipe under a shallow oblique roof (15,000 boxes) and on a cut cylinder's ellipse edges (1,536 boxes), no box answered over another member's record, and the tallies were the same with main's `passes`. So the drives did not reach the case, or the face's own reading covers it. I did not prove which.
- Every gain that I measured is on line seams.

## MINOR

**m1. Nothing goes red if the reading is also dropped where the second reading is unread. DEMONSTRATED in part, likely.** This is my mutant: it drops the reading as well on `Unwalked`, `End` and an unplaced `Inside`. All three `editor-core` rows stay green under it (run). The `topo` row's second half ends in a placed `Inside`, read on the copy, so it should stay green too (not run in the kernel). So the condition is pinned against "always" and "never", and not against the arms between.

**m2. The new silence does not meet its door's contract. BY-INSPECTION, sure.** The site now takes `prunes` first and leaves nothing on a clear. `one_sided`'s doc (`crates/geom-core/src/k_stats.rs:4332-4336`) asks for a `why` that is a proof and says so, or that names a draw of boxes against members. This `why` does neither. The draw it asks for is the one that finds M1.

**m3. The body's list of the foot's callers is incomplete. BY-INSPECTION, sure.** "Every caller that was found hands it a point near the wall" misses `stands_within` (`crates/topo/src/clearance/part_distance.rs`, about 3745), which hands it a whole cell's box of another face at Interval. It also misses that `crates/mesh/src/join.rs:620` hands it the midpoint of a side, which can lie near the axis when the side spans nearly half a turn. Neither is harmed, since claims 4 and 5 hold there as well.

## NOTE

- **n1. "The same worst error at every distance" is nearly true. DEMONSTRATED, sure.** Against high precision over origins 0, 1, 1e3, 1e6 and distances 1e-6 to 1e6 radii, new over old is 1.00 in most cells, 0.85 at best and 1.08 at worst. A separate Python emulation gave up to 1.12 on the wall. The derivative at Dual agrees to 1.4e-14.
- **n2. A foot disappears very near the axis. DEMONSTRATED, sure.** At radius 1, 1e-154 off the axis still has a foot. 1e-155 and 1e-160 now have none, where the old form had one. No model reaches it, but the doc's list of `None` cases (`crates/geom/src/chart_point.rs:518-528`) does not name it; only an inline comment does. The body's "On the axis there is no foot, as before" passes over it.
- **n3. Where a held point is not its own foot (claim 6). DEMONSTRATED, sure.** It is its own by expression on the reference direction, off it by cos and sin of 0.7 or of a boxed angle, with the wall moved, and with the axis turned by 0.7 or by a boxed angle. It stays open for an axis stated (0.6, 0.8) in `f64`, and for a point stated 3-4-5 off the reference direction, where the squares do not sum to one exactly. The old form is open there too. The body does not say so.
- **n4. The body understates the gain. DEMONSTRATED, sure.** Boxing only the bore's radius round a loose pin also goes from 0 of 4 parts to the whole in one.
- **n5. The sliding pin's row is not vacuous (claim 7), but does not say so. DEMONSTRATED, sure.** At all four compared boxes every node has a value, with 9,591 verdicts and nothing open. Over the box that holds zero, main leaves 8 `Clear` readings and this leaves none; the 16 `Across` and 4 `Apart` stay, as the body says. The row asserts neither that the nodes have values nor that a ray was read, so it would pass if all four were refused early alike.
- **n6. Silent on main too, on the copy.** 6 of 20,000 spiric boxes, and 1 of 1,500 ellipse boxes at Sym, read clear and leave nothing with main's form as well, over a member that is not clear. Not this PR's; it belongs beside the P1 row.
- **n7.** The slow set is outstanding by the body's own words. 20 to 40 % of `f64` feet change in the last bits, so a slow golden could move.

## Claims

| # | result |
|---|---|
| 1 | False on ellipse and spiric, and on a circle when the box holds its axis. Holds on lines (20,000 draws, none). |
| 2 | Boxes against members compared on four kinds, at Interval and Sym. Whole records compared only on the sliding pin. |
| 3 | Holds by reading. `passes` is called by `read` and `narrow` alone, and both walks drop step verdicts. |
| 4 | Holds, with n1 and n2. |
| 5 | Holds at Interval: none of 99,642 coordinates is wider, with axis, radius and point moving together. Not measured at Sym over Interval. |
| 6 | Holds, with n3's exceptions. |
| 7 | The body's table is right where I ran it: either change alone leaves the press fit red, the sliding pin is red without the first change, the old foot reddens the first `geom` row and the shorter form both. The foot without the square is also caught, by the first `geom` row and the press fit. m1's mutant is not caught. "Dropped always" against the `topo` row was not run. |

**My own search**, up to 4 parts each, by certified parts, main against here:

| boxed | main | here |
|---|---|---|
| press fit, radius ± 0.1 % and ± 1 % | 0 | 1, whole |
| press fit, radius ± 1e-5 | 1, whole | 1, whole |
| press fit, radius and height | 0 | 1, whole |
| loose pin, bore's radius | 0 | 1, whole |
| height alone, press or loose | 1, whole | 1, whole |
| loose pin, offset in x, or in y | 2 of 4 | 2 of 4 |
| offset x with radius, or x with y | 0 | 0 |

Nothing that certifies on main is lost. I did not check these parts against their members beyond what `drive` does itself, and I did not drive revolved or lofted walls with seams.

## Style

Exercised: Q1, Q2, Q3, Q4, Q7. Not exercised: Q5, Q6, Q8. The first two findings matter most.

- **Q2, a comment that carries a false argument.** `curved_edges.rs:384-391`. Two texts, the comment and the `why`, state one rule, and both state it for every carrier. A reader of the ellipse case is told that it was considered. Nothing marks that the reasoning rests on closed-form feet. Sure.
- **Q7, no door names this way of leaving a reading.** `curved_edges.rs:417`. `let _ = off.answers(SizedPass::Positive)` calls a question for its side effect and discards the answer of a `#[must_use]` function. It is the only such use of `answers` in the tree. The class is a test whose reading stays or goes by what a later reading says, which `one_sided`'s "which of two it is" does not describe. Sure.
- **Q1, two spellings of one step in `Surface::foot`.** `chart_point.rs:559-572` against the sphere and torus arms. The cylinder scales the offset; the other two go `radius` along a unit direction. The new P3 row says that the sphere and the torus "take the same form", so the split is known, and it leaves a reader to ask which is right. The cone differs in kind. Likely.
- **Q2, comment longer than code.** `chart_point.rs:560-567` argues in eight lines for four of code, and the table row and the first `geom` row's doc make the same argument. Sure.
- **Q3, a test that does not state its premise.** `crates/editor-core/tests/a_pin_in_a_ring_certifies_over_a_box.rs`, the sliding pin. Its doc explains rays by line and by end, and its body never shows that one was cast (n5). Its doc also carries a `Not yet` paragraph longer than the assertion. Sure.
- **Q4, words that relied on the old foot.** I found none left in the crates' READMEs or DESIGN.md. The table's cylinder row was updated and the `None` list was not (n2). Likely.

## What I ran, and what I only read

- **Ran:** the red row and the PR's `topo` row on the frozen source; both `geom` rows under three mutants; the PR's three `editor-core` rows at this head, with main's forms, with each change alone, and under the "always dropped" and m1 mutants, plus the press fit without the square; the drives above; the foot against high precision; the tracker's lint.
- **How main was compared:** by switching these two functions to main's forms inside this head's tree. I did not build main.
- **All at ε 1e-9.** I did not repeat the body's 1e-6 and 1.37e-12 columns or its corpus figure, and ran no whole suite.
- **Only read:** claim 3, the callers of the foot, m2, the tracker rows.
- **Something to know:** my first `topo` test build was killed for lack of memory while a test binary of mine ran beside it, at about 11:55 to 12:10 UTC. If a job of yours died then, that may be why. The second build ran without mine beside it.
- The worktree is at c2d5e4592b1, one commit past the frozen head, with the probe row in it. The target directory is left in place.

---

# Decisions of the orchestrator (2026-12-27T13:00Z)

**Mergeable once M1 is cured.** My own read had passed this argument, and it was wrong for the same reason as the comment: "where the second reading is clear too, every member ends alike" needs a second reading that holds every member's own.

- **M1: TAKEN.** The rule: *an undecided reading is dropped only where the reading behind it is an enclosure over the whole box.* A foot that is searched from the box's middle and admitted as one number is not one.
  1. Drop it where the carrier's foot is an expression of the point over the box (today the line). Everywhere else the reading stays, as on main. The circle stays with main as well: its foot fails where the box holds the axis, and no gain was measured there.
  2. Whether a carrier's foot encloses is a fact about the carrier. If geom already says it somewhere (a foot in closed form against a searched one), ask that. If not, one method beside `foot` with its reason, and no `matches!` on a kind in `passes`.
  3. The review's red row (both edges) and its draw come in as rows: boxes against members on line, circle, ellipse and spiric, some a few ε wide, at `Interval` and at `Sym`. The assertion is that where a member is not clear, a clear box leaves something. They are seen red under the reviewed form.
  4. The press fit's figures (the body's table and the review's own search) are taken again on the new form. The review says that every gain is on line seams, so nothing should move. If something does, write to me before going on.
- **The order of what is left** (`k_stats::read_behind`, agreed already) goes with it: `read_behind(test, run, keeps)` is the door for a test that stays or goes by what is behind it. That also ends the discarded `answers` (Style, Q7) and gives m2 its place.
- **m1: TAKEN.** One row for each arm between "always" and "never" that can be posed (`Unwalked`, `End`, an unplaced `Inside`): the reading stays. An arm that cannot be posed is said to be so in one line of the PR body.
- **m2: TAKEN.** The `why` names the drawn row of M1.3, or is the proof for a line.
- **m3, n1, n3, n4: body.** The two callers named, "within a tenth of the old error" for "the same worst error", the two statements for which a held point is not its own foot by form, and the gain on a loose pin.
- **n2: TAKEN.** The list of `None` cases names a point too near the axis for its square to be a number.
- **n5: TAKEN.** The sliding pin's row asserts that every node has a value and that a ray was read.
- **n6: TAKEN** as evidence in ATTEMPTS' P1 row (`a-rays-walk-past-a-spline-edge-forgets-…`): main also reads clear with nothing left on a searched foot, 6 of 20,000 spirics and 1 of 1,500 ellipses at `Sym`. The row's sentence "only the walked carriers are left" is corrected with it.
- **n7:** nothing. The slow sets of topo, geom, mesh, step-import and sweep have been read since. editor-core's runs.
- **Style:** the comment of `passes` says one thing once, and the foot's eight lines become two or three with the table as their home. Q1 stands in the P3 row.

**Main has moved under this PR**: it conflicts in `.config/nextest.toml` and in `crates/geom/src/chart_point.rs`, since PR 11785 stores a cone as `geom::Cone`.

After the fix pass: rows at 1e-9, 1e-6 and 1.37e-12, gates and doc gate by name, the hosted fast sets of geom, topo, sweep and editor-core, and the sweep and topo slow rows that count decisions. The orchestrator reads the delta. No second reading by the reviewer, provided that its draw is in the tree and green.
