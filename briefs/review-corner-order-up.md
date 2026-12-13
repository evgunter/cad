**You are a reviewer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:** `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (binding: the standing second half of this review); `memories/review-and-dependency-policy.md`; `memories/refusal-text-is-not-cause.md`; `memories/output-stability-as-justification.md`.

**This is a FULL review: claims to falsify and the style lane.** Work alone: read no other reviewer's branch, report or probe of this unit, and message no session but the orchestrator. Your own probe branch is `embed/corner-order-up-review-` followed by six random hex characters you generate now; open no PR.

## What you are reviewing

**PR 9110, `embed/corner-order-up`**, at the frozen head `79b73784fd935fc3724a53bb4d48abf8ea5a94ea` (`git fetch origin embed/corner-order-up embed/widths-as-signs && git checkout --detach 79b73784fd`). It is stacked on `embed/widths-as-signs` (PR 9120, under its own review), and its base is that branch's frozen head `3b6b60477ef97bb6c793c4aee96b2df8ba04322d`. Review `git diff 3b6b60477e...79b73784fd` only. That diff covers:
- `crates/topo/src/injective.rs` (about 720 lines);
- a new `crates/topo/src/order_two.rs`;
- `crates/geom-brep/src/pcurve_cache/rate.rs` and a new `rate_rows.rs`;
- `crates/geom-brep/src/lib.rs`;
- one row in `crates/sweep/tests/band_turn_overrun_fillet_model.rs`;
- the endpoint census in `crates/geom-core/tests/certified_endpoint_census.rs`;
- `.config/nextest.toml`;
- row files under `work/`.

Widths-as-signs' changes are not yours to review, but you may read them where this unit's code sits on them.

Read in full:
- the PR body (`gh api repos/evgunter/cad/pulls/9110 --jq .body`; `gh pr` porcelain does not work here);
- the unit's row on the head, `work/embed/a-straight-angle-corner-of-one-face-is-read-one-order-up.md`;
- the two rows it files;
- `docs/DESIGN.md`'s `[topology.tiers]` from "The piece's **order of contact**" through the straight-angle paragraph. This is the ratified contract this unit builds, settled with the owner on PR 8624.

**Terms.** ε is the tolerance (1e-9 m by default). *The band* is ε to K·ε (K = 10). *The embedding question* (`topo::clearance::embedded`) asks whether a finished body's surface meets itself. It walks pairs of cells (chart rectangles) of pairs of faces, and clears a pair by distance or certifies it by a local certificate (`crate::injective`: a separator's sign, with no distance in it). *A corner reader* (`leaves_line`, `leaves_curve`, `leaving`, from `walk_from_vertex` and the corner presentations) decides on which side of one edge's curve continued past a vertex the face's other edge lies. *A straight angle*: the face's two edges leave the vertex along opposite rays, so the second edge is tangent to the first's continuation, and the first-order rate is zero at the vertex.

**The change.** Where the rate's enclosure at the vertex's own parameter holds zero, the piece at the vertex is read at order two:
- **The bend:** the height's second derivative over the piece, decided one sign off its enclosure and held against no band.
- **The depth:** rate² ÷ (2 × least bend), in metres through the chart's speed, decided within ε. It is conceded on its own (a new site, `self_intersection_corner_depth`), beside `on_vertex` and not summed with it.

Bend onto the face's side and depth within ε: the corner is read from the first edge. Otherwise the walk answers what it answered for an unread piece. The reading is built from:
- `side_at_order_two` in `injective.rs`, over the shared `order_two::depth_within`;
- `geom_brep::Pcurve::second_rate_box`, a closed form for a harmonic image and an iso line, `NoClosedForm` for every other kind.

It is read in all three corner readers, only at a straight angle: the horn (both edges along one ray) is tier 3's and is not read, and nor is `OnShared::Both`.

**Ruled by the orchestrator, which you may dispute with evidence:**
- The design contract above stands. What is reviewed is whether the code is it.
- Out of this unit:
  - the one-curve fallback ("read as one curve through the vertex") is EMBEDCHART's row `a-cylinder-or-cone-reflex-line-corner-is-read-by-no-run`;
  - the horn is tier 3's;
  - `OnShared::Both` is not read;
  - the arc rim's second derivative has no reader (filed).
- The depth function `order_two::depth_within` is shared with the contact-depth unit, which reads the body's tangency. This unit reads the proof's.
- EMBEDSMOOTH's PR 8900 (second order across a tangent seam), on main but not merged here, shares no code with this unit. Whether one chain may carry both concessions is an open question logged with that program, not a finding against this unit.
- Rules of this program:
  - a reading that newly certifies lands with a body beside it that must still refuse, on its live path;
  - no body main certifies may refuse on the unit's head;
  - a mutant counts only if it was built and went red on a row named in the report.

## Claims to falsify

The dispatcher's statement of what the PR asserts: hypotheses about the tree, not findings. A correction to one is a finding.

1. **The order-two argument is sound at the site.** Taylor: over the piece the height is at least height(0) + r·s + b·s²/2, whose least is −r²/(2b), so the second edge stands on the bend's side beside the vertex except within the depth. Check it line by line against `side_at_order_two` and `depth_within`:
   - Is `r` the largest first derivative on what is shared, as the contract says, and is `b` the least second derivative over the WHOLE piece?
   - Is `s` measured from the vertex in the parameter the derivatives are taken in, and is the depth carried into metres through the chart's speed bounded the right way (an upper bound on metres)?
   - Is the sign "even in s" (signed by the face's side alone) right on both sides of the vertex, at the near and the far corner (`line_away` negated)?
   - Is height(0) zero only to within the stored data, and is that the part `on_vertex` concedes and not summed in?
   - Any input where the reading says "read from the first edge" and the second edge crosses the first's continuation by more than ε is a MAJOR.
2. **The enclosure holds.** `second_rate_box` for the harmonic image (`−pa·cos t − pb·sin t`) and the iso line (zero). Is it an enclosure of the true second derivative over the piece, at f64 and Interval, through the frame's linear map? Is `rate_box`'s isotonicity what the reading relies on? The body says it is exact for the closed forms and the arc rims, and only to rounding (7e−14) for a projected net, which the reader never accepts. Confirm that no projected or general kind reaches `side_at_order_two` with a box. The tightness row asserts width ≤ 1.5 × piece width × steepest third derivative: is that bound the right one, and is it red when the box degrades?
3. **It is read only where the contract says.** Only at a straight angle, only where the first order's enclosure holds zero at the vertex's own parameter:
   - Can a horn, a cusp, a corner with `OnShared::Both`, a corner that is not a straight angle, or a piece not at the vertex reach `side_at_order_two`?
   - Is `line_away` right at a lens (main's `c.lens`, where the body says it is `None`) and at the quadrant's legs?
   - Is the `onward` guard in `leaves_curve` and `leaving` the same test as `line_away` in `leaves_line`, or a different one that admits more?
4. **Must refuse, and must stay unread, on the live path.** The rows:
   - `a_curve_tangent_to_a_rim_at_the_corner_is_not_read_by_the_line`;
   - the horn row `a_straight_angle_off_a_line_is_read_by_its_bend_over_the_piece`;
   - the cusp row `a_curved_next_edge_running_back_on_both_axes_is_structural`;
   - `a_depth_past_the_band_is_not_conceded` (the depth at 0.5 × the band's zero is conceded and read, at 1.15 × it is not).

   These are presentation fixtures. Build bodies of your own where a face's corner is a straight angle and the second edge bends AWAY from the face, or bends toward it with a depth past ε (an edge that dips across the continuation and comes back), with the crossing only beside the vertex. Try plane faces with a line and an arc, a cylinder's ruling and an ellipse, and a fillet's tangent joint. Each at both scalars, as built and turned. Any `Embedded` on a body that is not valid is a MAJOR.
5. **The witness.** `the_box_corner_leaning_square_reads_its_straight_angle_corner_at_order_two`: plane `2v1` against cylinder `12v1`, asked alone, both fillet orders, `Embedded` (50 splits, 2 certified), presented by the line reading at `14v1`, rate at the vertex about 1e−323, least bend about 0.1, depth about 6e−323 m. The whole body still refuses elsewhere (a filed row). By your own measure, is the pair valid at that corner? Does the row go red with the reading off?
6. **No body main certifies refuses; what moved.** The body's populations:
   - topo + geom-brep: 7927 rows, 18 walks let through on 13 rows, no door verdict moving;
   - sweep's 25 embedding modules: 19,400 walks on 14 rows, verdicts differing on/off only on the witness;
   - the tour: not re-run since `7eb62cd5f3`.

   The 9 bodies that once moved Refused → Embedded now certify with the reading off too. Spot-check six sweep rows of your choosing, including two where walks were let through: what do the let-through walks decide, and would any of them be wrong if the reading were wrong? Re-run the tour walk on the head against its base if your box allows; otherwise say so.
7. **Rows re-stated with twins.** Three rows changed what they pin at a tangent join, each with a bend-away twin that keeps the old reading. For each pair, is the new expectation what the contract gives, and does the twin really exercise the other branch (would it go red if the reading ignored the bend's sign)?
8. **Mutants.** Re-run the PR's list by its definitions, at least these five:
   - the depth bound dropped;
   - the bend read at the vertex's point;
   - the face side flipped;
   - the horn guard dropped;
   - order two off in each reader.

   Add your own:
   - the least bend replaced by the bend at the piece's far end;
   - the depth not carried through the chart speed;
   - `depth_within` summing `on_vertex`'s concession;
   - `line_away` not negated at the far corner;
   - `second_rate_box` returning the rate box.

   A mutant that survives and turns a body that is not valid `Embedded` is a MAJOR.
9. **The census reads ask.** The body says every endpoint read this unit adds is behind an `is_certified` ask: τ_a's sign in `graph_jet`, `line_away`'s `vm_far − vm`, the horn test's `along`, `side_at_order_two`, `second_rate`. Run geom-core's `certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned` with `--run-ignored all --ignore-default-filter` on the head. Then read each new read for an enclosure's ends compared without the ask.
10. **The class sweep.** The pattern is the decision sites `SELF_INTERSECTION_CORNER_DEPARTS` and `SELF_INTERSECTION_CORNER` in `injective.rs`, and the hit list is in the body. Find a first-order sign at a corner, read where it vanishes at the vertex, that the sweep missed. Or say you looked and where.
11. **Docs say what the code does.** The module docs' eighth concession, `side_at_order_two`'s and `depth_within`'s docs, the doc of every touched reader, and the two filings. Is each sentence true on the head, and does each filing say what was measured and no more, at a band right by `work/README.md`'s definitions?

## Emphasis for the style lane

- **One reading, three readers.** The reading sits in `leaves_line`, `leaves_curve` and `leaving`. Is it one function called alike, and is the guard that admits it one test or three spellings?
- **The argument at the site.** Can a reader check the Taylor bound, its direction and the units of the depth against the code from `side_at_order_two`'s doc alone?
- **`order_two.rs` as a shared home.** Is it corner-free, as the body says, and does its doc say what its caller must supply?
- **Doc and row honesty**, and Q8: read `side_at_order_two`, `order_two.rs`, `second_rate_box`, the three readers' changed regions, `graph_jet` and `present_line_corner`'s changes, and every added or re-stated row in full. Say what you did not read.

## Runs

Reviewer runs are unique signal only. That means your own probes and mutants, plus the author's mutants re-run on this head, each stated by its definition in your report so anyone can re-run it. Your verdict rests on what you run yourself and on the author's listed runs, which you may spot-check; the orchestrator reads hosted CI.
- **Build:** one `CARGO_TARGET_DIR` outside the checkout (`/home/user/review-target`). A cold build is 16 to 20 minutes, so build once, and run one build at a time. On a box this size, gate-profile builds of the sweep tests need `CARGO_BUILD_JOBS=3` or the compiler is killed for memory.
- **Long runs:** launch anything that outlives a 600 s foreground call `setsid`-detached and poll it in the foreground; never arm a waiter.
- **Scratch:** keep private scratch in `~/.local/share/cad-work/corner-order-up-review/`.
- **What not to run:** the slow sets whole, since several of main's boolean rows do not finish. The fast set is `cargo nextest run --profile ci`.
- **Pushing:** push probes to your own probe branch (named above), open no PR, and do not push to `embed/corner-order-up` or `embed/widths-as-signs`.

## The report

Send it to the orchestrator with the `send_message` tool of the `claude-code-remote` MCP server (`session_id: session_018u3gVFQSECnnYvnvggrF2a`), at most 220 lines, then end your turn. **Never name your model**, in the report or in a commit, and put no `Co-Authored-By` trailer on a commit. It carries:
- a **verdict** on the ladder APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT;
- **MAJOR / MINOR / NOTE** findings, with each claim above answered (held, falsified, or could not tell). Mark each MAJOR DEMONSTRATED (a red probe, a mutant gone red or surviving, a measured wrong value) or BY-INSPECTION, and give its defect class (code, test gap, contract or API, doc or claim only);
- a **`## Style`** section in the form the style-lane document sets (file and line, two to five sentences, `sure` / `likely` / `unsure`, no proposed fixes, the long tail included), saying which of its questions you actually exercised;
- **spec deviations**, the ones the author reported and any it did not;
- a **rubric**: idiom and structure, test quality, doc and comment honesty, each 1 to 5 with one line of evidence;
- **what you executed** as against what you only read, and the wall-clock time the review took.
