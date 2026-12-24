# Review: a head beside a side that is a point (FULL)

Read `CLAUDE.md` first, and `docs/prompts/reviewer-style-lane.md` in full: that page is the second half of this review, beside the claims below.

**PR evgunter/cad#10484**, `embed/a-heads-side-is-asked-once`, at the frozen head `7c7df848727`, on main.

Read the PR body; its tracker row; `witness`, `side_of_station`, `chart_clearance` and `path_on_face` in `crates/topo/src/cell_region.rs`; and in `crates/topo/src/clearance/part_distance.rs` all of the head's reading: from `head_to` down, `course`, `run_off`, `gives_up`, `leave`, `piece_within`, and `Feet` whole with the chart search it calls. Then the rows, `clearance/path_rows.rs` and `clearance/head_end_rows.rs`.

**Terms.** An edge that ends on a face, or leaves it, has a **head**: the stretch at that end which stays within a level of the face (11 ε). A head's length is found by a guess in plain values and then certified piece by piece, each piece by a **stratum** of the face: one of its vertices, one edge, or a **path** of its chart between the two **feet** of the piece's ends. What is left of the edge past its heads is its **rest**, which another reading shows clear of the face. Nothing on main asks for a head yet: evgunter/cad#10220 wires it, and each head that ends too early leaves a rest that cannot clear, and a valid body refused.

What was wrong: beside a **collapsed side** of a spline chart (a side of its domain that is one point in space, as at the tip of a lune lofted from arcs) every parameter along the side is a foot of the same point, so the search stuck there, paths between two such feet went the wrong way, and the side of the trim was asked many times at a dear price. Valid lofts were refused, and one square took 92 to 234 s in one head.

## Claims to falsify

Hypotheses about the tree, not findings. A correction to one is a finding.

1. **A certified piece is within the level of the face as trimmed**, whatever start, ray or lead the search took. The new leads and starts only choose; what certifies is unchanged. Say which lines certify, and check that no guess flows into one. Against brute force: sample points on certified pieces and measure to the trimmed face.
2. **A head never ends early for want of a foot**, beside a collapsed side: edges that leave it at all angles, in the chart's interior directions and along its two neighbouring sides; collapsed at the start and the end of either parameter; both sides collapsed; a side nearly collapsed (1e-9, 1e-7 and 1e-5 long).
3. **Feet beside a crease, a seam, and a cone's apex read as before.** The change is meant for sides that are points. What else goes through the new starts and leads?
4. **The side of the trim is asked only where the answer hangs on it**, and where it is skipped the end is the same as if it had been asked. A foot off the face, taken for one on it, ends a head at the wrong place.
5. **A spline station placed in its chart is placed right, also where a stop of the trim has no certified error** (`witness`; before, such a face's station went to the point door). This is certified reading, and the walk on main reads by it: a wrong side here is a silent wrong verdict today. Look for a station that the chart places and that lies on the other side, or in the band of the trim: an edge whose chart image is fitted, a trim that runs along a seam, a closed chart, a chart folded or slanted, a side that is a point. Then the other way: a station the point door placed and the chart leaves undecided.
6. **A chain of paths is one connected path** and none of its links crosses a stop: straight on, and along either axis, from either end, up to 32 links, across a seam, and beside the side that is a point, where every place along it is one point in space. A link that passes over a hole of the trim between two readings would be a wrong inside.
7. **More leads for a path cost nothing where the first one serves.** Time heads beside planes, cylinders and ordinary splines, before and after.
8. **The rows can go red**: mutate each new choice yourself, and each constant (how many leads, where the search starts again).
9. **The docs, the tracker row, and the PR body** say what is true on this head.
10. **Would you have built it so?** In particular: is a side that is a point handled where the chart is described, or patched at each reader? How many places in `topo` now ask whether a side has collapsed?

## Runs

Your probes and mutants only. One `CARGO_TARGET_DIR` outside the checkout; one build at a time; no slow set, no hosted run. Push probes to a branch of your own, `embed/a-heads-side-is-asked-once-review-<random>`, and nothing else anywhere.

## The report

Send it to the orchestrator by `send_message` (`session_018u3gVFQSECnnYvnvggrF2a`), at most 180 lines, then end your turn. **Never name your model**, in the report or a commit, and put no `Co-Authored-By` trailer on a commit. It carries:
- a **verdict**: APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT;
- **MAJOR / MINOR / NOTE** findings: each claim answered (held, falsified, could not tell); each MAJOR marked DEMONSTRATED or BY-INSPECTION; each finding's class (code, test gap, contract or API, doc or claim only);
- a **`## Style`** section in the form the style lane sets, naming which of its questions you exercised;
- **spec deviations**, reported and not;
- a **rubric**: idiom and structure, test quality, doc and comment honesty, each 1 to 5 with one line of evidence;
- **what you executed** as against only read, and the wall-clock time taken.

Begin the first line with `HEAD'S END REVIEW` and nothing else identifying.
