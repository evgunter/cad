# The unit: two square edges meeting at a point route without a margin that is not a number

You are the IMPLEMENTER of
`work/boxfinish/a-line-pairs-rate-divides-by-a-zero-dot-so-square-edges-meeting-at-a-point-read-invalid-at-the-box-scalar.md`
(P1, letter M; review tier single FULL on Fable 5.2: it changes the
form of a margin on the Boolean's most-asked pose predicate). Read the
row first; it is the specification. Its measurement is M30:
`probe/briefs/M30-report.md` beside this file (section 2's first trace;
representative
`dm4_reads_key_booleans::a_union_of_a_read_with_itself…`), with the
lane's instrument and raw lines on `boxfinish/probe-5` at `d4ea6ad47`
(`crates/editor-core/src/m30_probe.rs`, `probe/m30/`).

Binding, by path: `docs/prompts/implementer-discipline.md` (read it in
full), `CLAUDE.md`. Foreground rule, both halves: never arm waiters or
background chains for your own builds or tests, and launch any job that
would outlive a 600 s foreground call `setsid`-detached to a log,
record its PID and poll it in the foreground; never end a turn with a
job running. Your own `CARGO_TARGET_DIR` outside the checkout
(`/home/user/pose-rate-target`), `CARGO_INCREMENTAL=0`, scratch files
under `/home/user/pose-rate-scratch/`. No Co-Authored-By trailer, no
model names anywhere. Branch `boxfinish/pose-rate` from `origin/main`;
push as you go; PR against `main` when the branch builds, with the
logic of the change in its body.

## The fact (check it against the tree before building on it)

`crates/geom-brep/src/curve_pair/pose.rs`: `line_line` hands `route` a
`rate` of `s / |u1·u2|`. Where the two directions' dot reads exactly
zero, the box scalars' rate is not a number and the parallel margin
(`offset − rate·half`, `curve_pair_pose_parallel`) is `Invalid`: an
escalation stays on the log though the route then falls through and
the node builds. `f64` gets `+inf`, a margin of `−inf`, and the band
"decides" it Negative.

## What the final state has to be

- Two lines whose dot reads zero (and near it: say what "near" does)
  route with no margin that is not a number and no escalation left
  behind, at `f64`, `Interval`, `Sym<Interval>` and the duals.
- `f64` does not decide through an infinity at this site. The two
  lanes log the same decisions here.
- The parallel argument still means what the router's doc says where it
  applies (no point meets where the offset less its most variation over
  the overlap decides positive). Where the rate is unbounded the
  argument has nothing to say; how that is expressed is yours to find.
  Ask whether the quotient is needed at all before asking when it is
  safe: a margin is free to be scaled by a positive quantity, and a
  lever arm can carry what a division carried. Whatever you choose,
  write one sentence for what the margin means at each scalar, and keep
  its metres (the k-lint and the band read margins in metres at a named
  lever: `docs/DESIGN.md` `[tolerance.epsilon]`, `[verdicts]`; the
  `cpair` row
  `the-pose-screens-clear-and-parallel-record-minus-k-eps…` is about
  this margin's k-lint form: read it, and say in the PR what your
  change does to it).
- The same shape elsewhere: `route` has other callers (a line and a
  conic's plane); every `rate` handed to it, and every other quotient
  by a dot or a sine in `curve_pair/` and `curve_face/` that feeds a
  margin. The hit list with its disposition goes in the PR body
  (implementer-discipline §5), with what your pattern could not match.

## Rows the unit owes

- Two square edges meeting at one point: at `f64` and at
  `Sym<Interval>`, the route is the same, no margin is `Invalid`, no
  escalation is on the log. Red on main at the box scalar.
- A row red if `f64` decides this site through a non-finite margin.
- The parallel argument's own ground is unmoved: a pair it certifies
  apart on main is certified apart on the head (near-parallel, with
  offset), at both lanes.
- M30's count re-taken with its instrument on your head
  (`curve_pair_pose_parallel` first-escalated: 126 builds on main, 80
  of them `f64`-clean): how many are left and what they are.
- Name the mutant each row is red under.

Every pin, census and k-lint baseline that moves is re-cut to what the
head reads, with what moved and why in the PR body; no baseline is a
target. If a decision changes SIGN anywhere, stop and tell me before
re-cutting anything.

## Report

Plan first, in under twenty lines, then carry on without waiting: the
form you chose for the margin and its sentence per scalar, and the hit
list's size. Then ONE report when the PR is open and its checks have
run: head sha, the hit list, rows and mutants, each pin that moved with
old and new, what ran (the lint job's steps as `ci.yml` spells them;
`geom-brep`, `topo` and `editor-core` suites; the three ε rows on your
rows) and what did not, rows filed. First line of each message: your
estimate of the time left.
