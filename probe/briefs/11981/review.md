You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You review ONE unit, PR 11981, at the FROZEN HEAD that your prompt names. Your diff is `git diff origin/main...<head>` after a fetch.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** A cut takes one target and a tool, which may be an assembly of several solids. Solids of the tool that rest on each other or overlap are united first, so that the tool is read as one material. On main two overlapping solids were united only where their bounding boxes met inside the target's box. So a cut's names moved with its target, and a drive over a box (a parameter over a range, computed on as intervals) read a pair that no member reads. This PR reads every two of the tool's solids wherever the target is, as candidates of a search: a pair shown apart or touching leaves nothing on the record, an overlap joins and stays, an undecided pair stays open. A pair undecided where the target cannot hold material of both is still let stand as two.

**A dependency, known**: with this change alone, one more target position gets a wrong name in 3 of 8 documents (the body's table). It merges after PRs 11316 and 11337. That is no finding; a FOURTH document, or a wrong name of another kind, is.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11981`, `.../issues/11981/comments`).
- `docs/ERROR-DESIGN.md` E6 and E12; `docs/DESIGN.md` `[topology.tiers]`; `[topo.cut-material]` and `[topo.one-run]` in `crates/topo/README.md`.
- `tool_parts`, `judged_pairs` and `judged_read` in `crates/topo/src/boolean/nary.rs`; `crates/topo/src/boolean/solid_pairs.rs`; `crates/topo/src/kept_reading.rs`; `try_candidate`, `read_candidate` and `mark_search` in `crates/geom-core/src/k_stats.rs`.
- The tracker rows of the diff.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **Right answers stay.** Main's build and the head's give the same material wherever both build, and the only cuts lost are ones where the union of two overlapping solids refuses. The author drew 3,500 cuts: bricks and wedges in general position and on whole numbers, rods and balls. NOT in them: cones, tori, lofts, filleted or shelled solids; a solid of the tool with a cavity or a through hole, and another inside it; one solid nested whole in another; two that touch along an edge, at a vertex, or on a curved face; coaxial rods of one radius end to end, and overlapping; a pattern of ten or more; a tool that is itself a cut's result; three solids where A overlaps B, B rests on C, and A and C are apart. Draw those, near the target and far from it. For each kind of pair: how many cuts that built are refused now, by word. A right cut lost for another reason than the body's is a MAJOR; so is a wrong body.
2. **An undecided pair out of reach may stand as two.** `can_overlap` holds the boxes of the target against the two solids' own. Is that box an upper bound of the target's material and of both solids' over a parameter box, for curved faces too? Can a group hold such a pair, so that the answer turns on it after all? And does the pair stay open on the record in every road, also where nothing is joined and `tool_parts` answers `None`?
3. **One question, one answer on the record.** Box against its members at the ends, the middle and at random, whole records, at `Interval` and `Sym<Interval>`: the target alone moving past the overlap, one solid of the tool moving against the other (from apart through touching to overlapping, where the box must split), all moving as one, a third solid that joins the two. A certified leaf over members with different records, or different names, is a MAJOR. A box left open where every member reads alike is a MINOR, with how often.
4. **What a clear candidate drops, nobody needs later.** The union of two solids of a group that do not overlap is a candidate now (`TOOL_UNIONS`): where it is clear, what it decided goes, and its body is still handed on. Is what the fold then reads off it on the record elsewhere, or true of every member by construction? No query of that search is opened (`mark_search` is called for `TOOL_OVERLAPS` alone): is that right, by what `mark_search` says of itself?
5. **`Kept` in place of a `OnceCell`.** It holds a refusal as well now, and a test build derives the reading twice. Is the held refusal the one that each asker should get, and does whoever asks second leave what the first left?
6. **Costs.** The body says 2 to 9 s for crossing round solids far from the target. Look for worse: many overlapping round solids, solids whose union runs long or out of memory, a tool of 100 solids clear of each other. Main against head, both orders of the tool. A cut that a user would call hung and that main does in no time is a MAJOR.
7. **Users' cuts**: a plate less a bolt assembled of shank and head, less a counterbore made of two rods, a keyed shaft (a rod and a key that overlaps it), a cross of two slots, a pattern of holes, a tool that lies half outside the plate. Volumes, `validate_pseudomanifold`, a second operation on the result, names with the plate's edge at 0.5 ε steps and at coarse ones past the tool's own.
8. **The rows can fail**: four mutants of your own, each alone, none that the rows' docs name.

**Weigh in the style lane:** Q1 (is there still more than one place that asks whether two solids are near a third), Q3, Q4 (who relied on `within`, `meet_at` and their two test sites), and whether `tool_parts` is now one function too long to read.

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, one build at a time; optimise (`CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`) for the hunts. Prefer the foreground. Never end a turn with a run pending. Other agents share the machine.
- What is enough: a small crate of your own outside the workspace that uses topo's and sweep's public API and `test_support` (a probe crate to start from: `boxfinish/probe-11920-chains` at 23bddc50d96cddaf16deaafebd855ae6a090fe9b, `probe/rv-lab2/`), and topo's unit tests for the readers, by name. topo's test binary takes 8 to 13 GB in rustc: one job, `CARGO_PROFILE_TEST_DEBUG=0`. Don't build sweep's `all` test binary, and don't run whole suites: they are hosted.
- Reds that main has too: say so by name, and go on. Search `work/` for a test's name before you call it new.
- Push nothing. Keep rows and probes worth keeping as commits in your worktree, and name them in the report. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub. A MAJOR goes to your dispatcher at once, before the report.

## Report

Your final message, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.
