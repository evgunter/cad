# Moving corner, round 2: designer A

Read on `origin/main` `b7d49949f8`; my checkout is `d86c590da1`, and the line numbers are from it (`crates/topo/src/injective.rs` unless named). Read, not run.

## 1. The two spellings at ask 11's stopping read

**The corner.** `Presented::corner` (3590) is `image` (3511) of the piece's frame at its own corner: `surface.eval(chart(o))`. For a plane's line corner the frame's `o` is `f.o` (8130–8153), the chart point of *one of the face's own two edges at the vertex*: `segment` (in `present_plane`, about 7958–7971) reads `chart(carrier.eval(t0))` and `chart(carrier.eval(t1))`. So:
- `c = S_cap( chart( L_e1(t_end) ) )`: the end of an edge's line carrier, dropped onto the face's surface through the chart.
- It is not a pcurve end, not a chart inverse of the stored vertex, and it never reads the stored vertex. `e1` is the first of the corner's two edges in the loop, so it may be the shared edge `14v1` or the cap's other edge `13v1`.

**The anchor.**
- *Plane through one shared line edge* (`planes_through`, `line_of` and `about`, about 22280–22300): `q = line.eval(at(mid_param(t0.lo(), t1.hi())))`, a point of the shared edge's line at a constant mid parameter. `n = m − d·(m·d)/(d·d)`, with `m` a lifted midpoint bisector and `d` the stored direction. It lists the edge and its ends. **`q` is not the vertex.**
- *Plane at a shared vertex alone* (the `([], [])` arm, about 22322): `q = *b.vertices.get(&v)`, the stored point itself.
- *The graph* (`graphs_of`, 22827–22840): `root = carrier.eval(u)`, `u` the vertex's end parameter held to the piece. It is a closed-form evaluation of the carrier. **It is not an iterated value**, so B's and C's reason for excluding the Graph reads does not hold on reading.

**Would they reach one normal form at `Sym`?** In three cases, not one:
- *Edge plane, `e1` the shared edge.* `c − q = d·(t_end − t_mid)` plus the surface drop, so `ψ(c) = (t_end − t_mid)·(n·d)`. `n·d = m·d − (d·d)(m·d)/(d·d)` is zero as a quotient in lowest terms. It cancels, if the drop does (for the cap, `z = 1` against a line stored at `z = 1`).
- *Edge plane, `e1` the other edge.* It needs `L_13(t_end) = L_14(t_start)` as expressions: two carriers, each spelled from its own origin, direction and length. That is two `carrier_endpoint` identities chained. E12's algebraic atoms (`sqrt(X)² = X`) can cancel it if both lines are spelled from the profile's vertex. I cannot tell by reading whether extrude spells them so.
- *Vertex-alone plane.* `c − V` is one `carrier_endpoint` identity plus the drop.
- **Where it does not cancel, C's estimate is right.** The mean-value form's derivative is itself read with the dependence lost, so the remainder is of order Δh², about 5e-4 at ask 11, far above ε. The door then leaves the read unsettled.

**The measurement that settles it.** In the instrument4 harness, at ask 11's leaf, for each failing `Zero::Point` read: rebuild `n`, `q` and `c` at `T` from the unlowered body (as PR 9639's `pair_chart` does for chart ends) and log (i) whether E12's identity test returns zero for `n·(c − q)`, (ii) the door's bracket width, (iii) which case above it is. If any separator kind that certifies the member cancels in (i), the door cures the ask.

## 2. Tier 3's fact

- **It does not exist as asked.** `Facts` (820) keeps classes, runs, singular vertices and ties. `Tier3Facts` (`rest_facts.rs` 178) keeps no residual. Nothing is kept per face per vertex for the point a corner is presented from.
- **What does exist, one level down:** the edge certificate (`geom-brep/src/certify.rs`, about 6015–6040) reads `carrier_endpoint_start` and `carrier_endpoint_end` as `Margin::of(spec.carrier.eval(t).distance(vertex))` at `T`, and keeps `max_residual: T`. These are E12's founding identities by name, and they already pass over these documents' leaves (the leaves reach the gate).
- The presented corner's offset is made of exactly those: one or two `carrier_endpoint` residuals and the edge's residual on the face's surface.
- **Adding a per-face, per-vertex fact at tier 3 is the larger unit, and it is the same read.** It must compute `S(chart(L(t_end))) − V` at `T` through the door, so it meets the same cancellation question, in a second home, for a quantity only this one reader wants. The smaller unit is to hand the question what tier 3 already measured.

## 3. Answer the other side

**Does my round-1 means cure asks 11 and 17 and the Graph reads? Not shown, and I withdraw the claim that it does.** A fresh `ψ(c)` at `T` cures them only where the chain in §1 cancels by normal form. C's objection stands against my means as I stated it.

**C's means has the mirror gap, and the trace shows where.**
- The separator is generally *not* built through the vertex's stored point. The edge plane is built through the shared edge's line. So "zero by construction" is true of the line, and the code already uses it there: a side on the listed edge is read zero by membership, with no value (`sign_on`'s `zero_on`).
- From the line to the corner as presented there are up to three residuals (two carrier ends, one surface drop). Each is within its own tolerance. Taking the offset as zero concedes their sum, where the ratified sentence concedes one offset decided within ε, "not summed". At `f64` that would also change verdicts for bodies whose residuals sum past ε, which C's "at every scalar" entails.

**What survives of both.** The construction argument is right about *why* the offset is small. The by-value read is right that it must be *decided*, not assumed. The two meet in one means:
- The offset is bounded per member by residuals already measured at `T`: `|ψ(c)|/|∇ψ| ≤` the distance from `c` to the listed cell, which is at most the sum of the kept residuals of the carriers `c` is spelled from. That sum is a `T` value (zero where E12 proved the identities), read through the door and decided within ε as the sentence says.
- It reads no position lowered to `Interval`, so the motion never enters. It needs no new cancellation: it reuses reads that pass today. It reaches the Graph separator, whose root is a carrier end.
- It does not decide a tier-3 fact again; it reads tier 3's measured values and decides the one thing that is the question's: their sum against ε.
- Its cost: at a body with real residuals it is a triangle bound, looser than today's direct value. So a value that does not move keeps today's direct read (as E12 says of such a value), and a zero-width replay records as its witness does.

## 4. Recommendation now

**Final state (unchanged, `likely`).** The family is certified with its promise whole; the general state is PR 8421's.

**Means (moved, `likely`).** At a corner presented at a vertex the separator lists, where the values move, the offset is the composed residual of the carriers the corner is spelled from, as kept at `T` by the edge certificates, decided within ε. Where they do not move, today's read.
- *Needs checking before it is built:* that the certificate's kept residual covers the edge on *this* face's surface, not only the ends; and that it is reachable from the question's `Facts`. If it is not kept per face, that part is the unit's addition to the verdict.
- *If the §1 measurement shows the direct `ψ(c)` cancels for every separator kind that matters,* the direct door read is simpler and tighter, and I would take it instead. The measurement decides between the two means; it does not touch the state.

**Ratified text: still none, and now with a stronger reason.** The sentence says the corner is read as on the separator "where its offset is decided within ε", and gives today's means as the implicit's value at the presented point. A bound on that value from tier 3's residuals is a means of deciding the same offset at the same level. If "Today's means" is reworded with the code, it should say the offset is bounded by the residuals tier 3 measured where the values move. It should not say "zero by construction" (C's wording), which states less than the code may rely on.

**What moved:**
- from "read `ψ(c)` fresh through the door" to "compose tier 3's measured residuals", because the trace shows the fresh read chains up to three identities and C is right about what happens when the chain does not cancel;
- I now agree with C that the question should not re-derive what tier 3 measured.

**What did not move:**
- the offset stays a decided value, never an assumed zero. The trace strengthens this: the anchor is not the vertex, and the corner never reads the vertex.

**Corrections to others, from the trace:**
- B and C: the graph's root is not iterated.
- B: "`q` is the vertex's own stored value" holds only for the vertex-alone plane. A provenance flag on `q` would exclude the edge planes, which are most of the 405k Linear reads.
- C, condition 1's second case (built from carriers the vertex lies on) is the one that actually applies; condition 3's fact does not exist today.

**Must-refuse row this adds:** a moving corner whose two edge carriers each end within ε of the vertex but on opposite sides, so the composed offset exceeds ε at every member. It must refuse. It pins "not summed away".

Not checked: whether `e1` is the shared edge at ask 11; how extrude spells the top edges' carriers; PR 9439's thread.

designer A
