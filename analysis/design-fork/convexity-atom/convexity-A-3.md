# designer-1, round 2: three classes or five

**I moved to three classes.** Final answer: Convex (material angle from 0 up to a half turn, cusps included), Smooth (a half turn), Concave (above a half turn up to a full turn, slits included), as a set.

## Facts checked (all confirmed, from reading)

- **A fillet builds on cusps and slits.** `crates/sweep/tests/a_knife_edge_fillet_builds_where_its_ball_is_defined.rs` exists, with `a_curved_keel_on_the_floor_builds_its_slit_form.rs` beside it. The battery carries a knife as a link with a convex or concave side and builds it.
- **`KnifeEdge` has one cause.** `KnifeRefusal` has the single variant `NoRoom { radius }`, raised in `battery::room_at` when the offsets do not cross at this radius.
- **It is the same question a crease is asked.** `room_at` decides one margin for both branches; a crease that fails it refuses `BallDoesNotFit`. So a cusp is treated as the limiting convex edge, with its own name for the refusal only.
- **The chamfer refuses a knife** as `ChamferArmUnsupported`, by name.

## What moved me

- **My main reason for five was false.** I said a cusp refuses `KnifeEdge`, so "the creases a fillet can round" needed its own grouping. A fillet rounds cusps and slits. My round-1 reading of `Branch::Knife` as evidence of a class difference was wrong: it selects a root, not a different verb outcome.
- **The failure modes differ, and three fails loudly.** With five, "the convex edges" leaves a cusp out in silence although the fillet would have rounded it. With three, the cusp is in, and a verb that cannot take it (the chamfer, or a radius with no room) says so and names it. `[loud-failure]` decides this.
- **Continuity.** A cusp opened by a small angle is a convex crease. With five, the same description on nearly the same part gains or loses the edge at that boundary; with three it does not.

## What of mine still stands

- **"Convex" then includes an edge whose faces are tangent.** The other report concedes this and answers it by definition: the selector's word is about the angle of material, not about transversality. I accept that, on one condition: the SELECT-DESIGN paragraph must say so in terms, because DESIGN `[topology.conventions]` uses "a convex crease, a concave crease or a tangency" for contact, where a cusp is a tangency.
- **"Transverse creases only" cannot be said.** True, and now without a caller: the only verb that cares is the chamfer, which refuses by name.

## Consequences for the unit

- One `topo` function takes the kept `EdgeClass` to the three, and the blend's cusp-to-convex, slit-to-concave side choice calls the same one.
- `EdgeClass` keeps cusp and slit apart for kernel readers.
- Three or five stays out of the sentence put to Ev; the three-class table goes in the body as the visible part.

Confidence: likely.
