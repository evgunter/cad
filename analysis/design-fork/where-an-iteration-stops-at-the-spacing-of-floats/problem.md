You are a designer under `docs/prompts/designer.md` (read it in full
first). This is the statement of a problem, not of its answers: the
options are yours to find.

Practical: you are read-only on the repository. Read the tree as
`origin/main` holds it (`git -C /home/user/cad show origin/main:<path>`,
`git -C /home/user/cad grep <pattern> origin/main -- <paths>`); do not
check out, commit or push anything in `/home/user/cad`, and do not read
any branch named `analysis/*` or `oneround/reposing-census`. If you need
to run something, make a detached worktree of your own under
`~/.local/share/cad-work/` at a path named for this task with a random
suffix, use a `CARGO_TARGET_DIR` of your own outside it, and remove both
when you finish. Keep scratch files out of the shared session
scratchpad. Your final message is your report, in the two sections
`docs/prompts/designer.md` §5 names, at most 150 lines; do not name
yourself, your model or any other agent in it.

## The principle the question is read against

`crates/geom-core/README.md`, "Float rounding", and `docs/DESIGN.md`
`[simple.conditioned]`. Ev's ruling (PR 6329, and again on PR 8299 on
2026-12-05, in Ev's own words "yes, i want to keep this principle" and
"with re-posing is good"): a well conditioned computation is exact at
`f64`, and nothing charges, pads or estimates its rounding; a charge
that exists because a formula is ill conditioned goes with that
formula's re-posing. The sentence PR 8299 adds to the README (approved,
not yet merged): "A rounding bound is not a value a site holds: at `f64`
nothing reads, combines or decides one. What must account for rounding
is evaluated at `Interval`, whose enclosure is the bound."

The kernel's contract beside it: every point of the stored
representation is within ε of the real shape; a decision that cannot be
made soundly is refused or escalated, loudly, never guessed.

# Where an iteration stops when what stops it is the spacing of floats

## What needs deciding

Two iterations in `geom_brep` end on a number that comes from float
rounding. Neither number is a verdict's charge: a certificate decides
downstream of both. Each is how the iteration knows that going on buys
nothing, and what a refusal then tells the user.

- **The intersection march's settle target**
  (`crates/geom-brep/src/ssi/march.rs`: `Readout`, `MarchTol::mint`,
  `SSI_QUADRIC_NOISE_ULPS = 2`, `SSI_SPLINE_NOISE_ULPS = 8`,
  `SSI_NEWTON_TOL`, `SSI_SETTLE_MAX`). Newton settles each marched state
  to the larger of 1% of ε and the readout's `noise`: a measured count of
  ulps times the spacing of adjacent floats where the states' coordinates
  reach furthest (the operands' box, a curved partner's frame through
  `Readout::about_partner`, or a NURBS chart's parameter spacing carried
  into metres by its speed). Where that is past half of ε the march
  refuses `SsiError::SettlingUnresolvable`, naming whose coordinates
  bind. The constants' own docs: "twice the measured need", "1.3 to 2
  times the measured need, not a bound". Callers: `ssi::pair`
  (`Charted::of_charted`), `ssi::residual` (`readout`, `march_readout`),
  the quadric readouts.
- **The carrier net's refinement stop** (`crates/geom-brep/src/carrier_net.rs`:
  `CarrierNet::rounding`, `widest_control`, the `rounding` fields;
  `crates/geom-brep/src/pcurve_cache/projected.rs`: `NetSize.rounding`,
  `round_floored`, `ROUND_FLOOR_FACTOR = 16`; `crates/geom-brep/src/recourse.rs`:
  `KERNEL_LIMIT_ROUNDING_FACTOR`, `KERNEL_LIMIT_EXTENT_FACTOR`,
  `kernel_limit_end`). The net's controls are `Interval` enclosures; the
  width of the widest one, before any remainder is added, is carried as
  an `f64` named `rounding`, "the width no halving removes". A round of
  subdivision stops once its bound is within a factor of that width and
  has stopped halving; the kernel-limit refusal reads the same width
  against the edge's extent to choose its story and its recourse
  ("split the edge into shorter edges").

Under the principle above, each is an `f64` value that holds how large
rounding is and is compared against. One is a measured ulp count at
`f64` on an uncertified lane; the other is the width of an `Interval`
enclosure read out as an `f64`. **What does an iteration whose progress
is limited by the spacing of floats stop on, what is that number (and
is it a rounding bound in the principle's sense), and what does the
code hold so that the stop and the refusal's story are right by
construction rather than by a fitted constant?**

## Why it is a question now

The track that removes every `f64` rounding charge lists both as sites
(about forty lines between them) and could not class either: they are
not charges on a verdict, the principle's sentence ("at `f64` nothing
reads, combines or decides one") reads on them literally, and deleting
either constant as it stands changes which bodies settle or certify
(the march's own doc records a branch lost at two ulps and found at
four). A neighbour to weigh or set aside:
`crates/geom-brep/src/ssi/compensated.rs` builds an `Interval` from
double-word arithmetic and holds `f64` error terms inside itself while
it does; whether an enclosure builder's own internals are in the
principle's scope was listed beside these.

## Where to look

`ssi/march.rs` as above and the tests beside the constants;
`ssi/exhaust.rs` (`coordinate_gap`, `ExhaustLane`); `ssi/pair.rs`
around `Readout::spatial(...).or_chart(...)`; `ssi/residual.rs` around
its two readouts; how a state is stored and where its residual is
evaluated (world coordinates, or about a local frame); the
certificate downstream (`ssi::certify`, its limbs, `subdivide_until`)
and what it does with states settled coarser or finer;
`carrier_net.rs` (how the controls' enclosures are built and why their
width does not halve), `pcurve_cache/projected.rs` (`offset_rounds`,
`round_floored`, `limb2_offset_sup`), `recourse.rs`
(`kernel_limit_end`) and `docs/DESIGN.md`'s `[tolerance.recourse]`;
`ssi/compensated.rs`; the README's "Float rounding" on the admission
rule and the rounding reach; what a user whose intersection refuses
`SettlingUnresolvable` or whose edge refuses at the kernel limit reads
and can do.
