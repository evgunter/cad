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

# What a reader does with a stored frame that is not exactly a rotation

## What needs deciding

A carrier stores its placement as a frame (`geom::Frame`, over
`geom_core::RigidMotion`). At `f64` the stored axes are an
orthonormaliser's rounded output: within rounding of orthonormal, not
exactly so. The text says a frame MEANS the rotation that is the polar
factor of its stored axes, at every scalar (`RigidMotion::rounding`'s
doc carries the argument), and a reader that needs the frame's
orthonormality measures how far the stored axes sit from that rotation
(`geom::Frame::rounding`: zero at an enclosure scalar, measured at a
point scalar) and charges it. That reading is Ev's answer to an earlier
fork (`docs/DESIGN-FORK-LOG.md`, the row numbered 274 and dated
2026-11-15; the code cites it as "fork 274 decision 1": "a reader that
levers a frame charges these in place of reading the frame's convention
off its entries"; find its PR and Ev's own words before you weigh it).

The sites, on main:

- `geom_brep::implicit::circle_sphere_harmonic` factors a circle's
  residual against a sphere into `c₀ ± A₁` assuming the frame
  orthonormal, and carries `frame_error`, a bound on how far the circle
  the stored frame EVALUATES sits from that factored form. Its readers
  add it through `geom_core::running::with_charge` (`implicit.rs`,
  `curve_face/pose.rs`), and the same share rides `running`'s
  `widest_bound` and `weighted_bound`.
- `geom_brep::pcurve_cache::frame_defect`, a term of the envelope a
  pcurve's incidence is certified against.
- `geom::Frame::square` and its readers.

Under the principle above, these are `f64` values that hold a bound
whose source is rounding. **What is a stored frame's distance from a
rotation, what may a reader at `f64` assume or read about it, and what
does the code hold so that the answer is by construction rather than a
term each reader remembers to add?**

## Why it is a question now

The track that removes every `f64` rounding charge has about eighty
sites in the harmonic readers and three doors of `geom_core::running`
(`with_charge`, `widest_bound`, `weighted_bound`) that cannot be
re-posed or deleted until this is settled: some of their callers carry
exactly this term through them. Two approved texts meet here: the
earlier fork's decision (a reader charges the frame's measured defect)
and the later principle (nothing at `f64` holds a rounding bound).

## Where to look

`crates/geom/src/frame.rs` (`Frame`, `rounding`, `square`,
`map_scalar`); `geom_core`'s `RigidMotion` (`rounding`, its mints, what
a constructor guarantees about the stored axes); `geom_brep::implicit`
(`CircleSphereHarmonic`, `circle_sphere_harmonic`, and how the circle
is evaluated elsewhere: `Conic::point_at`); `curve_face/pose.rs` around
`with_charge(h.frame_error)`; `pcurve_cache.rs`'s `frame_defect` and
`EnvelopeTerm::Frame`; `geom_core::running`; how an `Interval` frame is
made from an `f64` one (`Frame::map_scalar`: "read as the enclosure of
its polar factor"); the body-level contract in `docs/DESIGN.md` and
`crates/geom-core/README.md`.
