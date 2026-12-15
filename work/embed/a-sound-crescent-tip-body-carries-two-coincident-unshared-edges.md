---
id: a-sound-crescent-tip-body-carries-two-coincident-unshared-edges
kind: issue
title: A crescent-tip boolean the finish admits as SOUND carries two distinct edges coincident end to end between shared vertices, and reads Crosses on a records-free re-read
status: closed
opened: 2026-12-14
priority: P3
cost: M
pr: 8634
branch: embed/contact-depth
closed: 2026-12-15
---


Found by contact-depth's per-key identity census (PR 8634), on a local
probe that re-reads every body the at-rest finish accepts with
`clearance::embedded` and no records (the census hook, applied
uncommitted after `Bar::of_gate` in `crates/topo/src/validate.rs`;
budgets `DEFAULT_MAX_CELL_DEPTH`, 65,536 pairs).

## Finding

`short_arcs_at_a_crescents_tip`
(`crates/sweep/tests/a_closed_conic_in_the_partners_face.rs:1650`) and
`short_arcs_at_a_turned_tip_at_the_finest_band` (`:2347`) build the
boss and the holed plate whose rims are tangent at the tip, and pin
their ops `Built` (`Tip::Built`, `:1566`: `SOUND` in one shell at the
closed form). Each 12-face solid the ops build, at `f64`, holds two
faces that meet along the tip's short segment through **two distinct
edges coincident end to end**, between two vertices both faces hold,
with no edge shared. Witnesses (`s = 1e-5`; the `1e-6` rows alike at a
tenth the length):

- `FaceKey(3v1)` and `FaceKey(13v1)`, both on `SurfaceKey(3v1)`, the
  plane `x = 0.299999999985` (the boss's chord wall): 3v1 `sense: true`
  over `z ∈ [0, 1]`, outward `+x`; 13v1 `sense: false` over
  `z ∈ [−0.5, 0]`, outward `−x`. Both hold vertices 5v1 and 6v1,
  `(0.299999999985, ∓3e-6, 0)`; 3v1 bounds the segment between them
  with its own edge (1v1/4v1), 13v1 with its own (23v1/24v1). The
  re-read's point is `(0.299999999985, 0, 0)` on both, distance `0`.
- `FaceKey(8v1)` and `FaceKey(9v3)`: the same on the hole's chord plane
  `x = 0.299999999955` (`SurfaceKey(8v1)`, senses true/false), vertices
  13v1/14v1, point `(0.299999999955, 0, 0)`, distance `0`.
- The same class at a fold rather than a coplanar pair, distance
  `1.755e-16`: `FaceKey(6v1)` (the `z = 0` cap, normal `−z`) against
  `FaceKey(13v1)`, and `FaceKey(8v1)` against `FaceKey(13v1)`, a chord
  wall of normal `(−1, −1.5e-5, 0)`; each runs its own edge along the
  segment between the shared vertices `(0.3, 0, 0)` and
  `(0.299999999985, 3e-6, 0)`, point `(0.299999999977, 1.513e-6, 0)`.

The point is on an edge of each face and on no edge both hold: the
body's boundary meets itself along the segment. The records-free
re-read reads `Crosses` (`Crossing`, `crates/topo/src/clearance.rs:7217`:
a separation "decided not strictly positive") on 24 such solids in the
crescent row and 8 in the turned tip's; main 7adcfa85a9 reads the same
solids `Refused(Budget(Pairs))`, undecided.

## What refuses it

Nothing, today: the finish admits each solid and the rows pass. A door
that reads the solid's own embedding without the finish's records
would refuse it `Crosses` — `clearance::embedded` as the shell's
cavity door calls it (`crates/topo/src/shell.rs:4634`,
`ShellError::CavityCrosses`) is one. How the finish's own read passes
these solids (a record over the tip, or a read that never reaches the
pair) is not traced here; that is the first step.

## Open

Either the boolean joins the two coincident edges into one shared edge
(the tip a touch the topology states), or it refuses the op typed at
the tip; in both the `Built` pins at these rows move. Banded P3 as a
latent unsoundness (a `SOUND` body whose boundary meets itself off its
topology); it is P0 if a consumer of the shipped body reads it as
embedded.

## 2026-12-14: re-measured on contact-depth's fix head, banded P0

Re-measured on `embed/contact-depth` `bc146ba005` (PR 8634's fix pass),
with a probe applied uncommitted at the top of the rows' own union
reader, `united_at_the_run`
(`crates/sweep/tests/a_closed_conic_in_the_partners_face.rs:1611`): each
union the rows pin `Built` is read by `topo::clearance::embedded` over
all its faces, at the run's band, budgets `DEFAULT_MAX_CELL_DEPTH` and
65,536 pairs. Command: `cargo nextest run --profile ci
--ignore-default-filter -p sweep --test all -E
'test(=a_closed_conic_in_the_partners_face::short_arcs_at_a_crescents_tip)
| test(=a_closed_conic_in_the_partners_face::short_arcs_at_a_turned_tip_at_the_finest_band)'`,
default ε, `f64`; both rows pass.

- **The public op is `topo::union`** (`A ∪ B` and `B ∪ A`, through
  `every_op_both_orders`). **What the user sees:**
  `Ok(BooleanResult::Body)`, one shell, the finish's verdict `SOUND`, the
  closed-form volume within 1e-7 and a mesh `check_mesh` accepts. Nothing
  says the boundary meets itself.
- **24 unions read, all 12 faces.** 16 read `Crosses`:
  - the crescent row's `both` (s = 1e-5 and 1e-6), `no vertex at the
    tip`, `the boss's spans the tip` and `the hole's spans the tip`, on
    (3v1, 13v1) for `A ∪ B` and (8v1, 9v3) for `B ∪ A`, as before;
  - `one side`, on the fold pairs (6v1, 13v1) and (8v1, 13v1);
  - the turned tip's `φ = 0` with and without the tip vertex.
- The other 8, the turned tip's `φ = 0.7` and `φ = 2`, with and without
  the tip vertex, read `Refused(Budget(Pairs))` on (12v1, 13v1) or
  (9v3, 12v1): undecided, not certified.

**Band: P0.** `work/README.md` reads "a live wrong answer" as P0. A
normal verb, `topo::union`, returns a body it states `SOUND` whose
boundary meets itself along the tip's segment through two edges no face
shares, and every consumer that takes the finish's verdict as the
body's embedding (the GUI, `step-export`, a further boolean) is handed
that answer. The geometry is a tangency held to a 1e-5 segment, at the
scale of the tolerance's own rows, so the class is narrow. The band
reads what it is, not how often it is reached.

## 2026-12-15: closed, not a defect (a recorded tie)

A trace lane read the row on main (`embed/w3-briefs`
`notes/crescent-tip-trace.md`). Its premise, that nothing in the body
states the touch, fails:

- **The tip is a recorded tie.** The two edges along the tip's segment
  are a confirmed `EdgeEdge` contact record (in the crescent's `A ∪ B`,
  `EdgeEdge(1v1, 24v1)`; in `B ∪ A`, `EdgeEdge(17v3, 18v1)`), which tier
  3 hands on (`Settled::Coincident`), `census::unbacked` finds backed,
  and `confirm_only` confirms at the gate's tier (`Bar::of_gate`,
  `Tier3Prime`). At the turned tip the vertices are two keys a
  `VertexVertex` record ties, beside an `EdgeEdge` record.
- **That is the representation `[topology.tiers]` tier 3′ chose**: a
  touch through distinct entities, "any other touch is its contact
  record". The half-edge model has no four-use edge, so the boolean
  records the touch rather than joining the edges.
- **Why the re-read read `Crosses`.** A records-free
  `clearance::embedded` reads every recorded tie as a meeting by
  construction; each witness pair above is two of the four faces
  around the recorded pair. Main's records-free read of the same 24
  unions is `Refused(Budget(Pairs))` at the hole's shallow 3e-5 rad
  wedge (12v1, 13v1 or 9v3, 12v1), not at the tip.
- **The remedies would each revise ratified text** (joining the edges
  needs a four-use edge; refusing the op contradicts recording a touch
  the op decides), and neither is owed.

The two rows (`short_arcs_at_a_crescents_tip`,
`short_arcs_at_a_turned_tip_at_the_finest_band`) are witnesses for
EMBEDGATE's gate, which asks the embedding question and reads a
confirmed record as a tie (PR 8650, `census::self_ties`): on that gate
they should read the tip as a shared edge. The P0 band of 2026-12-14
is withdrawn with the premise.
