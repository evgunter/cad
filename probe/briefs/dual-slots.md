# The unit: a dual's tangent holds a compiled count of slots

You are the IMPLEMENTER of
`work/boxfinish/a-duals-tangent-holds-a-compiled-count-of-slots.md`
(P1, letter H; review tier DUAL: every derivative formula is re-spelled
over the tangent, and the memo's soundness at several slots is a
wrong-answer risk). Read the row first; it is the specification. Then
its parent,
`work/boxfinish/a-replay-finish-admits-a-body-the-builds-own-finish-refuses.md`
(sections "Decided" and "The cut"), and the design: `docs/DUAL-DESIGN.md`
DL1 ("in a count of slots per number fixed when the kernel is
compiled"), DL2 (what a dual's content key feeds, and reuse across
⌈n/K⌉ builds) and DL3 as merged by PR 8350; `docs/ERROR-DESIGN.md` E4
(several derivative slots per number are adopted; reverse mode is not).
This unit reshapes the SCALAR only. It does not touch what a finish at
a dual does, the record, or `stackup::sensitivities`' shape beyond what
the seed's new form forces: those are later units.

Evidence (on `boxfinish/briefs`, beside this file): `M27-report.md`
(the probe's notes on the dual's impls and on a K-slot prototype it
scoped and did not build); `fork-replay-finish/build-cut-opus.md` and
`build-cut-fable.md` (the designers' cuts; yours is "the K-slot dual" /
"several slots"); `fork-replay-finish/probe3-bound-both-cases.md` (the
cost bound, with a 4-slot figure derived, not measured).

Binding, by path: `docs/prompts/implementer-discipline.md` (read it in
full), `CLAUDE.md`. Foreground rule, both halves: never arm waiters or
background chains for your own builds or tests, and launch any job that
would outlive a 600 s foreground call `setsid`-detached to a log,
record its PID and poll it in the foreground; never end a turn with a
job running. Your own `CARGO_TARGET_DIR` outside the checkout
(`/home/user/dual-slots-target`), `CARGO_INCREMENTAL=0`, scratch files
under `/home/user/dual-slots-scratch/`. No Co-Authored-By trailer, no
model names anywhere. Branch `boxfinish/dual-slots` from `origin/main`;
push as you go; PR against `main` when the branch builds, with the
logic of the change in its body.

## What the final state has to be

- The dual's tangent is a type parameter, with today's one slot as one
  case of it and not a special case beside it: one set of derivative
  formulas, written once over what a tangent has to support (the
  designers' sketch is `Dual<T, D>` with `D = T` today; the shape is
  yours). A kink rule (abs, min, max, the select, a root at zero,
  atan2, whatever `dual.rs` and the kink Jacobian decide on) **chooses
  once, on the value**, and applies that choice to every slot.
- The compiled counts are a small fixed set chosen by measurement (see
  below), and nothing in the kernel is written for a particular count.
- `ContentBits` at a dual feeds the value and then every slot, so two
  seedings share a memo entry only where every slot's bits agree.
- An evaluation states which parameter each slot carries: the seed
  becomes a list of (slot, parameter). A reader of a derivative asks
  for a parameter and gets its slot or a typed "not carried", never a
  slot index it has to know.
- Signature claims: one sentence per `(T, D)` the type admits. A dual
  over a dual, a tangent of a different scalar family from its value,
  a zero-slot dual: each has a sentence or is excluded by the bound.
- The fifteen or so impls for a dual across geom-brep, topo and
  editor-core follow the type; none grows a per-count arm.
- DL5.3 still holds by type: no certifying bound is met by any dual,
  at any slot count (the compile-fail pins stand and gain a K-slot
  case).

## Measure before you fix the counts: an opening note to me

Plan first (under 30 lines), then the measurement, then carry on:
1. The plan: the tangent's trait or representation and why (an array
   of `T`, a const generic, a small vector), what `D = T` costs today's
   one-slot path (it must be bit-identical and should not be slower:
   measure it), and the list of formula sites.
2. Build time of the corpus's parameterised documents and the tour's
   plate at K = 1, 2, 4 (and 8 if cheap) against the plain `f64` build
   and against today's one-slot dual, same machine, same run: the
   probe derived a 4-slot figure and did not measure one. This prices
   which counts to compile and is one of the three parts of the cost
   Ev was given (a request at 1.1 to 1.5 plain builds). Say which
   counts you would compile and why; I decide if it is not obvious.
3. The memo: hit rates on one document seeded on different parameters
   before and after, at one slot and at several.

## Rows the unit owes

- One slot is today's dual, value and tangent, bit for bit, over the
  dual corpus (a differential against the merge base, not a pin).
- At K slots, slot i equals the one-slot build seeded on parameter i,
  bit for bit, at every kink rule, with a fixture that sits ON each
  kink (abs at zero, min and max at a tie, the select at its zero, a
  root at zero, atan2 at its cut), and over the corpus.
- Two seedings that differ in one slot never share a memo entry; two
  that agree in every slot do.
- n parameters above the largest compiled count: not this unit's to
  build (the request's), but the scalar must make it expressible; say
  how.
- The compile-fail pins for certifying bounds, at K slots.
- Name the mutant each row is red under (a kink that chooses per slot;
  a key that feeds only the first slot; a formula that scales one slot
  by another's coefficient).

Every pin or baseline that moves is re-cut to what the head reads, with
what moved and why in the PR body; nothing should move at one slot, and
if a value or tangent bit does, stop and tell me.

Sweep (implementer-discipline §5): every place that reads `.deriv`, or
constructs a dual, or matches on its shape, across the workspace AND
the roots outside it (`demos/tour`, `demos/wild`, `tools/*`: a public
type is changing), with what your pattern could not match and a second
pass at that gap. The hit list with its disposition goes in the PR
body.

## Report

The opening note; then ONE report when the PR is open and its checks
have run: head sha, the tangent's shape in five lines, the formula
sites, the differential's counts, the timing table, rows and mutants,
what ran (the lint job's steps as `ci.yml` spells them; geom-core,
geom-brep, topo, editor-core suites; the demos' clippy) and what did
not, rows filed. First line of each message: your estimate of the time
left.
