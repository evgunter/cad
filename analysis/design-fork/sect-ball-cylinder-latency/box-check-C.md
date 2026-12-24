# Box check for round 2 (designer C)

Probe `box-probe.rs` beside this file (release, default ε = 1e-9, band to 1e-8); raw output `probe.out`, `probe-sym.out`.
One dimension is a box of width `w`. A moved body is finished at a point, then moved by `FinishedBody::moved`.
**✓** builds. **L** = no lane: `GermSectionUnbuilt { why: Carry(NoLane { scalar }) }`, at the section's carry.
**e** = undecided: an `Indeterminate` enclosure about as wide as the box, inside the band, at the stage named below.

| at `Sym<Interval>` | 0 | 1e-10 | 1e-8 | 1e-6 | 1e-3 |
|---|---|---|---|---|---|
| 1a ball ∪ coaxial rod, the rod's radius boxed | ✓ | ✓ | e1 | e1 | e1 |
| 1b the same, the ball slid along the axis by a box | ✓ | e2 | ✓ | ✓ | e3 |
| 2a ball ∪ rod 0.1 off axis, radius boxed | **L** | **L** | e1 | e1 | e1 |
| 2b the same, the offset boxed | **L** | **L** | e1 | e1 | e1 |
| 3 torus − brick (spiric rim), the plane's distance boxed | ✓ | ✓ | e4 | e4 | e5 |
| 4 brick − brick, one slid by a box | ✓ | ✓ | ✓ | ✓ | ✓ |

| at plain `Interval` | 0 | 1e-10 | 1e-8 | 1e-6 | 1e-3 |
|---|---|---|---|---|---|
| 1a | ✓ | ✓ | the revolve door, `SliverAxisClearance` | same | same |
| 1b | ✓ | e, `Coincidence(TangentSide)` | e, `ContainRead::Edge` | same | e1 |
| 2a, 2b | **L** | **L** | 2a the revolve door; 2b e1 | same | same |
| 3 | ✓ | e, `SeamUnspanned` (`ContactRead::Touch`) | e5 | e5 | e5 |
| 4 | ✓ | ✓ | e5 | e5 | e5 |

e1 `CurvedPierceEscalated`, `ArcCylinderRoots` (`ConicQuadricRead::SubSide`): an operand's arc against the cylinder, before
any section. e2 the result gate, a pcurve's `Envelope` check. e3 `CurvedPierceEscalated`, `Crossing(OnEdge)`.
e4 `Escalated { Coincidence(Section) }` (`CarrierRead::Unadmitted`). e5 `CrossingInsertion` → `DescriptionUncertified`,
an edge's end against its curve (`EndpointStart`, `MappedSource`).

## What it shows

1. **The fact holds at a point and below ε**: the fitted pose has no lane at either scalar, and every closed-form pose
   builds there, the spiric included.
2. **It does not carry the weight round 2 put on it.** Closed-form curved poses do **not** build over a box wider than ε
   today, bar one row (1b, to 1e-6): a boxed radius refuses the coaxial rod from 1e-8, and the spiric refuses there too.
   A stack-up on an on-centre hole is refused today as one on an off-centre hole is. Only planar work builds to 1e-3.
3. **Why**: the closed-form refusals are undecided readings whose enclosure is the box's own width. They read as gaps in
   arms (readings not yet posed through the expression: `Sym` cures planar work and not four curved readings), the kind
   that the BOXFINISH tracker rows hold. I found no design text ruling them out (`likely`). The fitted refusal differs in
   kind, `NoLane` at every width, so no narrower box helps; whether the design rules that out I cannot say (`unsure`).
4. **Off-axis rows past 1e-8 never reach the section**: e1 stops them at the reading that stops the coaxial rod. A fitted
   lane over a box, or a formula kind, would change today's answer only at w ≤ 1e-10.
5. **Cost at `Sym<Interval>`**: a coaxial union takes 9 to 13 s at a point; row 2b at 1e-10 ran 169 s to its refusal.

So "an answer or none over a box" is true in principle and false of today's kernel. The formula's advantage at a box
scalar is real only if the closed-form arms come to build over boxes of practical width, which this does not show.
