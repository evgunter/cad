You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE unit, PR 11914, at the FROZEN HEAD that your prompt names. Your diff is `git diff $(git merge-base origin/main <head>) <head>`.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** A cut whose tool is several solids that touch first unites the tool into its *material* (`boolean/material.rs`), where flush faces of the solids merge into one face. The cut is made with the material, and its records are then restated in the tool's own faces (`Through::restate`). Each face of the result *holds* the operand faces that it lies in (`Holdings`, `FaceDescent`), and the editor names the face for them. Main expands a merged face to every tool face in it. The PR reads, region by region, which of them the region meets (`Through::read_regions`), through one function (`descent.rs::met_by`) that two older callers now share. What can go wrong: a face held that is not met, or a met one left out, silently; a reading that turns to a refusal and costs a document that main builds; two places that say different things of one result (`Holdings` against `FaceDescent::held`); a name that changes where nothing about its face did.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11914`, `.../issues/11914/comments`).
- `crates/topo/src/boolean/{descent,holdings,discard,overlap}.rs` whole; in `material.rs` `Through` from its building to `restate` and `read_regions`; in `nary.rs` `lift` and `cut_by_material`.
- `crates/editor-core/src/names/emit_topo.rs`: `one_operand_chord` and its callers, `OneOperand`, `Gaps`, `SeamSidesShape::FusedToolEdge`; the names' README (`crates/editor-core/src/names/README.md`), clause N2.
- `docs/DESIGN.md`: `[one-way.region]`, `[verdicts.apart]`, `[loud-failure]`.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **Each region holds the tool faces that it meets, and no other.** Drawn cuts of your own, against an oracle of your own (sample each result face, ask which tool faces have material-side area there): kinds the author did not draw, above all tools whose merged faces are ROUND (two half cylinders or two coaxial discs flush on a wall, a cone's or a sphere's halves), tools of solids that touch at an edge or overlap in a stretch of a face, a merged face with a hole in it, and three or four solids whose faces merge in a chain.
2. **The bodies stand where the reading takes them to.** `met_by` reads the region as the cut left it against the tool's face in the tool AS GIVEN. Is there an operation between the two that moves, re-parametrises or merges a region with one of another operand face (the output stage's merges, a placement, `one_description_per_class`)? Is the sense in `standing` (`holds_turned`) right for every kind of row, lost ones and lines too?
3. **A region with one candidate is not read** (the key's history says it). Look for a region whose history names one tool face and that also meets another: a face of the material that merged with nothing but is cut by a face lying in it.
4. **A meeting in band.** A region whose overlap with a tool face is a strip between ε and Kε wide, or whose boundary runs along the seam between two tool faces within the band: what is held, or refused, and does main build a named document there that now refuses? "3 gained, 0 lost" is over draws with round numbers: draw poses near the band. Over a box too: box against three members, at widths from 1e-9 to 1e-3 (names, holdings, and whether anything is left open or parts).
5. **`UncutRemainder` for a dropped tool face in an uncut row** never came up in the author's draws. Find a cut that has one, or show why none can. If one exists, is a refusal right where main answered?
6. **`one_operand_chord`'s arm** (changed after the last whole run). It now refuses `FusedToolEdge` for `Off`, `NoRim` and `Several` alike where the gaps are untold and the faces share none. Which cases came to the other arms before, and did any of them NAME an edge or refuse with a better word? Does the arm hide a kernel bug that the `unreachable!` below it was there to tell?
7. **The parts of a lost region** (`LostRegions::read_parts`, now called after `restate`): each part named for the tool face that holds it, none twice, none lost, and the discard rows that the restatement adds (`with_lost`) get what they need. Who reads `parts`, and does a reader get something it did not get on main?
8. **The rows can fail**: mutants of your own: every candidate met; the first alone; `Area` for a line; the turned sense dropped; the two calls of `read` for one region fed different candidates.
9. **It holds on today's main.** Merge `origin/main` in a scratch worktree, compile it, tests too, run topo's and editor-core's fast sets there (the author has not, on this head) and the PR's own rows at 1e-9, 1e-6 and 1.37e-12.

**Price**: every region of a cut by a fused tool is read twice, once for `Holdings` and once for the descent. How much of a cut by an assembly is that, on a tool of 2, 8 and 30 touching boxes?

**Weigh in the style lane:** Q1 (`Holdings` and `PartedRegions` hold one answer twice, and `read_regions` fills both by two loops; `UncutRemainder` here and in `lift`), Q2, Q4 (who relied on a face of the result holding the whole merge: search the prose too), Q7, Q8.

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, one build at a time; optimise (`CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`) for the hunts and the timings. Prefer the foreground. Never end a turn with a run pending.
- topo's test binary takes 8 to 13 GB in rustc: one job, no debug info (`CARGO_PROFILE_TEST_DEBUG=0`). Never build sweep's `all` test binary; use a small crate of your own outside the workspace over the public API of sweep and editor-core for bodies and documents.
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
