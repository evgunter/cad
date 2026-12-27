You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE unit, PR 11874, at the FROZEN HEAD that your prompt names. Your diff is `git diff $(git merge-base origin/main <head>) <head>`.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** Where a Boolean's result has an edge that lies in a face, and both faces of the edge go into that face's material, `slit::part_riders` parts the edge into two. The next such edge is found by the contact records. A parting that divides a face leaves its key on one half, and the records still named the key, so the next edge could be read as lying in the half that does not hold it. The PR carries the records over each parting as it is made, reads a divided boundary edge's own records on its two pieces, and takes "wholly in one face, partly in another" for a kernel defect. A record that lands on a wrong cell, twice, or nowhere is a wrong body or a wrong certificate. That is the risk here.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11874`, `.../issues/11874/comments`).
- `crates/topo/src/boolean/slit.rs`: the module's doc, `part_riders`, `over_parting`, `read_on_pieces`, `rest_on_boundary`, `riders`, `line_backing`, `floors`, `pass_into`, `divide` and `reduce`'s callers of them; `records::landings`; `crates/topo/src/lineage.rs`; the `Division` and `Fate` docs.
- The page that holds `[topology.records]`, and DESIGN's clauses on contact records.
- The two tracker rows that the PR closes with their "Done when", the two that it files, and `work/heldrecords/the-parting-carries-its-twins-and-joined-ends-by-hand.md`.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **Every record says something true of the body after each parting.** Write an oracle of your own that does not use `landings`: after `part_riders`, take each record's two cells and test by points whether their interiors meet, and take each pair of cells of the two operands whose interiors meet and look for its record. Run it on drawn results with two, three and more edges in one face, on faces with holes, where one edge of a pair is an arc, where a face is parted twice and then its divided half again, and where one edge lies in two faces. Look for a record that lands on both halves where it holds on one, a pair recorded twice, and a pair lost.
2. **The parting's own records.** The ones of the edge and its ends on the face are dropped, their twins are written by hand, and `coincident`'s go in only at the end. Can a later parting divide a cell that a row waiting in `coincident` names, or a twin's? Main refused `Recorded` in some such cases; that refusal is gone. Which cases did it stop, and is each right now?
3. **`MaterialOverlaps` is a defect and not a refusal of a right input.** The argument at the site: material behind two faces overlaps along the edge. Look for a valid pair of solids that reaches it: slits, a pinched edge, two sheets a hair apart, a face tangent along the edge, an edge lying in two faces of ONE solid that meet along it, a box over which one of the two readings is in the band. If a valid input reaches it, that is at least a MINOR and the site's argument is wrong.
4. **`rest_on_boundary`'s records on two pieces.** The boundary edge lies in another face, crosses another edge, coincides with one, or has other vertices rested on it, one at the very point of the split. Whole records of the result against the same solid with that edge split by hand beforehand.
5. **The order asks nothing.** The result's cells, records and names are the same in every turn of the join, both ways round, and whichever edge is parted first. Draw poses that the nine rows do not hold: three holes on one side, holes on two sides that share a corner, holes that touch each other as well as the side, an L's reflex side. Names too: does the piece that keeps the key ever decide what a face is CALLED?
6. **Over a box.** Whole decision records, box against members at the corners, the middle and at random, for a few of your own poses with one length moving, one member in the band among them. What `landings` decides now is asked after every parting and not once: does a later parting ask again what an earlier one answered, and can the two differ?
7. **`holes` 5225's `b ∖ a` says `ResultInvalid` (`PinchCornerCrossed`)**, not traced. Trace it far enough to say whether this PR hands over a wrong body there or a right one that the gate cannot read.
8. **The rows can fail**: three mutants, one that carries the records only at the end, one that leaves a divided boundary edge's record on the piece that kept the key, one of your own in `over_parting`.
9. **It holds on today's main.** Merge `origin/main` in a scratch worktree, compile it, tests too, and run the changed files' rows there.

Price: `over_parting` reads all records after each parting. Time a plate with twenty and with sixty holes on its side, main against head, where both build.

**Weigh in the style lane:** Q1 (is `read_on_pieces` the only carry now? what `rest_on_boundary` and `divide` still do by hand beside it), Q2, Q4 (who else relied on the refusal `Recorded` or on the pass at the end), Q8 (`slit.rs` as a whole).

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, one build at a time; optimise (`CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`) for the hunts and the timings. Prefer the foreground. Never end a turn with a run pending.
- What is enough: topo's unit tests for the readers, a small crate of your own outside the workspace that uses topo's and sweep's public API and `test_support` for the hunts, and nothing whole. topo's test binary takes 8 to 13 GB in rustc: one job, no debug info (`CARGO_PROFILE_TEST_DEBUG=0`). Never build sweep's `all` test binary whole; copy the rows' file into your own crate. Don't run whole suites.
- Reds that main has too: say so by name, and go on. Search `work/` for a test's name before you call it new.
- Push rows and probes worth keeping to the branch that your session names (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
