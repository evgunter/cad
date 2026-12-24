# The problem

A person builds a part as a long run of small operations: a plate with a
hundred holes cut one after another, a row of fillets, bosses joined one
by one. Each operation touches a small part of the body. The time each
takes grows with the size of the whole body, so the run costs at least the
square of its length.

Measured on a 110 x 110 x 3 mm plate, N through-holes of radius 2 mm that
do not touch (release build):

| | 25 | 50 | 100 |
|---|---:|---:|---:|
| N Subtract nodes, one hole each | 1.1 s | 3.6 s | 14 s |
| the N pins united first, then one Subtract (before PR 10490) | | 6.8 s | 34.5 s |
| the N holes as loops of one profile, extruded (before PR 10490) | | | 0.7 s |

The first row includes PR 10490, which has just gone up for merge. A union
of N blocks that never touch grows alike: 25 / 50 / 100 blocks took 4.2 /
19.7 / 119 s in a debug build
(work/doctail/a-unions-fold-of-a-family-grows-faster-than-its-members.md).

Where one cut's time goes at 99 holes (2,638M instructions, callgrind,
callees included, so lines overlap): the finish's at-rest gate 47%;
`finish_output` 23%; the join's contact reads 513M (138M at 24 holes) and
`bool_connect` 461M (135M at 24). Naming the result also costs in
proportion to the names it holds
(work/perf/naming-a-boolean-chain-is-theta-names-per-step.md).

Two repairs under way, and not part of the question: removing two scans
that are quadratic within one cut, and reusing on an unchanged edge what a
finished operand's gate already decided. Together they are estimated to
bring one cut at 99 holes down by at most about 1.9 times. They do not
change that each operation does work on the whole body.

# What needs deciding

What should a run of N operations that each touch a small part of a body
cost, and what about the kernel, the evaluator or the document has to be
different for it to cost that? What must stay true: each result a person
can see or name is a finished body; names, and which operation refuses and
why, are what the author's document means; output is deterministic; an
edit in the middle of the run stays cheap.

# Where to look

- docs/DESIGN.md: [pure-model], [one-way.places], [operations],
  [operations.operators], [repetition], [coincidence.booleans],
  [topology.tiers], [topology.records], [identity], [determinism],
  [failure].
- work/perf/a-chain-of-cuts-re-checks-the-whole-body-at-every-cut.md, the
  row. It ends with suggestions made in passing: they are not findings.
- crates/topo/src/boolean/ (`ops.rs`, `nary.rs`, `join.rs`, `reduce.rs`,
  `glue.rs`), crates/topo/src/finish.rs, crates/editor-core/src/eval/
  (`mod.rs`, `wire.rs`), crates/editor-core/src/names/,
  crates/verbs/src/run.rs.
