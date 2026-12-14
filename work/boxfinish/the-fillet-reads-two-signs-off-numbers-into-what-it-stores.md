---
id: the-fillet-reads-two-signs-off-numbers-into-what-it-stores
kind: issue
title: The fillet reads two signs off numbers into what it stores: tangent_point's copysign(rho) and the line×line setback's half_tan.abs()
status: closed
opened: 2026-11-24
priority: P1
cost: M
blocked_on: []
closed: 2026-12-13
pr: 9119
---


Found by the signed-radius unit's sweep of `.abs()`, `copysign` and
`signum` in the constructors
(`work/boxfinish/a-verb-stores-a-radius-as-a-magnitude-and-the-symbolic-tier-cannot-use-the-sign-its-gate-decided.md`),
and left by it: neither site stores a radius. Both are in
`crates/profile/src/sugar.rs`.

**1. `Leg::tangent_point`, the circular-leg arm.** The tangent point is
`arc.center + spoke · (arc.radius / spoke.norm().copysign(rho))`: the
measured spoke length is given the sign of the offset radius
`ρ = R − σ·τ·r`, a sign read off a number into a stored point. The
enclosing-class gate (`fillet_offset_*`) refuses only a definite
Negative of ρ, so a ρ in band of zero reaches the `copysign` at either
sign, and the stored point then jumps across the leg's centre with the
rounding of ρ. Over a box the `copysign` is an atom the symbolic tier
holds no sign for.

**2. `line_line_fillet_trims`, the setback.** `setback = radius ·
half_tan.abs()`, where `half_tan = tan(φ/2)` of the corner's turn. The
function already holds the turn's side as a literal (`sgn`, from the
decided `fillet_corner_turn`), and `σ·tan(φ/2)` is the same positive
length with no magnitude taken; as written the setback is an `abs`
atom over a box, and the fit margins (`fillet_leg_fit`) and the trimmed
ends built from it carry it.

`work/profile/the-fillets-registered-tangency-says-it-holds-where-the-doors-decisions-hold.md`
is about what the fillet registers and names neither site; whoever
takes that row reads the same function and can take the second site
with it.

**What the first site costs over a box, measured.** The `Radius`
arrival with a fillet between it and a straight arrival
(`profile::test_support::arc_verb_loop`'s `"radius"` case, the radius
boxed `2 ± 1e-4`, at `Sym<Interval>`): the extended arc's end, the
fillet's tangent point, does not read Zero against its own carrier
(`Arc2::off_carrier`), where every other verb's vertices do. The point
is `centre + spoke·(R/‖spoke‖)`, on the carrier only through a root the
tier holds as an atom. `recorded_directions::each_arc_verbs_stored_arc_is_exact_over_a_box`
leaves that one reading out for that case and says so. Over `2 ± 0.1`
the door does not build it at all (`fillet_leg_fit` undecided, its
enclosure `[−3.1, 1.3]`).

**The tests that say it is closed.**
- A circular-leg fillet whose offset radius is in band of zero stores
  the same tangent point at either sign of ρ, or refuses typed.
- A line×line fillet over a box on its corner stores trimmed ends whose
  forms hold no `abs` of the half-turn tangent.

## Where it stands (2026-12-13)

`boxfinish/fillet-radials` (the row this one is parked on) removes
site 2: the line×line setback no longer takes `half_tan.abs()`. Site
1, `Leg::tangent_point`'s `copysign(rho)`, is still there on that
branch. It is handed to that lane's fix pass as one item (the same
file and the same gate); if the lane says it is not its ground, this
row opens again for site 1 alone.

## Closed (2026-12-13, PR 9119)

Site 1: `Leg::tangent_point`'s circular arm is `arc.center + spoke ·
(arc.radius / spoke.norm())`. The sign it used to read off ρ is the
`fillet_enclosing_carrier` gate's verdict, "not Negative" (the enclosing
class refuses first), taken as the literal: the spoke as it points.
Site 2 went with the same PR: the setback is `σ·r·tan(φ/2)`.

The closing tests:
- `sugar::tests::a_tangent_point_is_the_same_at_either_sign_of_an_offset_radius_in_band`:
  one blend centre, ρ a quarter ε above and below zero, the same stored
  bits. Red with the `copysign(ρ)` restored.
- `recorded_directions::a_line_line_fillets_radials_are_its_legs_directors_turned`:
  over a box on the side and the radius, no trimmed end's form holds
  an `abs`.

Not taken: a typed refusal at a ρ decided Zero. Measured on the
branch: grid A authors radii equal to its carriers' (`r = 0.05·m`
against `R ∈ {0.15, 0.2, 0.4}`), so ρ is exactly 0 at about one corner
in eight, and refusing those as `OffsetLeverTooShort` turns 1530 of
its 10694 `NoCornerOfPair` envelopes into whole-path refusals and
moves five recourse censuses (`fillet_overrun_nearest_fit`,
`fillet_radius_at_anchor`, both `review_fillet_overrun_nearest_fit`
probes, `review_fillet_attr_r2_probes`). The same point at either sign
is the row's first closing condition and moves none of them. The
measured spoke's length is still a root over a box, so the `Radius`
arrival's extended end reads on its carrier to a decision, not as a
form (`each_arc_verbs_stored_arc_is_exact_over_a_box` keeps its
exception, with the reason corrected).
