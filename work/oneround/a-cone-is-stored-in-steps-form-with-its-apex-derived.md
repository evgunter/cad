---
id: a-cone-is-stored-in-steps-form-with-its-apex-derived
kind: unit
title: a cone is stored in STEP's form (an axis point, its radius there, its slope) with its apex derived
status: open
opened: 2026-12-19
priority: P2
cost: H
---


From the reach-lengths design fork on `[ev]` PR 9580 (both designers agree; `analysis/design-fork/oneround-reach-lengths` @ `a87a18e38ff`).

**The class it lifts (N1).** A cone nearly parallel to its axis stores an apex at about r·L/δ, which passes the run's rounding reach. PR 9580 refuses it, pinning `sweep revolve_axis_gaps::a_kink_in_a_pocket_has_the_outer_loops_reading` (default ε, apex about 4.0e6 m) and topo's `a_seamless_frustum_band_does_not_hold_its_apex` (least ε, apex 10 km) to the refusal; this unit turns them back. At the default ε the class arises only from a revolve profile transformed in float32 or at 6–8 digits (a wall 10–200 nm off parallel). Precision alone tilts no wall.

**The state.** `Surface::Cone` stores (an axis point, at the carrier's point nearest the box's centre, or at the piece; the signed radius there; the slope), STEP's own CONICAL_SURFACE form. The apex is derived where a reader needs it. Import stops converting to the apex. A cylinder is this form at slope zero.
- The apex readers that want it as a point (apex rulings, apex vertices, mesh fans, the apex closed forms) act only where the piece reaches the apex, which is in the box.
- A closed form through a far apex refuses at that reading under Re-posing's lever clause ("the pose's band also reaches as far as the quotient's lever passes the run's rounding reach").

**The size**, as the floor lane scoped it (unchecked): cones are matched at about 850 source sites, and about 1,500 lines in about 200 files name the apex (topo 805, geom-brep 478, mesh 117). L to XL.

**Ratified text.** "An apex" leaves the Stored-lengths bullet's parenthesis with this unit, a re-wording. One designer reads the re-form as a change to PR 9580's approved plan ("kept as the exception … until a model needs it") and drafts a Re-posing sentence for Ev (`round-3/A.md` §4). Put it to Ev when this unit is proposed.

Builds after PR 9580, and after the anchor unit (it uses the same anchor).
