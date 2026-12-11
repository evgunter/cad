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

# What makes twelve numbers a rigid motion, and what a product of motions keeps

## What needs deciding

`geom_core::RigidMotion<T>` stores an origin and three axes; every
carrier's placement (`geom::Frame`) is one. Two places in
`crates/geom-core/src/linalg/rigid_motion.rs` compare a frame's seven
rigidity margins (three column norms squared less one, three pairwise
dot products, the determinant less one) against a rounding charge
(`charged_margins`: `geom_core::rounding_charge` of the terms each
margin subtracts, `SHORT_CHAIN_ULPS` unit roundoffs):

- **`RigidMotion::check_rigid`, "the `f64` door"**: a raw `Affine3<f64>`
  is admitted, its twelve numbers kept bit for bit, when every margin is
  within its charge (`within_rounding`), and refused `NotRigid`
  otherwise. Its doc: "Beyond it the map is not rigid: no band is asked,
  nothing is levered and nothing is re-minted." Its callers on main are
  the doors where numbers arrive from outside the kernel:
  `editor-core`'s `placement` (a saved layout's frame, a gesture's),
  `geom::Frame`'s constructor from a map, `step-import`'s `entities`
  (an axis placement as stated, and as normalised), and what
  `crates/topo/src/transform.rs` says of a transform.
- **`measured_frame`**, private, behind the mints that multiply or move
  motions (`compose`, `carried_by` and their neighbours): at a point
  scalar a product within every charge keeps its bits; one past a
  charge and within `√ε` is squared again (Gram–Schmidt about its `w`);
  one past that is poison. At an enclosure scalar the bits are kept
  unless a margin's bracket stands past its charge from zero.

Both are `f64` sites that decide on a rounding bound. With the charge
simply removed, `check_rigid` refuses every honest rotation, since a
rotation stored at `f64` is never exactly orthonormal (the doc's own
measurement: an honest rotation's worst margin is 0.47 of the charge,
a product of three 0.81).

**What does it mean for twelve `f64` numbers to be a rigid motion; who
decides that, of what input, and against what; and what does a mint
that composes motions owe its product, so that "this is a rotation" is
true by construction rather than measured against a rounding charge?**

## Why it is a question now

The track that removes every `f64` rounding charge has these as sites.
A neighbouring question was weighed this week and both designers
agreed (so it did not go to Ev; it removed agent-written text): a
stored frame at `f64` MEANS the rotation that is the polar factor of
its stored axes, a reader reads it as that rotation, and nothing
measures its distance from one (`RigidMotion::rounding`,
`Frame::rounding` and the readers' `frame_error` terms are being
deleted by a unit in flight; the squaring mints are being re-posed in
a cross-product form by another). That answer leans on every mint
leaving its frame within a small constant of a rotation, and
`measured_frame` is what holds that through a chain of products today.
Check that premise as you would any other.

The README's one statement about rounding is the run's admission rule
(`crates/geom-core/README.md`, "Float rounding": `ADMISSION_FLOOR`, and
"no site charges it"); `check_rigid`'s doc calls its charge "the
admission floor's own statement". Whether that makes the door an
instance of the admission rule or a site that charges is part of the
question.

## Where to look

`crates/geom-core/src/linalg/rigid_motion.rs` (`check_rigid`,
`charged_margins`, `within_rounding`, `margin_finite`, `measured_frame`
and every mint that calls it, `from_linear`, `squared_about`, the
`Witness::Exact` arm); `geom_core::rounding_charge`, `SHORT_CHAIN_ULPS`,
`Tolerance`'s `ADMISSION_FLOOR`; the callers:
`crates/editor-core/src/placement.rs` and `crates/editor-core/ASSEMBLY.md`,
`crates/geom/src/frame.rs` around `check_rigid`,
`crates/step-import/src/entities.rs` around its two calls ("`build_axes`
would move it by rounding alone"), `crates/topo/src/transform.rs` and
`crates/topo/src/instance.rs`, `crates/profile/src/lib.rs` near its
mention; the rows
`crates/sweep/tests/a_frame_within_its_rounding_is_kept_and_one_beyond_it_refuses.rs`
and `a_mirrored_loft_placement_is_no_sketch_plane.rs`; what a user who
types a matrix, loads a layout or imports a STEP placement wrote and
sees. For provenance, find the PRs that wrote `check_rigid`'s contract
and `measured_frame`, and whether Ev asked for either in Ev's own
words.
