fillet-radials, first note. Estimate for what is left: about 8–10 hours of lane time.

Base: boxfinish/fillet-radials af8684af88 = constructed-loop bbbe4284c6 + arc-turn ef364fc073, pushed. The merge conflicted in 6 files. Imports take the union; tests keep both sides; SegmentKind's doc is merged, its doctests spelled with UnitVec2; half_turn takes ArcSweep and a UnitVec2 radial. One real clash: BlendArc, which constructed-loop made `{ segment, kind }` and arc-turn `{ segment, arc, turn, radials }`. Every consumer in the merged tree reads arc-turn's fields, so I kept those with radials: [UnitVec2<T>; 2]. The workspace, tour and wild all type-check.

THE TYPE: replace BuiltArc's `facts: Facts` + `radials: Option<[UnitVec2<T>; 2]>` (with `radial()`'s live assert) by
  enum Facts<T> { Registered { radials: [UnitVec2<T>; 2] }, Decided }
and ConstructedSegment::Arc's radials become Some exactly when the facts are Registered. "Proved, no radials" then has no constructor and the assert goes.

WHAT FIGHTS IT on constructed-loop's shape: Facts::Registered is claimed today by constructions that hold NO radials, and the strict type makes each one record radials or drop to Decided (losing its endpoint registrations):
- the line×line fillet (this unit): records −σ·n̂ᵢ off the legs' directors; fine.
- tangent_arc (path.rs ~3998): its radials are attached by the caller (`.radial([away(u), away(end_ang)])`); fold them in, a few lines.
- the incoming leg arcs (family.rs ~1527, the Radius/Sweep/ArcLen legs; head_on_circle Registered): the centre is r off the tip along its normal, so the start radial is the turned tip direction. Likely cheap; to measure.
- the side arcs (family.rs ~270 and ~378, side_arc with Facts::Registered) and the arc-carrier fillets (sugar OffsetCentres::crossing, centre_facts Registered): their tangent points come from a projection onto a circle, so a radial is a root. These cannot record a root-free radial.
Ruling wanted: for the side arcs and the arc-carrier fillets, (a) a strict type now, with those dropped to Decided (their landing and carrier-end registrations go; I would measure what that costs), or (b) the strict type only on the line-carrier constructions this round, with those held as an explicitly named third state (endpoint facts registered, radials not root-free) and filed under fillet-side-and-centre-arcs-…
Until you answer I am building everything that does not depend on it: the fillet's radials and setback sign, the rows, the pins, the drive-memo diagnosis and the cone-wall run on main.
