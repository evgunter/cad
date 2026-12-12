# The unit: a validated line records its director and its signed length together

You are the IMPLEMENTER of
`work/boxfinish/a-door-reading-the-minted-axis-loses-identities-with-quotient-minted-partners.md`
(P1, letter H; review tier DUAL, a concurrent pair: it changes what
every line stores and what every door reads). Read the row whole; it
is the specification. Its section "Weighed (2026-11-24)" is the agreed
final state (two designers, two rounds; not a question to re-open),
and "What reading the record buys, and the tests that close this row"
names the closing tests. The three re-park notes at its foot say what
landed since: the reader half (PR 7710), the signed radius (PR 7686),
the unit witness (PR 8364: a director is a `UnitVec2`), and the
constructed loop (PR 8472, merged 2026-12-12: a constructed segment
holds its direction in its arm, `ConstructedSegment::Line { director }`;
main's open chains, `PlanarChain`/`Leg`, hold one `ConstructedSegment`
too). Every measurement in the row predates those: re-take what you
rely on.

**Base.** Cut `boxfinish/line-pair` from `origin/main` (it holds PR
8472 at merge commit `4cae94116c5`). Open a PR against main when the
branch builds; mark it ready when you want it gated.

Binding, by path: `docs/prompts/implementer-discipline.md` (in full),
`CLAUDE.md`, `docs/DESIGN.md` `[unrepresentable]` and
`[failure.taxonomy]`, the profile README (its sentence on the mint and
E12). Foreground rule, both halves: never arm waiters or background
chains for your own builds or tests, and launch any job that would
outlive a 600 s foreground call `setsid`-detached to a log, record its
PID and poll it in the foreground; never end a turn with a job running,
and a hosted CI wait is the same case. Your own `CARGO_TARGET_DIR`
outside the checkout (`/home/user/line-pair-target`),
`CARGO_INCREMENTAL=0`, scratch under `/home/user/line-pair-scratch/`.
No Co-Authored-By trailer, no model names anywhere. Push after every
coherent commit.

## What the final state has to be (the row's, restated against today's types)

- A validated line side and a constructed line segment each hold
  **one value that is the director and the signed length together**,
  minted at one site so that start + length·director is the end as a
  formula: the exact axis with the signed other component where a
  component is proved zero as an expression; the chord's unit and norm
  from ONE read otherwise; a verb that states a side by direction and
  length records what it was given. A director without its length, or
  a length beside another segment's director, does not typecheck.
- **Every reader reads the pair and none reads the two points**: the
  sweep doors (`swept::sketch_vector`'s line arm, `sketch_chord`,
  `sketch_right_vector`, `placed_segment_spec_about`'s line arm,
  `extrude::side_surface`), the edge's own description
  (`start + t·director`, `t` in `[0, length]`), the verbs' junction
  checks, `emit_straight_leg_at` (which recovers a length it was handed
  through a root), and main's open chains. No fallback arm: no
  validated line lacks the pair. A run of collinear sides joined into
  one takes its first member's director and the summed lengths.
- The profile README's sentence becomes true of lines ("the mint is
  the one place that divides the difference of two vertices by its
  length": today the sweep divides the chord again), and gains the
  row's one sentence on the pair.
- What it does not reach stays filed where it is
  (`fillet-side-and-centre-arcs-and-off-axis-hops-record-no-direction`).

## An opening note first (under 30 lines), then carry on

1. The type: where the pair lives in `SegmentKind::Line` and in
   `ConstructedSegment::Line`, its one constructor, and one sentence
   per scalar its signature admits (`f64`, `Interval`, `Sym<_>`, a
   dual). Whether `Leg` and `PlanarChain` take it unchanged.
2. Every site that reads a line's two points for a direction or an
   extent today, as a hit list (the pattern you swept with and what it
   could not match), each marked moves / stays-and-why.
3. Re-taken on today's main: which of the row's failing rows under
   "both read the recorded director" still fail with the pair read
   everywhere (the one-plane unit and the signed radius have landed),
   and the `sym_9` receipt's movement.
4. Coupling: the fillet-radials lane (`boxfinish/fillet-radials`,
   unmerged, stacked on the constructed loop) records radials and
   line×line fillet directors in `profile`'s path layer; say where you
   expect to meet it. PROFILE and SWEEP own some of these files: run
   `python3 scripts/work.py territory --base origin/main` and name what
   it shows.
5. Your plan in five lines, and anything in the agreed final state
   that today's types make wrong or unnecessary: a finding for me
   BEFORE you build around it.

## Rows the unit owes (name the mutant each is red under)

- The row's three closing tests, as it names them.
- A line built by each verb that states a side by direction and length
  holds what it was given (no root on the way): symbolic node counts,
  not only values.
- start + length·director is the end as a formula at the symbolic
  scalar, for an axis side and for a sloped side.
- A reader that reads the two points again goes red: a gate shaped to
  the rule on source censuses (PR 8965), or a type that makes the
  points unavailable to a door; say which and why.
- Collinear sides joined: first director, summed lengths.
- Every pin that moves is re-cut with what moved and why (§3 of the
  discipline: no baseline is a target); a differential of decisions on
  the tour and the editor-core corpus, signs first.

Run, and say what ran: profile, sweep, editor-core fast sets and the
slow tests your diff names, the 1e-12 and 1e-6 rows of the touched
crates, the tour and wild demos' clippy and tests (public signatures
move). What you find outside the unit is filed (§6).

## Report

The opening note; then ONE report when the PR is whole and hosted CI
has concluded on its head: head sha, the type in five lines, the hit
list with dispositions, rows and mutants, pins re-cut, the
differential, the sentences made true (quoted), what ran and what did
not, deviations, rows filed. The review pair runs on that head,
FROZEN: push nothing after reporting it. First line of every message:
your estimate of the time left.
