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

# A plane's stand-off from a needle cone's apex

## What needs deciding

`geom_brep::intersect::plane_cone_section` reads the apex gap,
`δ = (apex − q)·n` (`q` the plane's stored origin, `n` its normal), and
where the plane passes the apex within the band it serves an apex
outcome (a point, a tangent generator, a line pair) in place of the
real plane's conic. How far that outcome stands from the real section
is `|δ|` over a sine of the cone's own geometry (`apex_start`:
`size / sine`; the sines are `M = sin α·|a×n| + cos α·|a·n|` and the
discriminant `D`), so on a needle cone (a small half-angle `α`) a tiny
`δ` is a long way along the cone.

Today the code reads `|δ|` as `|δ̂| + e_δ`: the gap is a `Rounded`
whose error is a per-term rounding bound on the dot product (the
`rounding` closure, `2.5·f64::EPSILON` of the summed products), and
`size = gap.magnitude()` is the lever of the three reach decisions
(`pn_apex_point_reach`, `pn_apex_pair_reach` through `pair_bound`,
`pn_apex_tangent_reach`). The same closure charges `a·n`.

The pinned consequence is
`crates/geom-brep/tests/pn_apex_tangent_generator.rs`,
`a_far_stated_grazing_plane_is_read_to_its_gaps_rounding`: a cone of
`α = 1e-4` at the origin and the plane that grazes it. Stated at the
apex, the plane is served its tangent generator. Stated with its origin
900 m away in its own plane, the gap reads exactly zero, its rounding
bound is `7.1e-13 m`, and over `sin 2α` that is `3.5e-9 m` along the
cone in a band of `1e-9 m`: the decision escalates
(`pn_apex_tangent_reach`) and nothing is served.

Under the principle above, `e_δ` is an `f64` value holding a rounding
bound. The dot product is well conditioned in the usual sense (no
division), yet its rounding, small against the band, is amplified past
the band by a divisor that is a property of the carrier (the cone's
aperture, decided positive at the extent by the aperture guards), not
a pose that can be decided away. **What is the plane's stand-off from
the apex, read from what, so that what `plane_cone_section` serves for
a plane through a needle cone's apex is right wherever the plane is
stated, and what does the far-stated grazing plane get?**

## Why it is a question now

The track that removes every `f64` rounding charge has these sites
(the gap's `Rounded`, the closure, `apex_start`'s `size`, `pair_bound`'s
`gap` and `c` arguments). The census that listed them could not name a
re-posing that removes the charge and keeps the pinned verdict, and
moving the verdict is a change in what bodies the kernel serves.

A neighbour of the same shape, to weigh or to set aside:
`geom_brep::extent::Reach::turn_lever` (`crates/geom-brep/src/extent.rs`)
widens a direction by `8·f64::EPSILON · off_axis / |m|`, where `|m|`
vanishes as a plane's normal comes onto a cylinder's axis.

## Where to look

`crates/geom-brep/src/intersect.rs`: `plane_cone_section` and its doc's
steps 1 to 4 (step 2 states `e_δ`), `apex_start`, `pair_bound` and its
derivation, `decide_across`; `Rounded` and `magnitude` in `geom_core`;
how a `Plane` stores its origin and what `Frame`/`RigidMotion` promise
about it; how the `Interval` lane reads the same gap (the pinned test
runs `f64` and `Interval` twins in its first row); the session box
(`geom_core::tolerance::SESSION_BOX_EXTENT`, 1 km) and the admission
rule in `crates/geom-core/README.md`, "Float rounding"; who calls
`plane_cone_section` (the Boolean's plane×cone pairs, a chamfer or
countersink cut through an apex) and what a user who drew that sees;
the other tests of `pn_apex_tangent_generator.rs` and the
`pn_apex_*` predicate rows.
