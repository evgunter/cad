# The moving corner: reconciliation round 3

You are one of three designers on this fork, labelled A, B and C. Below are the three round-2 answers as delivered. Earlier rounds: `briefs/design-moving-corner-round1.md` (9ecd4314839) and `briefs/design-moving-corner-round2.md` (9403addf32c) on `embed/w3-briefs`.

---

## Designer A, round 2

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

---

## Designer B, round 2

# Moving corner, round 2: designer B

## 1. The two spellings, traced on `origin/main` (1c29dd0c00, `injective.rs`)

**The corner.** The cap's corner piece at 9v1 is `present_plane`'s two-line corner, a `Map::Affine` frame whose origin `o` comes from `two_edges` (:8126–8152).
- `o` is built by `segment` (:7958–7972) as `chart(carrier.eval(t0))`. That is the **shared edge's line carrier at its parameter at the vertex**, projected into the cap's chart.
- `Presented::corner` (:3590) gives that origin's image, `surface.eval(chart(..))` (:3511–3517).
- So the corner is **neither the stored vertex nor a pcurve end**: it is the cap plane's projection of L(t0), where L is edge 14v1's line.

**The separator** at ask 11 is the line-edge plane, `planes_through`'s `about` (:22302–22307).
- q = `line_of` (:22287), which is **L at the span's midpoint parameter**, an `f64` constant, L(t_mid).
- n = m − d·(m·d)/(d·d). Here d is L's stored direction, which moves with h. m is a constant lifted from `f64` midpoints (`lift(bisector(… vmid(d)))`; `vmid` and `lift` at :1726–1736).
- `on` lists both ends of 14v1 (`through`), so `on.holds(at_v)` passes at 9v1.

**Decomposition.** Write N for the cap's unit normal and O for a point of the cap plane. Then per member:

n·(c − q) = (t0 − t_mid)·(n·d) − ((L(t0) − O)·N)·(n·N) + (frame rounding)

- The first term is zero as a real identity, since n ⟂ d by how n is built.
- The second term is the offset of the shared edge's carrier off the cap's plane at the vertex: an edge residual on that face.

**At `Sym`, through the door:**
- E12's normal form is a quotient of polynomials in lowest terms (`sym.rs` module doc, `Div` read as a·b⁻¹, :51; the quotient form, :992). So n·d → 0 by normal form, given d's expression and a constant m.
- For this extruded body, L's z and the cap's z are the same `distance` expression, and the cap's frame axes are exact. So the second term also → 0, and **the door cures ask 11 and ask 17** (likely; not run).
- For the class, that fails:
  - wherever the edge is not on the plane by spelling: an intersection edge whose expression holds an iterated root, or a frame whose stored axes are only orthonormal to rounding. The first-order remainder is then O(Δh²) (C's ~1e-4), far above ε;
  - wherever the separator is the graph's (`corner_value` off an iterated root, :18340). There the door gives nothing.
- In those cases the read is refused honestly, but not cured.

**Measurement that settles the door's half (optional):** at ask 11's leaf, in a harness, build edge 14v1's `Line` at `Sym`, the cap's frame at `Sym`, and n from the walk's constant m and d at `Sym`. Evaluate E12's door on n·(c − q)/|n|, and log whether the normal form is zero and the door's bracket. I predict zero. It changes nothing below.

## 2. Tier 3's fact

**Facts:** the question's `Facts` (:820–835) hold classes, runs, singular vertices and ties. They hold **no residual**.

**What the gate does decide**, and the question runs only on bodies that passed it:
- **Check 5** (`validate.rs` :9109–9135) reads every edge's carrier over its span against each adjacent **plane**, through `read_edge_incidence(carrier, t0, t1, plane, band)` at T. That bounds L(t0)'s offset off the cap: the second term above.
- **D4 ¶2 residual certification** (`validate.rs` module doc, :168–171) holds each carrier against its endpoints. That bounds L(t0) against the stored vertex, needed by the vertex-only plane (:22324–22340, whose q is the stored vertex).
- **Curved faces have no such fact.** Containment against curved surfaces is deferred (:7134).

**Size of C's unit for planes:**
- It needs no new tier-3 decision. A finished body passed check 5, so the bound holds of every member at the gate's band.
- What the unit adds is narrow: each separator constructor states its identity (n ⟂ d with q on L; or q the stored vertex), and the order-zero arm takes the bound from the passed gate instead of reading a value.
- That is smaller than carrying T values into the walk for the door.
- For curved faces it would mean building the deferred tier-3 containment, a larger unit. Until then those reads stay by value, as today.

## 3. The other side

**Does my (door) means cure asks 11 and 17?** Yes, likely, by exact cancellation on this body. It does not cure the graph reads; they are not needed here, since Linear certifies, and they are refused honestly.

**Its flaw:** whether it cures depends on how the body was spelled, not on what the body is. It also re-decides a tier-3 fact (an edge's residual on its face) over a cell, at a scalar where that fact is as wide as the motion.

**On C's side**, the overclaim objection is answered **if the means is stated as a bound, not as zero**:
- the corner as presented is, by `segment`'s construction, the plane projection of L(t0);
- check 5 bounds that offset within the band at every member;
- so |ψ(c)|/|∇ψ| ≤ band, which is today's means' own level ("decided zero at the band").

C's round-1 phrase "takes the corner's offset to be zero" does overclaim; the bound does not. It holds at every scalar, including an `Interval` bracket, since check 5 decided over the bracket.

## 4. Recommendation now

**Final state (unchanged, sure):**
- the family is certified, with the promise unchanged;
- the drive, the budgets and E6/E7 are unchanged;
- the wide-range refusals are traced before anything wider is built.

**Means (moved, to C's refined; likely):** at a `Zero::Point` (and later a `Zero::Side`) under a separator built from the shared edge's carrier or from the vertex's stored point, the order-zero reading is not a value read. It is:
- (i) the constructor's identity (the zero set holds that carrier or point at every member), stated with its proof at the constructor, on an allowlist keyed by constructor and never by `on.holds`'s vertex key;
- (ii) the corner's offset off that carrier or point, bounded by the gate's passed residuals (check 5; D4 ¶2), read from the verdict and never decided again.

Every other case, including `Banded` listings, curved faces without a tier-3 fact, and the graph, reads by value as today. Of those, the ones that move go through E12's door when PR 8421's lane at the pair reaches `injective`.

**Text:**
- The principle stands.
- **The "Today's means" sentence becomes:**
  > "Today's means: where the separator is built from the shared edge's carrier or the vertex's stored point, its zero holds them at every member by its construction, and the corner as presented lies off them by no more than tier 3's residuals of that carrier on the face and at its end, read from the verdict; elsewhere, the value of the separator's implicit at the point the corner is presented from, over its gradient's length, decided zero at the band."
- E7 and E12: none.
- One inconsistency in ratified text, not this fork's: the principle says "decided within ε", and its means and check 5 decide at the band.

**What moved, and why:**
- The trace shows the identity splits into the separator's own construction and an edge residual that tier 3 has already decided. The clause says the question "reads tier 3's facts from its verdict and never decides one again".
- The door re-decides that fact, and cures only where the spelling happens to cancel.
- C's means rests on what the body *is* (it passed check 5), holds at every scalar, and is the smaller unit.

**Did not move:**
- the diagnosis and the principle (a family's width is not a value's error);
- the must-refuse rows. My row 3 now pins the constructor allowlist: the same vertex key with q off the carrier must read by value.
- that zero-as-assertion is unsound. Only the bound is sound.

— designer B

---

## Designer C, round 2

# Moving corner, round 2: designer C

## 1. The two spellings at ask 11's stopping read

All citations are `origin/main`, `crates/topo/src/injective.rs` unless marked.

**The separator.** The cap `1v1` and the wall `4v1` share one line edge, `14v1`, so `planes_through` takes the one-line arm, `about` (:22302). The separator is `Psi::Linear{n, q}`, where:
- `q = line.eval(at(mid_param(t0.lo, t1.hi)))` (`line_of`, :22287). That is the edge carrier's point at an f64 mid-parameter. **It is not the vertex.**
- `n = m − d·(m·d)/(d·d)`, with `d` the stored `dir` and `m = lift(bisector(...))` built from `pmid` headings. So `m` is a chosen constant.
- `on = through(&[r])` lists `14v1` and its ends, so `on.holds(at_v)` is true for `9v1`.
- My round-1 framing, "the separator passes through the vertex's stored point", was wrong for this arm. It holds only for the vertex-alone arm `([], [])` (:22324), where `q = b.vertices[v]` (:22328).

**The corner.** `Presented::corner` (:3590) is `image((x,x),(y,y))` (:3511), which is `surface.eval(o + x·a + y·b)`.
- Read from a plane's line edge (`present_plane_corner`, `Map::Affine{o: p, ...}`, :15583), the corner is `p` or `p + 1·a`.
- `p` comes from `chart_line` (:14276): `[(L(t_end) − origin)·u_ref, (L(t_end) − origin)·v_ref]`. That is the projection into the plane's chart of the line carrier evaluated at its stored end parameter.
- So the corner is `P(L_e)`: `L_e` (the read edge's carrier at its end) projected orthogonally onto the cap's plane. It is not the stored vertex, and it is not a pcurve end.
- The quadrant route (`charts[0].at(first.1)`, :15226) uses the chart curve's end instead. I did not establish which route ask 11 takes. The trace says `Zero::Point`, which fits either.

**What the offset is, then.** For the read edge `r = 14v1`:
`ψ(corner) = n·(P(L_e) − L_e) + n·(L_e − L_mid)`.
- **The second term** equals `(t_e − t_mid)·(n·d)`. It is exactly 0 at every member, by `n`'s construction (`n ⊥ d`). As a normal form it is zero too, since `m·d − (d·d)(m·d)/(d·d)` cancels in lowest terms. It is not a residual, and taking it as zero overclaims nothing.
- **The first term** is the carrier's end off the cap's plane. It is the only real residual in the reading.
- At `Interval`, the first term is negligible, and the whole 2×Δh width comes from the second term, `n·(L_e − L_mid)`. Two separately enclosed points on a line that turns with `h` give a wide result even though their difference lies along `d`.

**Would E12's door settle it, over the whole read, at Δh = 0.0234?**
- **The second term:** yes, by normal form, if `n`, `q` and `L_e` are carried at `T`.
- **The first term:** only if `P(L_e) − L_e` cancels as a polynomial. That needs `u_ref·u_refᵀ + v_ref·v_refᵀ + w·wᵀ = I` to hold symbolically, which is true only for a frame with rational, non-moving axes.
  - The extruded cap's frame is likely fixed, so the term likely cancels here.
  - For a moving, tilted plane it does not cancel. The first-order form (`sym/read.rs` `product`, :552) then carries a remainder of radius × radius, about (|dw/dh| · Δh/2)², roughly 1e-4 at this leaf. That is far above ε, so the read refuses. The refusal is honest, but the case is not cured.
- **A's shape, `n·δ` with `δ = corner − anchor`, read through the door:** `δ` is not tiny here. It runs about 0.25 m along `d`, so `n·δ` is narrow only if `n` also comes through the door. The decomposition above avoids that requirement.

**Measurement that settles it.** Use asks 11 and 17's leaves in instrument4's harness. At `sign_on`'s `Zero::Point` arm, for each failing Linear read, log:
1. which arm of `planes_through` built ψ (`about`, two-line, or vertex-alone);
2. the route of the presented corner (`chart_line` end, or chart-curve end) and which edge it was read from;
3. the interval widths of `n·(L_e − L_mid)` and of `n·(P(L_e) − L_e)` separately.

The prediction is that `about` builds ψ, that the corner comes from the `chart_line` end of `14v1`, and that the whole width is in the first quantity (`n·(L_e − L_mid)`).

## 2. Tier 3's fact

- **A per-vertex residual for the presented corner does not exist as a stored value.**
- **A fact that bounds this term does exist.** Check 5, planar-boundary containment (`validate.rs`:9109; read at :9124, `read_edge_incidence(carrier, t0, t1, plane, band)`), decides at the lane scalar `T` that every adjacent line carrier lies on its plane over `[t0, t1]`, ends included, zero at the band. That is the same standard the order-zero read uses today.
  - A finished body exists only if check 5 passed, so the fact is held by the verdict's type.
  - For an orthonormal frame (by type, at every member), `|P(L_e) − L_e| = dist(L_e, plane)`, and check 5 bounds that distance. So check 5 bounds term 1 as the corner is presented, through the chart.
- **Vertices:** check 3's point incidence (`validate.rs`:8970) holds each vertex on its plane, which covers the vertex-alone arm's `q`.
- **Not covered by one fact:**
  - **A corner read from the other edge** (for example the cap's corner read from `13v1` against a separator through `14v1`). The term is then check 5 on `13v1` plus both edges' end offsets from `9v1`: a sum of two band-zero bounds, which is not within ε. That is the "not summed" clause.
  - **A corner on a curved face read through a pcurve.** That is a row certificate I did not trace.
- **Size of the unit.** No tier-3 work is needed. The order-zero read needs to know which carrier built ψ and which route presented the corner. That is a small tag on `On` or `Psi`, at `Interval`, with no `T` in the walk. The door means needs `T` values carried into `injective` (PR 9639's `pair_vertices` precedent), which is a larger unit.

## 3. The overclaim objection

- **Against the switch, A and B are right.** It drops term 1. My round-1 wording, "the corner's offset is the vertex's residual on its face", was also imprecise: it named the wrong anchor and the wrong residual.
- **Against the corrected means, the objection does not hold.**
  - The construction argument takes only term 2 as zero, and term 2 is exact at every member. It is not a residual.
  - Term 1, the real residual, is still decided within ε. It is read from check 5, which bounds the corner as presented through the chart for the `chart_line` spelling on a plane.
  - So nothing the clause concedes is dropped.
- **Where neither fact nor construction applies** (a cross-edge corner, a pcurve corner, the graph's arm), the read falls back to the value read: through the door where `T` reaches it, otherwise today's interval read.
- **Correction to my round 1 on the graph arm.** I said the graph's root is iterated. `corner_value`'s doc says the root is "the carrier's point at the vertex's end parameter", which is not an iteration. So the door may reach the graph arm too. My claim was likely wrong. It does not bind here: the switch certified through the Linear arm.

## 4. Recommendation now

**Final state (unchanged, likely).** The family is certified and the promise is unchanged. The general state remains PR 8421's: lanes at the pair.

**Means of the unit (moved).** The order-zero read splits the offset by how the separator was built:
- **(i) The part along what the separator is built through** (`n·(L_e − L_mid)` for a line arm; nothing for the vertex-alone arm) is zero by the constructor's algebra.
  - It is never read.
  - It is stated at each constructor, with its proof in the doc comment, in the manner of E12's registered-identity door.
  - `Banded` listings are excluded.
- **(ii) The corner's residual off that same carrier** is the conceded offset, decided within ε.
  - Where the corner is presented from the separator's own carrier on a plane (`chart_line` of the listed edge), it is read from check 5's pass.
  - Otherwise it is read by value: through E12's door once `T` reaches the read, or today's interval read until then.

Compared with A and B, this means:
- cures asks 11 and 17 without symbolic cancellation of the frame;
- needs no `T` inside the walk for the measured case;
- keeps A's and B's door as the general fallback, so their means and mine compose rather than compete.

**Text.** The today's-means sentence of `[topology.tiers]`' order-zero passage changes to, in substance:

> "Today's means: the separator's implicit at the presented corner, over its gradient's length, read as two parts: its part along the cell the separator is built through, zero by that construction; and the corner's offset off that cell, decided zero at the band, as tier 3 decided it where tier 3 reads that offset, and as the value's enclosure elsewhere."

The principle is unchanged, so this is a change of means. E6, E7 and E12 are unchanged.

**Parity.** The means applies at every scalar, so a zero-width replay and its witness record alike (A's E6 concern).

**Confidence.**
- The decomposition, and that term 2 is exact: sure.
- That check 5 bounds term 1 for the `chart_line` spelling: likely.
- That ask 11 takes that spelling: unsure until the §1 log.

**What moved:**
- The anchor is the carrier's mid-point, not the vertex.
- My means changed from "construction plus the vertex's residual" to "construction for the along-part, plus check 5 or a value read for the residual".
- I withdraw my graph-root claim.
- The diagnosis, the final state, and D, E and F losing did not move.

## 5. Must-refuse rows

My round-1 rows stand. Add:
- A row where the corner is read from an edge other than the separator's listed one, with both end offsets near ε. It must take the value read, not the check-5 shortcut.
- A plane whose line carrier sits off the plane by 2ε at the edge's end at some member, with tier 3 bypassed. It must refuse.

designer C

---

## Where round 2 left it (the orchestrator's reading)

All three traced the same facts:
- `q` is the shared edge's line at a mid parameter;
- the corner is that line's end projected onto the plane through the chart;
- n·(L_e − L_mid) is exactly zero by n ⊥ d, and holds the whole interval width;
- n·(P(L_e) − L_e) is a real residual;
- check 5 (planar-boundary containment) decides that residual at the band, at `T`;
- the graph root is not iterated.

All three reject an assumed zero, and all three keep the principle.

**The candidate agreed means** (C's §4, with B's statement of it):
- (i) The part along what the separator is built through is zero by the constructor's algebra. It is stated with its proof at each constructor, on an allowlist keyed by constructor, never by `on.holds`' vertex key; `Banded` listings are excluded.
- (ii) The corner's offset off that same carrier is decided at the band. It is read from check 5's pass where the corner is presented from the separator's own carrier on a plane, and by value everywhere else (a corner read from another edge, a pcurve corner, curved faces), through E12's door once `T` reaches the read.

A's round 2 composes several measured residuals and holds that a sum is not conceded. Under the candidate, a sum never arises: the cross-edge case reads by value.

**Open:**
- **Text.** A: none. B and C: reword the order-zero "Today's means" sentence, each differently. B also notes "within ε" against "at the band".
- **The measurement** all three name is dispatched (which arm, which presenting route and edge, and the two parts' widths at asks 11 and 17). It decides whether the measured asks take the check-5 route. It does not decide the means.

## Round 3: what to answer

Send your answer to the orchestrator (`session_018u3gVFQSECnnYvnvggrF2a`, the claude-code-remote `send_message` tool), at most 50 lines, then end your turn.

1. Do you agree with the candidate means as stated above? If not, name the exact sentence you would change, and why.
2. **Text.** Must the "Today's means" sentence change with the code, and if so, to what? One sentence. Or must it not? Read CLAUDE.md's ruling ("Ratified text states a principle; a detail in it is the current means", Ev, PR 9181) and say which side of it this is. Is there anything here that needs Ev's decision, as opposed to landing with the code?
3. If the measurement comes back with the corner presented from the OTHER edge (13v1) at ask 11, what is the unit then?
4. Your confidence now.

Work read-only. Name no model.
