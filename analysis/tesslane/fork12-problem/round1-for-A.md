# Round 1 (2026-12-14): the other designer's first report

Both first reports are in and they differ. Below is the other designer's report, whole and unedited (its option letters are its own and are not yours; name options by what they do when you answer). Its `For the orchestrator` section is included because it holds what it read, computed and assumed.

Answer by `send_message`, in this order:
1. **What in it moves you, and what does not**, each with the argument or fact that decides it. Change your answer only on an argument or a fact you can state.
2. **Is your own earlier argument answered by it?** Say where it is and where it is not.
3. **Your recommendation now**, as a final state of the code and of the README text, with its confidence. If you now hold the other's answer, say so plainly; if you hold yours, say what would change your mind.
4. **Which measurement decides between the two answers.** The implementer's probe is running these now, in this order, and I will send you each result as it lands: (a) the rim-chord count against the column count on every swept cell, with the outcome; (b) columns laid at the rim's chord points, hacked, on the refusing cells at δ 1e9, 1, 0.3, 0.2, 0.1, with the signed removal on and off; (c) "any fold with a lattice node gives up its lattice nodes" over the ci set, the pole map and the cells; (d) the columns hack over the ci set and the pole map, and whether any face still takes a removal round; (e) the third corners of the rim triangles on the thin cells that mesh today, and whether an unfolded interior corner exists for each rim chord at r 0.05 after one removal round; (f) a thin torus whose two rims are chorded differently. Say if something is missing from that list, and what result of each would move you.

Keep the `## For Ev` and `## For the orchestrator` sections; `For Ev` is your current recommendation as you would have Ev read it now.

---

TESSLANE fork 12, designer report (statement: analysis/tesslane/fork12-problem). Nothing changed, pushed or commented.

## For Ev

**Recommendation (likely).** The faces that still refuse are one question, not two, and the answer is not a wider removal. Every refusing cell has the same cause: the face divides its own `u` window into columns, the rim divides its own arc into chords, and the two counts differ by one. Fix that where it starts: **where a rim runs along one of the face's chart axes, the lattice's lines across that axis pass through the rim's chord points.** Keep the sentence you signed on 2026-12-14 as it is; do not widen it.

**Premise check: two corrections.**

1. *The fold is not an accident of where columns land; it is a count.* The angular cap is 9/64 of a turn (50.625°). The rim's arc is 360° − 2·acos(c/R); the face's window is wider, 360° − 2·acos(c/(R − r)), because the box's section curve bulges past the rim's ends at the inner equator. Each is cut into ceil(span / 50.625°) pieces. I computed both counts for every cell the tracker row tables (tube 0.1, 0.05 and 0.02; all c of both sweeps, about 30 a tube). **The cells where the counts differ are exactly the cells that refuse, with no exception either way:**

   | tube | c | rim chords | face columns |
   |---|---|---|---|
   | 0.1 | 0.54, 0.55, 0.56, 0.58 | 5 | 6 |
   | 0.1 | 0.8, 0.85 | 6 | 7 |
   | 0.05 | 0.58 | 5 | 6 |
   | 0.05 | 0.85 | 6 | 7 |

   Tube 0.02 never differs, and never refuses. Where the counts agree, each column stands within a few degrees of a chord's end; where they differ by one, some column stands under a chord's middle. (Computed by me from the row's geometry; not run.)

2. *The tube-0.05 cells are not beyond any mesh at these chords.* The lane's report says no third corner on the face clears the rim chord. A corner within 17.5° of the chord's middle does not; one further off does, and a corner at the azimuth of the chord's end always does, at any thinness (there ρ·cos(w/2) < R·cos(w/2) because ρ < R). Tube 0.05 at c 0.5 and 0.56 meshes today with the same 50° chords, because its columns stand at the chords' ends. What is true is narrower: *removal* cannot mesh those two cells, since with 7 columns against 6 chords every column is near a chord's middle and every node goes.

**What the issue is evidence of.** The ratified bullet "Rim chords use the face's grid step" gives its reason as "a rim chord point that the grid did not place creates triangles the cell bound does not cover". Its means is an equal *step*. An equal step with a different count still leaves rim points the grid did not place, so the means does not meet the reason. On most faces that costs nothing. On the inner half of a thin torus, a node under a chord's middle is past the chord's line (the row's test, ρ·cos φ > R·cos(w/2)), the triangle is wound against the face, and nothing added inside it helps.

**The answers, as final states.**

- **A. One division (recommended).** A lattice line passes through each chord point of a rim that runs along that axis; past the rim's ends the lattice continues at the face's step. Makes true: on such a face every node stands at a chord's end azimuth, so the rim's triangles are the cell's triangles and the cell bound covers them, at any tube thickness. All eight cells then mesh with no fold and no removal (computed from the fold inequality, not run). It is local to the face: the chords stay shared and fixed, and columns become a list as rows already are. Leaves possible: a face whose two rims on one axis are chorded at different points (a cut that treats the top and bottom rim differently). No such body is in hand; it would keep the signed removal, and where the tube is thin it would refuse. Reversible: yes, it is how the lattice is laid.
- **B. The signed sentence alone.** Sound and regression-free (measured by the lane), but six of eight cells of a valid body keep refusing at today's eight pieces a turn, and the cause stays.
- **C. Wider removal** (give up every lattice node of any fold that also has a boundary point). Meshes the four tube-0.1 cells by taking out 14 nodes, which is most of the face's lattice; still refuses tube 0.05; and at δ 0.3 the δ correction puts points back into the same place and they fold again (measured by the lane on main and under the signed rule). It treats a face whose lattice is out of step with its rim by deleting the lattice. I would not take it. If removal is ever widened, "any lattice node of a fold" is the simpler wording and the signed reason ("the one corner the lane can give up") already covers it, but under A nothing measured asks for it.
- **D. Cut the rim chord at the folded node's azimuth.** Same aligned result as A, reached after a fold and by adding rim points (nearly double where counts differ), and it makes a face's triangulation feed back into chords two faces share. More mechanism for a coarser-than-needed answer; I rank it below A. It is the natural cure for the two-rims case A leaves, if a body ever shows it.

**Ratified text I would change.** One sentence added to "Rim chords use the face's grid step" (or to the clearance bullet's "runs both ways", which lists two relations and lacks this third): the principle (the rim's points and the lattice's lines on a shared axis are one division), then its current means (columns read from the rim's chord points). Provenance of what is there: the step rule and the clearance bullet are agent-written text you approved; the two additions of PR 8761 you approved on 2026-12-14 after a diagram ("this plan sounds good"), not in your own words (read from the fork log, row 8761; I did not re-derive it from git).

**Does the signed removal still earn its place under A?** Unknown, and worth one measurement. Its only changed outcomes so far are thin-torus cells, which A cures before any fold. On the sphere pole map it runs on 30 of 96 face meshings and changes no outcome. If under A it changes no outcome anywhere, it is a mechanism nothing needs and I would propose striking it; I do not recommend that on a guess.

**Confidence.** The count predicate fits every tabled cell: sure (computed). That it is the cause: likely. That A meshes all eight cells: likely (computed, not run). That A changes no outcome elsewhere: unsure, to be measured. That C is the wrong direction: likely.

## For the orchestrator

**Read:** CLAUDE.md, docs/prompts/designer.md, `[mesh.sizing]` whole, the tracker row whole, traces 6, 6a, 6b, 7b, 7d (both), 7e, 7f, 7h (both), 7i further, fork log row 8761, `trimmed.rs` (`Candidates`, `attempt`, `repeat_columns`, `lattice_candidates`' signature, `a_tube_thinner_than_its_sag_meshes_on_the_chart_lane`), `sizing.rs` (`PIECES_PER_TURN`, `MAX_ANGULAR_TURNS` = 9/64). **Not read:** `emit`, `chords::tighten`, `correction.rs`, `validate.rs`, PR 8761's body, the `chord-lens-cut` branch, the lane's later commits.

**Computed (python, by me):** the count table above; that an end-azimuth corner never folds; the lane's 17.5° figure (agrees). **Assumed:** the window is the widest u extent of the polygon (7b says it is read from polygon points, so a cell within about 1% of a count threshold could differ; c 0.54 at ratio 5.012 is the closest and it does refuse); the rim's count is ceil(arc / cap) at δ 1e9 and 1.

**Error in the brief / lane report:** "no third corner on the face clears it" and "needs finer rim chords (N or the chord pass)" are too strong, as premise check 2 says. The tracker row's "whether a body folds turns on where the lattice's columns fall" can be sharpened to the count predicate.

**Measurements that would settle it** (the lane's probe, N = 8, debug):
1. *A, hacked.* Where `tessellate_trimmed` calls `lattice_candidates((u0, u1), (v0, v1), nu, &rows)` for a torus face, replace the `nu` uniform columns with the u of each trim-polygon point that lies on a rim row (v equal to v0 or v1) strictly inside (u0, u1), deduplicated to 1e-9. Cells: tube 0.1 at c 0.54, 0.55, 0.56, 0.58, 0.8, 0.85, 0.95; tube 0.05 at c 0.58, 0.85; δ 1e9, 1, 0.3, 0.2, 0.1; removal on and off. Report outcome, fold rounds, removal rounds, corrections. I expect mesh, 0, 0 at δ 1e9 and 1; δ 0.3 and below is the open one (whether a correction point still lands past a chord).
2. *A over the suites.* The same hack on `mesh`'s ci set and the pole map: changed outcomes (count pins will move; ignore those), and whether any face still takes a removal round. This answers whether the signed removal earns its place under A.
3. *The predicate, cheaply, with no hack.* Log (rim chord count, `nu`) for the inner face on every swept cell and confirm refusal ⇔ the two differ. If one cell disagrees, my cause is wrong and A needs rethinking before anything goes to Ev.
4. *The case A leaves.* A thin torus (tube 0.1 and 0.05) cut so its top and bottom rims are chorded differently: the brick x in (c, 2), y in (0, 2) at c 0.8 and 0.85, or the corner brick of `a-thin-torus-less-a-corner-brick-refuses-folded-at-a-coarse-delta` at ring 1. With and without the hack. If it refuses under A, it is a tracker row of its own (cure: the chord pass, D above), not part of this fork.

**Left to the unit under A:** whether a rim's end points are columns or only its interior points; which rim is read when two disagree; columns within rounding of a second rim's points (a node 1e-16 inside a chord's span does not fold, since a fold there needs ρ within rounding of R, which the clearance forbids; worth a row); how `repeat_columns`' pole guard composes with listed columns; other analytic arms with a rim along an axis (sphere latitude circles, where the fold is the convex kind and removal already mends it).

**Off the question:** none filed. The lane's unread c 0.9 panic (boolean or its body, in the scratch `unwrap`) is still unread and may be a `topo` defect; it wants its own look.
