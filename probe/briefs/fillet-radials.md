# The unit: the line×line fillet records its radials

You are the retry-rows lane, now the IMPLEMENTER of this unit. Your
M1 probe (`boxfinish/probe-fillet-radials` at `a55fcceacc`) and M2 and
its follow-ups are the measurements it stands on. Row:
`work/boxfinish/a-retrying-drives-ladder-closes-no-decision-on-main.md`
(read "Weighed" again: it is the specification). Letter M; review tier
single FULL on Fable 5.2 (a recorded radial is a fact every reader
trusts, so the review carries claims).

Binding, by path: `docs/prompts/implementer-discipline.md` (read it in
full again), `CLAUDE.md`. Foreground rule, both halves: never arm
waiters or background chains for your own builds or tests, and launch
any job that would outlive a 600 s foreground call `setsid`-detached to
a log, record its PID, and poll it in the foreground; never end a turn
with a job running. Your own `CARGO_TARGET_DIR` outside the checkout,
`CARGO_INCREMENTAL=0`. No Co-Authored-By trailer, no model names
anywhere. Branch prefix `boxfinish/`.

## Base: stacked, two branches

Cut `boxfinish/fillet-radials` from `origin/boxfinish/constructed-loop`
and merge `origin/boxfinish/arc-turn` into it. Neither has landed:

- **`boxfinish/arc-turn`** (PR 8365): reviewed, its fix pass is in its
  last verification. `SegmentKind::Arc { arc: ValidatedArc, radials }`.
- **`boxfinish/constructed-loop`** (no PR yet): its implementation is
  pushed and in its suites; a review and a fix pass are still to come.
  It is where a construction's recorded directions now live:
  `ConstructedLoop { vertices, segments: Vec<ConstructedSegment<T>>,
  joints }`, `ConstructedSegment::Arc { arc, radials: Option<..> }`,
  `ConstructedSegment::Line { director: Option<UnitVec2<T>> }`; a
  `ProfileLoop` holds no directions. Read its `crates/profile/README.md`
  and its plan (`probe/briefs/constructed-loop-plan.md`, beside this
  file) before writing a line.

Merge each base again when I tell you it moved (merge, never rebase).
Push the branch as you go. Open the PR against `main` only when both
bases are on main; until then the branch is the unit. `git fetch` deep
enough for `merge-base`.

## The final state (both designers; the row's "Weighed")

1. **A construction that proves where its arc's ends are records the
   two radials it proved them by, in the same value as the proof, so
   "proved, no radials" does not typecheck.** The line×line fillet
   builds its centre as `t₂ + σ·r·n̂₂` and so holds both unit radials,
   `−σ·n̂₁` and `−σ·n̂₂`, with no root taken; it records them.
2. **The fillet's setback is spelled with its literal sign**
   (`σ·r·tan(φ/2)`, not `r·|tan(φ/2)|`), which is what makes its
   registered tangency an identity at every value.
3. Nothing about a sign is registered. The rim pair stays retired. The
   tier and E12 do not change. No budget or rule changes for the
   coefficient freeze. A minted radial remains only for arcs whose
   ends hold to a decision.

Rulings on what your follow-ups raised:

- **The recorded radial that reads `(1, −6.1e-17)`.** The fillet
  records what it proved BY: `n̂ᵢ` is the leg's own recorded director
  turned, read from the constructed segment, never re-derived from
  points or through an angle. If a leg's recorded director is not the
  exact axis where its axis question was decided, that is the leg's
  verb, not the fillet: say which verb and what it recorded, and file
  it (it is the ground of
  `a-door-reading-the-minted-axis-loses-identities-with-quotient-minted-partners`
  and `fillet-side-and-centre-arcs-and-off-axis-hops-record-no-direction`;
  add to whichever holds it). If the fillet itself takes the round
  trip, that is this unit's and it goes.
- **The class.** List every construction in `profile` (and `sweep`'s
  profile-building doors) that proves an arc's ends, one line each:
  records its radials after this unit, or cannot and why, or is held by
  the row above. The hit list goes in the PR body
  (implementer-discipline §5). Do not widen the unit to the others
  unless one is the same three lines; say what this unit closes of
  `fillet-side-and-centre-arcs-…`.
- **The two retry rows go back to the bracket**, as you recommend
  (the bracket retries 72 through rule G past a freeze; 9 s and 21 s
  against 64 s and 93 s), with the premise guard kept and one sentence
  in each on WHY it retries there now. The pad's rule-A retries stay
  pinned by `sym_9`.
- **Pins.** No baseline is a target. Each pin that moves is re-cut to
  what the head reads, with what moved and why in the PR body:
  `decide_3`'s `carrier_matches_mapped_source` (and read the pin your
  first assertion masked), `m10_9`'s door stop, `sym11`'s bracket
  (tighten it: the row asked for at least 1,329 proved and at most 53
  frozen, and you read 1385 / 22), `sym_9`'s receipt (already red on
  main: re-pin it here and say so), and `recorded_directions`.
- **The pad's `sym11` ceiling, 59 to 63: re-cut, with its cause.** The
  four more frozen forms decide nothing differently (symbolic 1563 on
  both trees). Say in the row's comment what they are (squares of
  distances whose operands carry the recorded radial) as an invariant,
  not as history. If one hour finds the predicate that builds them,
  name it; otherwise file the instrument's gap you hit (the
  shape-to-record pairing: 1430 asked against 1402 records; the shape
  report explaining only decisions left numeric) as a P4 row and move
  on.
- **The drive-memo row** (`m10_sym_drive_memo_interval::every_leaf_
  reports_one_column_under_every_schedule_and_both_dials`, red on main
  since `56610d06aa`): a drive that freezes nothing is the right
  outcome of that mint, so the row's fixture is what is wrong. Re-cut
  it in THIS PR as a test-only change onto the slab at degree 2, with a
  premise guard that the drive freezes and its leaves need at least two
  distinct amounts. First look at what the slab's degree-2 freezes are
  (one paragraph: are they forms a decision needed, or products of
  zero again?). If they are products of zero, the slab is the wrong
  fixture too: say so and leave the row to its GREEN row
  (`work/green/main-red-the-seat-digests-the-memo-race-row-and-a-witness-premise-turned-after-7686.md`),
  adding your diagnosis there.
- **`reach_cone_root_lane::every_op_on_a_cone_wall_answers_its_truth_
  or_refuses_typed`** ran past 34 minutes under M1 and was never run
  on main. Run it on main with the same cap. Slow on both: it belongs
  to the P0 slowdown family (name the row that holds it, or file one).
  Slow only on your tree: stop and tell me.
- **Docs.** Grep the READMEs and doc comments for what they say of a
  fillet arc's radials, the rim, and "certifies with no registration";
  correct every sentence that is false in a fact this change moves, in
  this PR. A sentence that would change what a ratified clause DECIDES
  is not yours: tell me.

## Rows the unit owes

- The fillet's recorded radials are the ones its proof used: a row at
  `f64` and at `Sym<Interval>` that is red if either radial is minted
  through a root, and red if the setback's sign is taken by `abs`.
- "Proved, no radials" does not compile (a `compile_fail` or a type
  that has no such constructor: say which).
- A rule-G rung row on the bracket: a decision that closes only past
  the freeze, pinned by name.
- The bracket's receipt as above; no decision changes sign against
  main on bracket, pad, plate, annulus, link and the D-tabs (your M1
  comparison, re-taken on the head).
- Name the mutant each row is red under.

## Report

A short note first (ten lines, then carry on without waiting): the
type that makes "proved, no radials" unrepresentable on
constructed-loop's shape, and anything in that branch that fights it.
Then ONE report when the branch is pushed and its checks have run:
head sha, the class's hit list, each pin that moved with old and new,
rows and their mutants, what ran (the lint job's steps as `ci.yml`
spells them; `profile`, `sweep`, `editor-core` suites; three ε on your
rows) and what did not, rows filed. First line of each message: your
time estimate for what is left.
