# The unit: the piece sort reads shell roles at a dual on the value channel

You are the IMPLEMENTER of
`work/boxfinish/the-piece-sort-reads-shell-roles-at-a-dual-on-the-value-channel.md`
(P1, letter M; review tier: single FULL review). Read the row first; it
is the specification. Then its parent,
`work/boxfinish/a-replay-finish-admits-a-body-the-builds-own-finish-refuses.md`
("Decided" and "The cut"), `docs/DUAL-DESIGN.md` DL3 and the geom-core
README's DL5.3 (a selection may rest on certifying arithmetic at the
value scalar).

Evidence, on `boxfinish/briefs` beside this file:
`probe3-dual-side-census.md` and its appendix (row 7 is this unit),
`M27-report.md`, `fork-replay-finish/build-cut-opus.md` (U4) and
`build-cut-fable.md` (unit 4).

**Base.** Cut `boxfinish/piece-sort` from
`origin/boxfinish/body-scalar-map` (the map unit, unmerged, head
`4093bfba50` when this was written): `geom_core::scalar_map::MapScalar<T>`
with `#[derive(MapScalar)]`, and `topo::copy_out::copied_out(body, tol)
-> Body<T::Value>`. Read its module docs first. Merge that branch in
when I tell you it moved, never rebase. Your PR goes against `main`
once the map has landed; until then push the branch and open no PR.

Binding, by path: `docs/prompts/implementer-discipline.md` (in full),
`CLAUDE.md`. Foreground rule, both halves: never arm waiters or
background chains for your own builds or tests, and launch any job that
would outlive a 600 s foreground call `setsid`-detached to a log,
record its PID and poll it in the foreground; never end a turn with a
job running. Your own `CARGO_TARGET_DIR` outside the checkout
(`/home/user/piece-sort-target`), `CARGO_INCREMENTAL=0`, scratch under
`/home/user/piece-sort-scratch/`. No Co-Authored-By trailer, no model
names anywhere.

## What the final state has to be

- `sort_into_pieces` (`crates/topo/src/pieces.rs`; called from
  `boolean/ops.rs` with `T::quad_lane()`) at a dual decides each
  shell's role through the BASE scalar's quadrature lane on the value
  view of what it reads, so an undecided shell is the base's verdict.
  Today the dual's lane is absent and the sort "moves nothing" (census
  row 7): a dual build's copied-out base then lacks the shells a plain
  build moves.
- Nothing from the quadrature is stored on the dual body, and no
  number carrying a derivative enters the quadrature lane: by type
  where the signatures allow it, by a compile-fail pin otherwise.
- An undecided role still refuses typed, with the base's finding.
- The same reading wherever else a shell's role is asked at a dual
  (`census.rs`'s `shell_role` caller, `loop_winding.rs`'s lane read):
  say for each whether it is this unit's (same defect) or not and why;
  do not leave two rules for one question.
- Signature claims (`docs/prompts/designer.md` §3): one sentence per
  scalar the sort admits, saying what a role means there.

## An opening note first (under 25 lines), then carry on

1. What the quadrature lane reads of a shell (faces, loops, pcurves,
   surfaces: which records), and whether today's value views
   (`Real::view`) reach all of it or it needs the map unit's
   `copied_out` / `MapScalar` on those records. If it needs the whole
   body copied out per sort, say what that costs per Boolean and
   whether a narrower view is right.
2. Today, counted: over the corpus splits and Booleans at `Dual64`,
   how many sorts have an undecided shell that `f64` decides, and what
   the dual body then is (shells missing, a refusal, something else).
3. Your plan in five lines.

## Rows the unit owes (name the mutant each is red under)

- The pieces at a dual equal `f64`'s (which shells move, which piece
  each lands in) on every corpus split and Boolean and on
  `hollow_island`.
- A shell `f64` cannot decide refuses typed at the dual, with the same
  finding.
- A dual build's copied-out base (`copied_out`) holds the shells the
  plain build holds, on the documents of item 2.
- The compile-fail pin above.

Run, and say what ran: topo's fast set and the slow tests your diff
names, sweep's and editor-core's dual files, the 1e-12 and 1e-6 rows of
topo. Sweep (§5): every caller of `quad_lane()` and of `shell_role`,
with what the pattern could not match. What you find outside the unit
is filed (§6).

## Report

The opening note; then ONE report when the branch is whole: head sha,
the change in five lines, item 2's counts re-taken, rows and mutants,
what ran and what did not, deviations, rows filed. First line of every
message: your estimate of the time left.
