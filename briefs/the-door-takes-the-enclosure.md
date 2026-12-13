# Unit brief: the solved-value door takes the enclosure; a corner's root is a crossing

**Branch** `scalar/the-door-takes-the-enclosure`. Its base is PR 9147's head `4c9c76dfddd8e5600e7020c5236ff764ce374d35` (`scalar/the-composite-states-its-enclosure`), which is under review now.
- This unit is stacked on 9147. Merge that branch in whenever it moves, and merge main once 9147 lands.
- Open the PR against main, with "stacked on PR 9147; merges after it" as the first line of its body.

**Row** `work/scalar/stored-solved-values-whose-check-differs-in-kind-are-not-behind-the-door.md`, whole, above all "Weighed (2026-12-13)". This brief is half the row. The other half, the three feet on a carrier, runs at the same time in the lane `scalar/one-foot-on-a-carrier`, which builds on your door.

**Ratified text** `crates/geom-core/README.md` DL5.2, as ruled on `[ev]` PRs 8145 and 9134. Read both rulings.
- A searched value is admitted only inside the enclosure its search proved, by the residual of the equation it solves.
- A reader gets that enclosure's length as the reach.
- A further condition is a decision read at the admitted value.

**The designers' record** is on branch `analysis/design-fork/stored-solved-values-whose-check-differs-in-kind`, file `analysis/design-fork/stored-solved-values-whose-check-differs-in-kind.md`. Read only that file. Designer A's reading, which this brief takes: `decide_admit` holds half of DL5.2's check. It should take the enclosure as a type only a proving search mints, and derive the reach from it.

## What must be true

1. **The door takes the enclosure.** `geom_core::solved::decide_admit` takes an enclosure value, and only a search that proved it can mint one. It refuses a candidate outside the enclosure, and the `Reach` it returns is derived from that enclosure, not stated beside it by the caller.
   - Today three sites spell the containment test by hand: `certify.rs` `admit_stored`'s `inside()`, which 9147 extends to the composite, the conic and line × chart arms; `spline_face::admit_in_box`; and `spline_face::settle`. Each now goes through the door.
   - 9147's sealed `composite::Bracket`, the conic's `Bisected` and the line × chart `Advance` are the enclosures that exist now. Say how each mints the door's type.
   - The sign re-read (`changes_sign`) is the check of the enclosure's own proof. Decide whether it moves into the door or stays the door's caller's, and say why in the PR body.
   - `geom-core` cannot name `geom-brep`'s types, so the door's enclosure is a `geom-core` type or trait. Design it so `geom-core` and the mints stay one rule, and push this commit first (see "The other lane").
2. **A corner's root is a crossing.** `topo::replace_face::corner_of_root` stores a root along a spline edge, from `offset_derive::plane_spline_root`, computed at `f64` and stored unchecked at `T`.
   - It becomes a curve × face crossing: proposed by the searched door that crosses a spline carrier with a plane (the ring composite, since 9147), and stored through the storing door, `admit_stored`.
   - The corner's present check (candidates held to each other within ε, `corner_apart`; `gap_within_eps`, which passes up to 2ε) stays as a decision read at the admitted value.
   - `SplineRoot<T>`'s public `T` holding an unchecked root goes. The row says how.
   - If the composite cannot propose this root (the corner's plane is not one it crosses, or a short root's end is not a crossing), STOP and report what you measured.
3. **Markers re-owed.** `geom_brep::edge_nurbs::measured_foot` stores nothing, so it is a place: its marker moves to `places-held-at-t-re-enter-through-from-computed`. `topo::pcurves::mint::computed_foot` builds a fitted proposal under PR 7641's door, so its marker moves to `the-fitted-chart-image-is-c6s-fit-lift-and-a-pcurve-holds-it-at-t`. Update the row files' site lists to match.

## Rows and measures

- **A mutant that widens the enclosure by one band**, at the door, must go red at every door site.
- **A mutant that admits a candidate one band outside the enclosure** must also go red.
- **For the corner**: a row whose re-anchored end is now admitted through the crossing door at f64 and Interval, and whose answer at the door matches the old one where the old one was right. Measure every `replace_face` row whose answer moved, and say why each new answer is right.
- Run the `geom-brep`, `topo` and `sweep` fast sets, plus the slow sets of any file you touch.

## The other lane

`scalar/one-foot-on-a-carrier` writes one foot on a carrier and admits it through your door.
- **Push the door's commit (item 1's type and signature, compiling, with the three sites moved) before you start item 2.** Then send a one-line message naming the commit, with `send_message`, to the orchestrator session `session_013mPGJ2tTi93avT9LQ3X7aF`, which forwards it.
- Do not edit the feet's sites (`replace_face::carrier_foot`, `pair_section`'s `polished`, `Curve3::polish`, `Foot::on_carrier`): they are the other lane's.
