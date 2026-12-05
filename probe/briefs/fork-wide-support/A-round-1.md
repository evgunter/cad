## For Ev

**Recommendation (likely): one door at reads, no new scalar, no new door for choices.** The final state:
1. **Reads go through the door.** At the box scalar, every read of a value (a sign decision, a validity/domain check, and the choice of a `select`/`min`/`max` arm) takes the meet of the value's interval with a certified enclosure of the value's expression over the box. The ratified sentence names the door, not the method ("any certified enclosure of its expression over the box").
2. **Methods behind the door.** Today that is the normal form, which is PR 7852. If the measurement below shows it pays, a first-order (affine) enclosure computed from the same graph is added as well. Either is an engineering choice, not a further question to you.
3. **Re-spelling for the box's sake stops.** The row of ~25 offsets closes unbuilt. A landed re-spelling stays only where `f64` conditioning or a bounded branch needs it (PR 7724's root clamp is the second kind).
4. **Implicit values.** A value found by iteration is E12's frontier: it carries its defining equation and is enclosed from its arguments' expressions.
5. **PR 7835 is not built.** `Real::chosen_point` on main is shown to you and gated.

**1. Where the dependence is carried — I move to the expression side** (likely). My first answer put it in the value, because the loss happens upstream: ~35,000 invalid asks, and roots that constructions consume. Two of the other answers answer that:
- **Reads include validity and arm choice.** Once that is granted, the invalid divisors are reached at the read. `sym/signed.rs` already encloses forms over the brackets to pick a `select` arm, so selections are reads too.
- **A stored root's width is then only cost,** paid as subdivision, unless it is the input of an iteration.
- **Iteration inputs are the frontier's case, not the channel's.** An implicit value is minted from its equation and its arguments' expressions, and a parametric Newton step encloses it over the box, so its seed's width does not persist.
- **What a value channel would reach beyond that:** only `f64`-structure uses of a bracket (levers, charges, budgets). That is cost, and nothing measured is blocked by it.
- **The objections stand.**
  - An affine channel is a second, lossy copy of what the graph holds exactly.
  - It would give up "the interval contains each member's `f64` result" everywhere. Under the door, that guarantee is given up only where the door answers, which is the 2(a) sentence on PR 7852.
- **So first-order dependence is worth having as a method behind the door,** evaluated from the graph at the read, never as a stored channel.
- **What decides whether it goes in:** the commissioned affine-from-graph reading.
  - If it decides at least the tightened centred reading's 23,144 of 37,278 tour asks at under ~600 µs an ask, and moves leaf time, certified mass or the 312 drives, it is added.
  - If it adds little beyond the form off the tour, the form stays alone.

**2. A choice read off a value.** On the tilted-cut result, the riding ray is not shown to need fixing: its mass loss was the record holding the reader's route, and with the form reading on and answers recorded once it certifies whole at widths 0.025 and 0.05.
- **The riding ray breaks no rule** (likely). It is computed at `T` from the body, and DESIGN `[scalars]`' choice clause governs what a lane scalar takes from `f64`.
- **So a choice for the ray is needed only if the side-reader measurement says so:**
  - If the riding ray with the expression read reaches PR 7848's widths (walls to ±0.2) with no wrong side, nothing is built.
  - If it falls short, the ray uses `chosen_point`, the one mechanism there is, and no second door.
- **Has main already crossed your PR 7155 line? Yes** (sure, read in `real.rs` and `sym.rs`):
  - At `Sym`, `chosen_point` replaces a value that depends on the parameters with a literal: a value made into a fixed point and returned as a `T`.
  - It merged through PR 7659 and PR 8270 for the face anchor. Neither was an `[ev]` PR, and it has no README row and no call-site gate.
- **What you should see either way:**
  - one DL5.2 sentence: "a choice may be read off a value, as a constant `T`, only where every point of its enclosure answers alike";
  - a gated call-site list, each with its invariance argument, as `register_equal` has (today: the anchor).
- **A `T` and not an accessorless value** (likely): its one consumer stores it.

**3. "Cost, not defect": right, with the line stated** (likely). A reader's test for a new site: shrink the box. If the excess width shrinks with it, and the margin's true range is at least a band away from zero, the width is cost and subdivision owns it. It is a defect when:
- (a) the true range lies within the band, or within rounding of it: only cancellation decides it, never splitting;
- (b) the width does not shrink in proportion to the box: invalid or unbounded values, a hull of branches, an opaque value whose enclosure is fixed;
- or the width turns a branch or an iteration wrong rather than wide.

Cost becomes refusal (`Budget`) in many-parameter boxes, at 2^d leaves per halving. That is priced in leaf time, not repaired per site.

**4. If you rule on the split instead:**
- **The door at reads** (my recommendation now, and one other's): one mechanism, lazy, and the dependence held once.
- **An affine value channel:** it also reaches `f64`-structure uses, at the price of a second copy and of member containment everywhere.

Either way: PR 7852 yes with 2(a), the 25-offset row closed, no new door for PR 7835.

**Confidence.** The door over the channel: likely. The cost/defect line: likely. No ray door: likely, decided by the side-reader count. `chosen_point` owed to you: sure.

## For the orchestrator

- **The commissioned measurements are right.** Add to the affine-from-graph run that validity reads are switched on, so the invalid asks show under each method; one of my first-report claims rests only on that.
- **`chosen_point` call sites on main:** `geom-brep/src/extent.rs:145` (the anchor), plus its tests. I did not check whether `topo`'s side reader can take it at a dual: the default returns the value with its tangent.
- **I withdraw from my first report:**
  - the `Sym<Affine>` scalar;
  - "remove the second readings once the scalar lands". Under the door they are removed if measurement 1 of the second report shows nothing lost.
- **The tilted-cut note** shows the parted record, not the ray, cost the mass. My first report did not use that 2.83 → 0.71 figure.
