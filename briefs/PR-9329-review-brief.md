# Review brief — PR 9329, `tesslane/one-exact-dyadic`, one home for the exact dyadic arithmetic

You are a REVIEWER lane for one unit of the TESSLANE program in `evgunter/cad`
(a B-rep CAD kernel in Rust), running in your own cloud session and container.
You are NOT an orchestrator: `memories/orchestration-model.md` is not about
you. You were dispatched by the TESSLANE orchestrator, session
`session_01BJC3B1cF4p5C8uaoTcK91p`. FULL review, the only review this unit
gets: claims to falsify, plus the style lane. Read `CLAUDE.md`, then
`memories/review-and-dependency-policy.md` and
`memories/output-stability-as-justification.md`, then `docs/prompts/reviewer-style-lane.md` in full (it
is the standing second half of this review; your report names which of its
questions you exercised and carries `sure` / `likely` / `unsure` on every
finding).

**The unit.** The tree carried exact dyadic arithmetic (a big integer times a
power of two) in several copies: mesh's `bounds/arith.rs`, geom-brep's
`exact_dyadic.rs` and `ssi/compensated.rs`, topo's `props/quad_lane.rs`,
geom's conic `polynomial_rows.rs`, geom-core's own `Expansion`. The unit gives
it one home, `geom_core::exact` (`exact/dyadic.rs`: `Dyadic`; `exact/ring.rs`:
the `ExactRing` trait and the generic `det3`), and has every caller read it.
Item: `work/tesslane/the-exact-arithmetic-has-two-homes-in-five-copies.md`.
The PR body and `work/tesslane/log.md`'s tail carry the implementer's account.

**Frozen head:** `9490e5fa58c54b2fe1bd39bd19bd1b58800273fa`
(`git fetch origin tesslane/one-exact-dyadic main && git checkout --detach 9490e5fa58c54b2fe1bd39bd19bd1b58800273fa`).
Review exactly that commit, even if the branch has moved, and say so if it
has; diff against main (`git diff origin/main...9490e5fa58c5`): 32 files,
+1786 −1166 by my count, 23 of them under `crates/` (`exact/dyadic.rs` and
`exact/ring.rs` are new; mesh's `bounds/arith.rs` loses about 400 lines; no
file is deleted, so each old copy is a rewritten file, not a removed one).
The author has not sent its closing report; the head has stood for two hours
with its hosted run finished, and I am dispatching on that. I have read the
diff's file list and the names below; I have read none of the code and run
nothing. Do not fetch or read any branch under `analysis/`.

**Everything below is my belief about the tree, not a finding.** Check it
before you build on it; a correction to this brief is a finding in its own
right, and a welcome one.

## Claims to falsify

1. **No caller's result changed, except one.** Every caller that moved onto
   `geom_core::exact` returns what it returned on main, for every input —
   mesh's fold and bounds reads, geom-brep's implicit and SSI rows, topo's
   exact polygon volume, geom's conic rows. The one intended change:
   `geom_core::exact::line_side` now decides exactly where its expansion
   overflowed or underflowed (it returned `None` past f64's range, and lost
   the sign below about 2^-300); it returns `None` only for a non-finite
   coordinate. By my grep its one caller outside geom-core is the editor's
   pick (`crates/editor-core/src/resolve/pick.rs`); mesh's `bounds/solid.rs`
   calls a `line_side` of another signature, which I have not traced: say
   whether it is a second spelling of the same read. Falsify: find an input where a
   moved caller differs from main, or where `line_side` is wrong, or `None`
   on finite input, or `Some` on a non-finite one.
2. **Bounds are outward at every magnitude.** `Dyadic`'s f64 bounds enclose
   the exact value in the normal range, the subnormal range, at overflow and
   at zero. The implementer says they are two steps wide in the normal range
   and three below it, and that the doc at `bounds()` says so per range.
   Falsify: an exact value outside its bounds; or a doc promise the code does
   not keep.
3. **No copy's behaviour was silently dropped.** Each replaced copy had edge
   behaviour of its own (how it treated zero, signs, non-finite input,
   exponent overflow, normalisation). Falsify: a behaviour a replaced copy had,
   that a caller relied on, and that the one home lacks. Read the removed
   lines, not only the added. The diff also touches `crates/bvh/tests/ray.rs`,
   `geom-core`'s `real.rs`, `spline/weight_scale.rs`, `sym/rational.rs` and
   `test_support.rs`, and `quantity`'s `exact.rs` and `units.rs`, none of
   which my account of the unit names: say what each is doing there.
4. **`det3` is one generic body, and its second form is named.**
   `det3<R: ExactRing>` is the dot-of-cross form. `triple_product` keeps a
   six-term expansion body on purpose: its components (not only its value)
   are read by `harmonic_belly`'s f64 estimates and enclosure and by topo's
   `exact_polygon_volume`, whose volumes are pinned bit for bit. The two are
   claimed equal in value on finite input, with a differential row saying so,
   a doc sentence at `triple_product`, and an item filed for unifying them.
   Falsify: a finite input where the two values differ; a reader of the
   components the account misses; or the differential row being unable to go
   red (style lane Q3).
5. **Mesh is back on main's arithmetic and speed.** The implementer measured
   an earlier six-term body at +20–40% on mesh's bounds read; the
   dot-of-cross body is claimed to give main's results and main's cost.
   Falsify with the mesh crate's `ci` profile and whatever timing you trust;
   say what you ran.
6. **The fuzz rows can fail and do not flake.** Twice in this unit a fuzz row
   was green locally and red on hosted CI on a fresh seed (once a tightness
   claim that was false, once a bit-for-bit comparison on a draw holding a
   NaN). Falsify: a remaining row that compares bits on non-finite draws,
   asserts a codomain, or cannot go red; run the unit's fuzz rows at high
   `CAD_FUZZ_EFFORT` and report seeds.

## Emphasis for the style lane

- **Q1 carries this review.** The unit closes a duplication, and the brief's
  own warning applies: a lane closing a duplication mints a new copy. Look
  for a sixth copy (test-only decodes of f64 bits are filed as
  `work/tesslane/test-only-f64-decodes-read-their-own-bits.md` — is that
  disclosure a discharge, or a work order?), for `quantity`'s own decode and
  `ldexp`, and run the constants grep as well as the prose one.
- **Q4.** `line_side`'s `None` changed meaning. Who cited the old one, in
  prose or in code?
- **Q8.** Read `exact/dyadic.rs` and `exact.rs` end to end.

## What is known and not yours to re-find

- Hosted CI on this head: every job is green but `test (kernel)`, red on one
  test of 14,998 at ε 1e-12 (the other two ε passes are clean). The row
  `sweep::all the_football_revolves::a_thin_lemons_lune_and_half_take_no_row`
  at ε 1e-12 is red on main and is not this unit's.

## Mechanics

- Work on a branch `tesslane/review-one-exact-dyadic` cut from the frozen
  head if you add rows; push it. Useful rows go into the suite as ordinary
  tests. Do not push to `tesslane/one-exact-dyadic`.
- You do not open PRs or comment on GitHub, and you read no pull request's
  thread; of PR 9329 read the check runs only. `gh` porcelain is refused
  here; use `gh api` REST. No email addresses or personal identifiers in
  anything you write or commit.
- Execute wherever a claim can be run: probes, mutants, differential runs
  against main. Say in the report what you executed and what you only read.
- **Send a MAJOR the moment it is demonstrated**, in a message of its own.
  Aim to report within about 90 minutes, with a one-line progress note at 45.
- Report with the `send_message` tool of the claude-code-remote server (load
  it with ToolSearch if it is deferred), `session_id`
  `session_01BJC3B1cF4p5C8uaoTcK91p`, then end your turn.
- One `CARGO_TARGET_DIR` outside the checkout. Never end a turn with a
  background job running; launch anything over 600 s `setsid`-detached and
  poll it in the foreground.
- Report: verdict (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS ·
  REJECT); each claim held / falsified / corrected with what you ran;
  findings as MAJOR / MINOR / NOTE, each DEMONSTRATED or BY-INSPECTION; a
  rubric rated 1 to 5 with one line of evidence each (idiom and structure;
  test quality; doc and comment honesty); then `## Style`; then what you did
  not run. 150 lines at most, two messages if it does not fit one.
