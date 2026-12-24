# Review: a part is read by its feet once, and not twice (FULL)

Read `CLAUDE.md` first, and `docs/prompts/reviewer-style-lane.md` in full: that page is the second half of this review, beside the claims below.

**PR evgunter/cad#10430**, `embed/a-part-is-read-by-its-feet-once`, at the frozen head `77255ea4cd7`. PR 10325 is on main and merged in.

Read the PR body; its tracker row; `by_feet` and all that it calls (`read_piece`, `feet_of`, `will_fit`, `side_of_run`, `on_the_face`, `distance_to_trim`, `plane_feet`) in `crates/topo/src/clearance/part_distance.rs`; and `clears_every_stop`, `Reach` and `NearPiece` in `crates/topo/src/cell_region.rs`.

**Terms.** A **part** is an edge, or a stretch of one, beside a face. To read it **by its feet** is to cut it into pieces and ask of each whether a connected set of the face's carrier that holds its nearest points lies on one side of the face's **trim**, whose edges and vertices are its **stops**. Where every piece's does, one point says on which side the part's feet lie. A set that is cleared wrongly is a wrong side, with nothing to show it. A part that this reading does not decide goes on to the **cells**, which are dearer, and may end undecided there: a refusal.

Until now it was read twice: first with the part's own distance to the trim as all that clears a piece (up to 2,048 pieces), then with the stops too (up to 256). PR 10325 made a far stop cheap, so the first goes.

## Claims to falsify

Hypotheses about the tree, not findings. A correction to one is a finding.

1. **What the first reading cleared, the one reading clears.** For a piece that is no straight stretch beside a plane, by construction. For one that is, only its projection is asked now, and the claim is that the projection stands off the trim by the part's distance less the stretch's greatest carrier distance. Is that a distance from below, rounding included, and does it clear wherever the old set did?
2. **No part needs between 257 and 2,048 pieces.** The author counted `topo`'s rows and the tour. Look for a part that does: a long arc or spline that follows both the carrier and a curved trim a few bands off, at 1e-9 and at 1e-12, at a millimetre and at a hundred metres. If the cells then clear it as before, say at what cost. If it ends as a refusal of a body that main accepts, that is a MAJOR.
3. **`will_fit` hands on no part that the first reading held**, now that its budget is the smaller one from the start.
4. **`apart` for a set about something that is not the part's own piece** (the projection, the box of feet) is never more than the truth. A box of feet holds points that are no foot.
5. **`Reach::runs` is needed by nobody.** Every caller of `clears_every_stop` wants the run where nothing cheaper clears. Say what the callers that asked without runs lose.
6. **Cost.** A face with hundreds of stops and a part far from it; a straight part beside a plane face with many round holes; the turned pipes that the change is for. Is anything dearer?
7. **The rows can go red**: mutate each term yourself, the subtraction in 1 above all.
8. **The docs, the tracker row, and the PR body** say what is true on this head. The doc of `by_feet` is long: is each paragraph still about what is there?
9. **Would you have built it so?** What else in this file is there only because there were two readings?

## Runs

Your probes and mutants only. One `CARGO_TARGET_DIR` outside the checkout; one build at a time; no slow set, no hosted run. Push probes to a branch of your own, `embed/a-part-is-read-by-its-feet-once-review-<random>`, and nothing else anywhere.

## The report

Send it to the orchestrator by `send_message` (`session_018u3gVFQSECnnYvnvggrF2a`), at most 180 lines, then end your turn. **Never name your model**, in the report or a commit, and put no `Co-Authored-By` trailer on a commit. It carries:
- a **verdict**: APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT;
- **MAJOR / MINOR / NOTE** findings: each claim answered (held, falsified, could not tell); each MAJOR marked DEMONSTRATED or BY-INSPECTION; each finding's class (code, test gap, contract or API, doc or claim only);
- a **`## Style`** section in the form the style lane sets, naming which of its questions you exercised;
- **spec deviations**, reported and not;
- a **rubric**: idiom and structure, test quality, doc and comment honesty, each 1 to 5 with one line of evidence;
- **what you executed** as against only read, and the wall-clock time taken.

Begin the first line with `FEET ONCE REVIEW` and nothing else identifying.
