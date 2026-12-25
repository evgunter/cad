# A point is placed on a face by values

Row: `work/scalar/a-sections-witness-is-placed-on-a-face-at-t-so-it-is-read-again-at-its-angle.md` (P1, M), on PR 11077's branch, and this unit stacks on it. Common brief: `briefs/implementer-common.md`. Single FULL review.

## The ruling (2026-12-25)

**Project what the placement gathers, and not the body.** `contain::placement_on_carrier` gathers from the body (the loops on their carriers, the point rings, the face's region, the surface) and then decides about one point. What it returns is a selection: a key, an enum, an `f64`. By DL5.3 a selection is taken on the value alone. So the gathering stays at `T`, and everything after it runs at `T::Value`, with a `Point3<T::Value>`.

`copied_out` at the guard is refused: it certifies the operand again, and a dual's Boolean could then fail for a reason that is none of its own. The finished base body is refused too: merged and cut-in operands are not in it.

## The order

1. **Whether a dual gets there**: a counter in the `place` closure over the existing dual rows, the six cone and rod Booleans among them. Then a row of your own: a Boolean at `Dual64` whose pair has a counted loop that the faces do not hold, so that the witness is placed. If you cannot build one, tell me before the rest: the types still ask for the change, but its size would have to be weighed again.
2. **The split.** Gathering and deciding are two functions, and the deciding one is the same code for every scalar. No second placement for a dual. The callers that hold a `Point3<T>` (some twenty) keep a thin door that takes the value of their point.
3. **The bounds.** Try first whether the regions' readers can ask for less than `ScalarLanes`: a reader that decides and does not certify should not need it. Where one truly does, a per-scalar door as `AtRestPolicy::turn_at_base` is the pattern in the tree. No new `Bounds` seam in `real.rs` without a word to me.
4. **Then** `SectionComponent::witness`, `Component::witness` and `Section::touch` become points at `T::Value`; `Chosen::on` and its mark go; `point_touch.rs` hands on its point's value.

## What must hold

- **Nothing is copied where the scalar is its own value** (`T::view`). The placement is one of the hottest readers there is: time the drives that place most points, on both trees, at `f64`, and say the numbers.
- **The log is the same at every scalar but a dual, record for record**, over the fast sets of `topo` and `sweep`. At a dual the verdicts are the same, and what differs in the log is named.
- A dual's refusals are the same ones as before.
- If the scalar map has to be written by hand for a dozen types, look first for what the types share: `CarrierLoop` and its arcs may hold a `Curve3` whose map exists. Past some 600 lines of plain mapping, stop and tell me.

## Not in this unit

`Real::from_computed` leaving the dual by type: that is the closing unit of the parent row, after this one and PR 11080.
