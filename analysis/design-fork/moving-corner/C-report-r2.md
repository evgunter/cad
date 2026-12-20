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
