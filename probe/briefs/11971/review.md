You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You review ONE unit, PR 11971, at the FROZEN HEAD that your prompt names. It is stacked on PR 11965 (the names of such a ridge), which is reviewed apart and not yours. Your diff is `git diff origin/boxfinish/two-walls-of-one-tool-are-named-as-their-seam...<head>` after a fetch.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** Two wedges of one lump touch along a line, and each holds an edge there. Where one ends inside the other they share no vertex. A slab less the lump then leaves a ridge whose crest is that line. The join cuts the slab's top along each edge by itself, and the operation's own last check (`coincident_wedges_disjoint`, the *gate*) finds that the sheets on the line pair against the material, so main refuses. This PR has the whole operation done a SECOND time where the gate has decided that, with such edges first parted at each other's ends. A document's parameter may range over a *box*, computed on as intervals; a *member* is one value in it, at `f64`. A box is certified only if nothing is left open and its record is its members'. So the decision that starts the second run chooses a construction: if a box and a member could take different runs unseen, the certificate is false.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11971`, `.../issues/11971/comments`).
- `docs/ERROR-DESIGN.md` E6 and E12; `[one-way]` and `[topology.tiers]` in `docs/DESIGN.md`.
- `boolean_door`, `Pass`, `through_the_join`, `reenter_cut_in`, `boolean_pipeline` in `crates/topo/src/boolean/ops.rs`; `part_in_face`, `parts_at`, `sweep_and_settle`, `settle_in_face`, `ContactAcc` in `boolean/reduce.rs`; `tie_breaks_after` and `strut_order` in `boolean/vtxfac.rs` and `insert.rs`; `merge_slivers` in `boolean/slit.rs`.
- The tracker rows of the diff, and F104 in `docs/predicate-dimension-audit.md`.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **What the second run builds is right.** The author drew prisms with edges on one line in a slab's top. Draw what that leaves out: a slab whose top is itself of several faces, lines in a side wall and in a tilted top, lumps of three and more parts with ends that fall together or within a few ε of each other, a touch line that crosses the slab's edge, tools with round walls that touch along a ruling, a lump that is the TARGET, and operands that are results of such an operation. Both volumes against an independent count, `validate_pseudomanifold` on the result's own records, the parts of a cut adding up to the whole, and a second operation on the result.
2. **Nothing that builds on main is lost or changed.** The first run is what it was but for `tie_breaks_after`, which acts in it. Is there an operation that built on main and now takes another order there, or refuses? Is the order given to two runs that go straight through one point right for every such pair: two pierces of two solids, a cone's ruling, runs of opposite senses, more than two?
3. **A parted edge is a good edge.** The new vertex stands on the piece's own line, at a point key of its own, beside the other edge's vertex, with that vertex's record of lying in the face. An end up to a band's zero off the line, two ends within a few zeros of each other, an end just past the band from the piece's end: is a piece ever shorter than the kernel allows, a record wrong, an edge parted twice at one place, a vertex left in the result where there is no corner?
4. **Riding edges** are now parted too, and only then left out of `settle_in_face`. Does anything between the parting and the join hold an edge or a face pair by a key from before it (the glue, `riding`, `coincident`, contact records, citations)?
5. **What stays on the record.** (a) The first run's refusal is a decided one: can `LineWedgeFault::Overlap` come out of a reading that is open over a box, or that a member answers otherwise? (b) Where the second run refuses, all that it left open must stand, so that a box is split and not refused: an escalation, a candidate left unread or undecided, a question unanswered (`LeftOpen`). (c) Whole records, box against members at the ends, the middle and at random, on poses of your own: an end that slides past another's end, an edge that slides in the face, two lengths at once. A box that closes with a member that says otherwise is a MAJOR.
6. **Four runs at most.** The door asks twice, each run may cut in once. Is there a path that asks more, or that enters the second run with the operands of a cut-in?
7. **The refusal that is said.** Where both runs refuse, the first speaks. Where the second builds and the check after the operation refuses its result, that check speaks (751 of 5,209 drawn). Is each true of the operands as the user gave them, and are its cells theirs?
8. **The cost**: a refusal costs up to twice. Find a document where the second run is far dearer than the first (many edges on one line in one face: the parting is every end against every piece).
9. **The rows can fail**: four mutants of your own, each alone; among them "the far end's place is not asked", "the order the other way round", "the second run's open readings dropped".

**Weigh in the style lane:** Q1 (`part_in_face` beside the joins' own partings, `fate.rs`'s `Run::stands` and `slit.rs`: who else asks whether a point stands on a line edge short of its ends?), Q2 (the door's and `Pass`'s docs carry arguments), Q7 (an operation done again, where a reading before the first run might have asked the same; `rides` as a flag on a deferred entry), Q8.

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
