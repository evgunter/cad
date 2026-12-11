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

# A fillet's tangent point where its offset circle shrinks to a point

## What needs deciding

`profile` builds a 2-D fillet of radius `r` at a corner between two
legs (lines or circular arcs). On two arcs, `ArcCarrier::offset_circles`
(`crates/profile/src/sugar.rs`) places the fillet's centre `P` by
meeting the two offset circles (centres the carriers' own, radii
`ρᵢ = Rᵢ ∓ r`), and `Leg::tangent_point` reads each tangent point off
`P`: the centre pushed out along its spoke from the carrier's centre to
the carrier's radius, dividing by the spoke's measured length.

As `r` approaches a carrier's radius the offset circle shrinks towards
a point (`ρ₂ → 0`), the spoke `P − O₂` shrinks with it, and whatever
error `P` has across the spoke moves the tangent point along its
carrier by `R₂/|ρ₂|` times as much. The code bounds that with the
`fillet_offset_lever` gate: it forms a least lever

```text
least_lever = LEVER_ULPS · f64::EPSILON · R₂ · (d² + ρ₁² + ρ₂²) / (d · ε)
```

(`LEVER_ULPS = 128`, `ε` the band's zero width) and decides
`|ρ₂| − least_lever` at the band, refusing `OffsetLeverTooShort`
otherwise. `LEVER_ULPS`'s doc calls it "the ONE empirical number" in
the gate: a count fitted over 300,000 accepted corners (worst measured
ratio 20.1), guarded by a tripwire literal in
`profile/tests/review_s2.rs`
(`an_uncertifiable_tangent_point_refuses_instead_of_being_returned`,
an ε crossover near 2.53e-10). Only the outgoing leg is gated (the
doc derives why the incoming one is held by an identity), and a
line × arc corner (`Leg::offset_line_circle`) carries no such gate at
all; the same doc records 2 of 762,686 natural line × arc corners
exceeding ε at ε = 1e-12 (worst 3.9e-10) and calls that an open gap.

Under the principle above, `least_lever` is an `f64` value built from
a count of roundings, held and decided on. **What places a fillet's
tangent points, and what decides whether a corner can be filleted at
this radius, where an offset circle shrinks towards a point, so that
what `profile` emits is within ε of the fillet the user asked for (or
is refused with a true lever), on arc × arc and line × arc corners
alike, and nothing holds a count of roundings?**

## Why it is a question now

The track that removes every `f64` rounding charge has this site. The
census that listed it read the divergence of `R₂/|ρ₂|` as a property
of the construction rather than of a formula, and could not say what
replaces a fitted count there. That reading is mine and unverified:
check which part of the amplification is the geometry's own
sensitivity (how far the tangent point of two circles moves when one
of them moves, as their radii come together) and which is the formula's.

## Where to look

`crates/profile/src/sugar.rs`: `ArcCarrier::offset_circles` and its
doc (the gate, its derivation, the asymmetry, the line × arc gap),
`LEVER_ULPS`, `Leg::tangent_point` and its doc (why it divides by the
measured spoke), `Leg::offset_line_circle`, `offset_radius`, the
clearance decisions before the gate, the enclosing-class gate
(`fillet_enclosing_carrier`) and what it lets through at Zero;
`crates/profile/README.md` (the fillet sections; "Zero (r within the
band of R) is not the enclosing class"); `profile/tests/review_s2.rs`
and `fillet_refusal_envelope.rs`; what verifies an emitted fillet
(the README's "The fillet door never mints a joint the verify layer
refuses"); who calls the fillet door and what a user who asked for a
fillet of nearly the arc's own radius sees; the refusal
`ArcTrimRefusal::OffsetLeverTooShort` and the recourse it offers;
`[tolerance.recourse]` in `docs/DESIGN.md`; the admission rule and
the session box in "Float rounding".
