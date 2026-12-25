# Review: PR 11066, a margin less a bound answers the side that the bound shows (1 of 2)

Common brief: `briefs/reviewer-common.md`. Row: `work/scalar/a-margin-less-a-bound-answers-the-side-the-bound-does-not-show.md`. Size M, a single full review, mostly by reading.

**Frozen head `4e136560f48`.** The PR stands on PR 10923 (`93896aedd3c`), which was read apart and is **not** yours. Your diff is the head against main `7f263c904f4` with PR 10923 merged:

    T=$(git merge-tree --write-tree 7f263c904f4 93896aedd3c | head -1); git diff $T 4e136560f48

About 400 lines, a third of them a list of poses. What is ratified about it: DESIGN `[tolerance.uncertainty]` and `[failure]` ("A cap decides whether there is an answer, never which"); `crates/geom-core/README.md` DL5.2.

## Claims to falsify

1. **No answer changes side.** Wherever one decision over both ends replaces two, it answers `Zero` where both did, `Positive` where both did, and refuses everywhere else. Look at the ends of the domain: a reach that is zero, is larger than the length, is not finite; an enclosure as the reading; an exact zero at a certifying scalar; and `decide_reaching_signed` beside them.
2. **What turns from "past" to undecided is swallowed nowhere.** The body counts 72 + 8 readings in `sweep`, 7 in `topo` and 25 in `geom`. For each site, follow the *definite* answer that is gone to its last reader. Does any caller take a definite "not on this record", or "off the carrier", as leave to go on (another candidate, another arm, a union that keeps the faces apart), and what does that caller do with the refusal that it gets now? This is the claim that matters: a verdict that was wrong for the right reason somewhere is an answer lost.
3. **A bound that is an exact reading.** `Margin::upper_bound` answers undecided past ε whether or not a bound went into the number. At `one_record`'s two uses, is there a case where the number is the distance itself (a plane, one point, a region that is all of a cell), which main refused definitely and rightly?
4. **`EndGap` is gone because `near_gap` is a measurement.** Check that at `replace_face`'s every constructor of it, and that a `T` there changes no text and no comparison downstream (`shell_tolerance_chain`, `refusal_concision_chains`, the bindings, the verbs' errors).
5. **`Margin::within` changes the refusal alone.** `MarginDiag::floored` edits a reading that others may ask: who reads a refusal's margin for anything but a text (a sign, whether it is in band, what a tighter ε would do, a retry)? Can a floored enclosure say something that the reading did not support?
6. **`pair_section::clear_of` stays two decisions** since its two margins are at different meters. Is that so, and does the pair then answer the wrong side anywhere?
7. **The rest of the callers.** The row lists every caller of the subtracting doors that is left, and why it is sound. The body says that this was by reading. Take the five that look least sure to you, and check them.
8. **The named cell in `one_record`.** "The cell named is still the worst, a definite reading still outranks an undecided one." So a body with one cell definitely off by little and one bounded far off now names the first. Is what the user is told true in every mix?

## Style lane

As the common brief. Look especially at the comments at the changed sites: each says which end it reads and why that is the end that shows. A sentence that still describes the old two decisions is a finding.

## Running things

This review is run inside another session, on its machine: **other agents share the machine.** Work in a git worktree of your own at `~/.local/share/cad-work/scalar-rv-11066` (`git worktree add --detach`), with `CARGO_TARGET_DIR=~/.local/share/cad-work/scalar-rv-11066-target`, `CARGO_INCREMENTAL=0`, `CARGO_PROFILE_DEV_DEBUG=0`, `RUST_MIN_STACK=8388608`, one build at a time, and `CARGO_BUILD_JOBS=1` for the test builds of `topo` and `sweep`. Another agent is building in `sweep`: keep your runs to `geom-core`, `geom` and `geom-brep`, and to `topo` where a claim needs it. Do not use `git stash`. Do not commit to a branch in use. Remove the worktree and the target directory when you are done.

The PR's own suites run in the lane, so do not repeat them. Mutants and probes on the claims are what is wanted. The least admitted ε is 1.37e-12.

The report is your final message.
