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
