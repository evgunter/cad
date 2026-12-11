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

# What a conic's walk against a torus (and an ellipse's harmonics against a quadric) reads

## What needs deciding

Two families of readers certify where a conic meets a surface by
reading trigonometric polynomials of the conic's parameter whose
coefficients cancel, and carry `f64` rounding bounds to stay sound.

1. **The torus walk.** `geom_brep::curve_face::circle_torus::circle_walk`
   and `ellipse_torus::torus_walk_metered` certify the roots of a
   conic's residual against a torus by subdivision
   (`geom_brep::half_angle::subdivision`). They read the torus's
   implicit quartic `F` along the conic and its first three derivatives
   at a point (`geom_brep::implicit::conic_torus_jet`, each value a
   `geom_core::running::Rounded` with a running bound on its rounding),
   and bound the Taylor remainder over a cell from `F`'s harmonics
   (`ConicTorusHarmonics`, a sum `Σ k⁴ Aₖ`). `F` takes values of order
   `R²r²` times a distance near the tube, formed from terms as large as
   the conic's `ρ⁴`; its rounding noise is why the jet charges. About
   twenty-five sites.
2. **An ellipse against a sphere, cylinder or cone.**
   `implicit::conic_residual_harmonics`, `quadric_harmonics`,
   `conic_form_sup`, `conic_residual_extremes` and their readers in
   `curve_face` read the residual's harmonics, whose constant term
   cancels (`c₀ = (|e|² + (a² + b²)/2 − r²)/2r`). For a CIRCLE against a
   sphere a product form exists (`circle_sphere_harmonic`'s
   `(d − r)(d + r)/2r`); for an ellipse none is in the tree.

Under the principle above, each of these `f64` rounding bounds is owed
either a re-posing of its formula or nothing at all, and nothing at
`f64` may hold the bound. **What should these readers read, so that
what they decide is sound, the roots they certify are certified, and no
`f64` value holds a rounding bound?** The walk has two parts that must
agree (the function whose sign is read, and the remainder that bounds
it over a cell), so an answer says what happens to both.

## Why it is a question now

The track that removes every `f64` rounding charge cut its sites into
units; the two largest (the harmonic readers, about eighty sites, and
the torus walk, about thirty-five) wait on this. It is not known
whether this is a design question with several viable answers or has
one plainly right answer; say which.

## Where to look

`crates/geom-brep/src/implicit.rs` (`conic_torus_jet` and its doc,
`conic_torus_implicit`, `conic_torus_residual`, `conic_torus_split`,
`ConicTorusHarmonics`, `conic_residual_harmonics`, `quadric_harmonics`,
`conic_form_sup`, `circle_sphere_harmonic`); `half_angle.rs`
(`subdivision`, what it needs of a function and a remainder);
`curve_face/circle_torus.rs`, `ellipse_torus.rs`, `conic_quadric.rs`,
`pose.rs` (`quadric_harmonics`, and `TorusPose`, a pose about a point of
the tube's core circle); `geom_core::running` (`Rounded` and the doors
these readers use); how the same readers run at `Interval`
(`T: Decide` / `T: Real` instantiations) and what an `Interval`
evaluation of the same expressions gives near the tube; the pinned rows
that exercise a walk at a far-stated or large-ratio pose (grep the
tests for `circle_walk`, `torus_walk`, `conic_torus_jet`).
