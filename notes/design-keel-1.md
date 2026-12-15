# EMBEDCHART design: is a vertex a rounding off a carrier on it? (designer 1)

Tree: main `11e9d78c4f` (PR 9408 merged). Every claim below cites code by name.

## For Ev

Nothing here needs Ev's ruling, as I read it. The recommended change concedes no
more than main concedes today (below). Two points touch ratified text, and the PR
body should state both:

- **DESIGN, the certified pair and "A side, and the order it is read at"**
  (`[topology]`, around "That crossing the proof concedes"). That clause already
  ratifies the concession this fork is about: "The lower orders are zero on what
  is shared only to within the stored data. How far they could carry the piece
  across the separator is bounded as one distance and decided within ε. That
  crossing the proof concedes." A vertex a rounding off a carrier is exactly
  that: a zeroth-order term that is zero only to within the stored data. The
  recommendation reads it the way the clause says, with a bound far inside ε.
  Provenance: the checkout is shallow. `git log -S` finds the phrase only at
  render and merge commits back to a graft (2026-12-07), so I could not find
  who wrote the clause. I did not rely on it being Ev's.
- **`[simple.conditioned]`** (geom-core README "Float rounding", Ratified Ev
  PR 6329): "nothing charges, pads or estimates float rounding". Main's guard
  already charges `few_ulps` here, through its width bound (`on_both_carriers`).
  The recommendation keeps that one site and its charge, and adds no new one.
  No re-posing removes it (K2 below), so it stays a hand charge with a reason.

**One reading for Ev to know about, not a question.** The three "false" bodies
(`the_door_refuses_the_bodies_whose_faces_meet_off_the_shared_edge`) have V ε
off the cube face's plane and faces meeting 1.0–2.1e-9 (≈ 1–2ε) off the shared
edge. The DESIGN clause above concedes a vertex's own error and the proof's
crossing, each within ε, "not summed". So it is not clear that DESIGN calls these
bodies false. They sit at the edge of what it allows. The program pins them
refusing, and the recommendation keeps them refusing seven orders of magnitude
clear of the cap. I would leave that pin alone and say this in the PR body. A
DESIGN-literal reading at ε (K4 below) would put them on a knife edge.

## For the orchestrator

### Recommendation: K1, restated. Decide V on a carrier where the carrier's value at V is enclosed within a rounding of zero. (likely)

`on_both_carriers` changes from "the enclosure `w` holds 0 and is no wider than
`few_ulps(scale)`" to **`w ⊆ [−c, c]`**, where `c` is a short chain's rounding at
the carrier's term bound at V. Today `c` is `few_ulps(scale)`, which is the same
number as geom-core's `rounding_charge(scale)` (16 unit roundoffs). The keel's
turned pose builds: `[8.84e-17, 8.84e-17]` lies inside `±1.8e-15`. The three
bodies still refuse, because their residual is about 1e-9.

### Premise corrections (report first)

1. **"Fail-closed, with no concession" is false (sure).** Main's guard admits V
   where `0 ∈ w` and `width(w) ≤ c`. The enclosure holds the exact residual of
   V's stored point on the stored carrier, so an admitted V can still lie up to
   `c` off the carrier. Membership then reads `ψ = 0` at a corner that is up to
   `c` off. So main already concedes exactly what K1 concedes: a carrier residual
   of at most `c`. What main adds is a test on which side the rounding fell. A
   true residual of `1e-15` enclosed as `[−1e-15, 1e-15]` is admitted, while the
   keel's `8.8e-17`, enclosed exactly, is refused. **K1 widens no bound. It
   removes a dependence on the sign of a rounding.**
2. **What the issue is evidence of (likely).** It is the same flaw as
   `one_stored_line`: a property ("V is on the carrier", "one line") decided as
   equality of values. That holds in the as-built pose and breaks under a turn,
   which is the program's measure (every row in every pose). The right decision
   reads the property to a rounding. Main's guard was already that, but it was
   spelled as equality.
3. **K2 is infeasible (sure).** Three generic planes (the keel's V is on 7v5's
   turned plane, `z = 1`, and a third face) almost never meet at a float point.
   No mint can store V exactly on all of them. Storing V's residual with V would
   record a value that can be derived from V and the carrier: two sources of one
   truth. The vertex's certified tolerance (ε) is already stored, and it is what
   lets the 1e-9 bodies through.
4. **K3 is K1 with more machinery (sure).** The partner's own corner lies within
   `δ` of V, inside any plane widened by `δ` about V. So a widened wedge can
   certify a pair at a shared vertex only by excluding a ball of radius about
   `δ/s` around V, where `s` is the lesser departure sine. That is the same
   concession. With `δ` equal to the measured residual and no cap, K3 admits
   the 1e-9 bodies. With a cap, it is K1.

### What is conceded, and its scale

- **Quantity.** A point of either face within `c` of the separator plane through
  V, on the other face's side, goes unread. This is DESIGN's order-one "lower
  orders zero only to within the stored data". Every such point lies within
  `c/s` of V's corner. The departure is decided at the band over the extent
  (`read_apart`, `parts`), so `s ≥ band/extent`.
- **Can a meeting hide in it?** Only one confined to a ball of radius `c/s`
  about V, between faces that are within `2c` of each other across that ball.
  At `|V| ≈ 1`, `c ≈ 1.8e-15`. Worst case: at `s` at the band (`Kε/extent`,
  about 4e-9), the ball is about 4.5e-7 m across, and the two faces are within
  about 4e-15 of each other throughout it. That is far inside ε, so DESIGN reads
  them as one point. Main concedes the same ball today (correction 1).
- **Decided within ε, as the clause asks.** `c` is at most `ADMISSION_FLOOR`
  for an in-box V (`16u · 1e3 ≈ 1.8e-12`), and the run's admission rule bounds
  the floor by `(K−1)ε`. To make it literal at a run admitted at its least ε,
  also require `decide(c)` to be `Zero`. That costs nothing and matches the
  clause word for word. (likely)
- **Scale (likely): the carrier's term bound at V, not `|V|` alone and not 1.**
  - 1 is wrong. A body a hundred units out (one of the program's poses) has
    residuals of `ulp(100)` or more, above `few_ulps(1)`, so it would refuse.
  - `|V|` alone undercounts. A plane's residual `n·(V − o)` (`Psi::value`)
    rounds at `|o|` too, and a sphere's `|V − c| − r` at `|c|` and `r`.
  - The scale should be `max(|V|, |o|, r)`, the carrier's stored data beside
    V's. Every `Psi::Carrier` value is a signed distance, so the bound is in
    metres.
- **The P3 row (`few-ulps-is-taken-at-several-scales…`).** This site is not a
  chart value and is not the touch's scale question. It is a distance in metres
  from stored coordinates. I would spell it `geom_core::rounding_charge(terms)`,
  "the one home of the charge" (same constant), and take it off `few_ulps`'
  caller list. If EMBED prefers `few_ulps`, the site should say why its scale is
  the one that rounds. Either way it does not join the touch's scale.

### Other readings, and why they lose

- **K2** (exact V, or a stored residual): infeasible, or a second copy of a
  derivable value (correction 3).
- **K3** (widened wedge): the same concession behind more code (correction 4).
- **K4, DESIGN-literal: concede any residual decided within ε.** It is coherent
  and the clause permits it. It certifies more (any vertex within ε of its
  carrier). It loses because it lands on the three bodies' exact boundary (δ ≈ ε
  at ε = 1e-9). Whether they then certify turns on `decide`'s band edge, which
  is a fragile pin. The cap at a rounding is 7 orders clear on both sides
  (8.8e-17 against 1e-9). It is reversible later toward K4 if Ev wants that.
- **Status quo** (refuse the keel turned): keeps a decision that depends on the
  sign of a rounding, against the program's every-pose measure, for no soundness
  gained (correction 1).

### Callers whose behaviour changes

- `on_both_carriers` (`crates/topo/src/injective.rs`, ~19470): the condition and
  its scale. It is EMBEDCHART's (PR 9408).
- Its one caller, `first_order`'s `at_vertex` (~19142): EMBEDSMOOTH owns
  `first_order`. More pieces are tagged where V is a rounding off a carrier. No
  other caller changes.
- Docs: `parted_at_its_vertex` ("Where membership at `v` is relied on") and the
  module's `# The ε concessions` list. Main leaves this concession unlisted.
  Add it beside "A separator concedes once more", with its bound `c/s`.
- **The EMBEDSMOOTH row** (`the-vertex-arms-read-a-corner-at-v-…`): applying
  the decision to the one-shared-vertex arm (~19225) and `notch_apart` (~19348)
  then costs turned poses nothing. I would move the decision into
  `parted_at_its_vertex` itself, so that a tag is honoured only where V is
  decided: one gate for all three callers. That is EMBEDSMOOTH's to land.
  Coordinate, don't take it.
- EMBED (`few_ulps`' scales): no caller of `few_ulps` changes if the site moves
  to `rounding_charge`.

### Rows

- **Must build:** the keel row (`a_fate_corner_inside_an_edge_of_its_faces_division_builds`),
  every pose, including turned about z. Re-run PR 9408's door census against main.
- **Must refuse:** `the_door_refuses_the_bodies_whose_faces_meet_off_the_shared_edge`
  (3 refuse, 2 apart `Embedded`).
- **Unit row** `a_shared_vertex_is_decided_on_a_carrier_only_as_a_rounding`.
  Keep its legs (on the plane: decided; 1e-9 off: not; 1e-9-wide enclosure:
  not). Add:
  - a point enclosure 0.4 ulp off (`8.8e-17` at `|p| ≈ 1`): decided;
  - the same with a negative residual: decided;
  - `2c` off: not decided;
  - V a hundred units out, 1 ulp off: decided;
  - a plane with a far frame origin and V near it, residual `ulp(|o|)`: decided
    (pins the scale).
- **Crossing negative at the conceded scale.** Rerun
  `a_corner_a_rounding_past_straight_is_never_parted_from_a_partner_in_its_sliver`'s
  "a rounding" and `1e-7°` legs with vertex 1 stored `c/2` off `z = 0`: still
  not parted. The sliver runs the whole reach, far past `c/s`, so the
  concession cannot hide it. Its control is still parted.
- **Mutants:**
  1. Drop the cap (always decided): the 3 bodies go red.
  2. Cap at the band or ε: the 3 bodies, red or knife-edge.
  3. Revert to "holds 0": the keel turned and the 0.4-ulp leg go red.
  4. Scale at 1: the hundred-out leg goes red.
  5. Scale at `|V|` only: the far-origin leg goes red.
  6. Test one end only (`lo ≥ −c`): the `2c`-positive leg goes red.

### Cost: E

One condition and its scale, two doc paragraphs, unit legs, and the census and
keel re-measurement. No new type.

### Defects off the question (not filed; say where they belong)

- **The conic-end concession is the same hazard at ε (likely).** Module docs,
  "A separator concedes once more". A plane or graph listing a conic's end
  vertex reads a partner's corner there as zero by membership, where the vertex
  may lie up to the edge's certified tolerance (ε) off. That is the mechanism
  review A found certifying the 1e-9 bodies, and it is accepted there with no
  cap. It belongs on EMBEDSMOOTH's vertex-arms row as a third site, measured the
  same way. The collapsed-side membership ("within the band", the module's last
  paragraph) is the same shape.
- **Errors in the brief.** "Fail-closed, with no concession" (correction 1).
  The row says the open question is "few_ulps of |V| or of 1". The answer is
  neither: it is the carrier's term bound.

### Assumed or unchecked

- I did not run the keel or the census. The admission claim for the keel rests
  on review B's measured `8.84e-17` against `few_ulps(1.0032) ≈ 1.8e-15`.
- I assumed the 3 bodies' residual is about 1e-9 (their `d = ±1e-9`, "V lies ε
  off"). The test doc says so; I did not re-measure it.
- I did not measure the departure sine at the keel's V. The `c/s` ball is a
  bound, not a measurement.
- I could not find who wrote the DESIGN clause (shallow checkout).
