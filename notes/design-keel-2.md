# EMBEDCHART design-keel, designer 2: is a vertex a rounding off a carrier on it?

Tree: main `11e9d78c4f` (PR 9408 merged). Probe branch (not pushed): an
`eprintln!` in `on_both_carriers`, run on the sweep suite's
`the_door_refuses_the_bodies_whose_faces_meet_off_the_shared_edge`.

## For Ev

**The question.** At a vertex V two faces share, the certificate parts a
piece whose zero is V's corner by a plane through V, and today reads the
plane as zero at that corner by *membership*. Where a face's corner sits
a little off V, how far off may it be and still be read as zero?

**What is already ratified.** `[topology.tiers]` (Ev, PR 8533: "i think
this is good"): "the lower orders are zero on what is shared only to
within the stored data. How far they could carry the piece across the
separator is bounded as one distance and decided within ε. That crossing
the proof concedes." `[simple.conditioned]` (an `[ev]` PR, "margin scale
per Ev"): nothing charges or pads f64 rounding, and the one statement about
rounding is the run's admission check. Read as written, those two answer
the question: **within ε**, with no rounding-sized slack.

**The fact that makes it a question.** The 3 sweep bodies PR 9408 pins as
refusing (review A called them false certificates) have V off the cube
face's plane by **9.9999997e-10, 9.99999999947e-10 and −9.9999997e-10
m**. That is just *inside* ε = 1e-9: the fixtures place the cube `d = ±1e-9`
from the prism's edge, and the Boolean itself decided that contact at ε. So
the ratified text concedes exactly these. Their faces meeting 1–2.1e-9 off
the shared edge is the ε-merge's own residue.

**Options, as final states:**
- **E: read the corner by its value, decided within ε (recommended, likely).**
  The keel builds: its corner is 8.8e-17 off. The 3 sweep bodies certify,
  and their pin flips to `Embedded`. No rounding is charged.
  `on_both_carriers` and its `few_ulps` width bound go. The module's
  conic-end concession and this one become one concession: a vertex's
  corner is read on a separator listing it within ε.
- **R: concede only a rounding, `few_ulps` of the scale.** The keel builds
  and the 3 bodies still refuse. But it is a new rounding charge, against
  `[simple.conditioned]`. `[topology.tiers]` would need a sentence saying
  that at a shared vertex the order-zero term is conceded only to a
  rounding, not to ε. It also inherits EMBED's open scale question
  (`few-ulps-is-taken-at-several-scales…`).
- **F: concede nothing (today).** The keel refuses in the turned pose, and
  in general any vertex a rounding off a turned carrier refuses. It is
  sound, but a valid body fails by a coin flip of its pose.

**The one question:** *Is a crossing no deeper than ε beside a shared
vertex, which comes from the vertex's own stored offset (≤ ε) off a face's
carrier, conceded as `[topology.tiers]` says, so the three d = ε sweep
bodies certify (E)? Or must the door refuse it, conceding only a rounding
there (R, which amends `[topology.tiers]`)?*

No other option touches ratified text (`git log -S`: `on_both_carriers`,
the module's concession list and `few_ulps` sit only in `injective.rs`).

## For the orchestrator

### Premise corrections (before any design)
1. **The decision is made on the wrong quantity** (likely; nothing
   witnesses it yet). `on_both_carriers` decides V's stored point against
   each carrier. But membership relies on the *presented corner* being on
   the plane, and that corner is not V. `present_plane` builds the corner
   from the edge's line at its vertex parameter, projected into the plane
   (`segment`, `chart(carrier.eval(t))`, and `two_edges`' `o`). It can sit
   off V *in the plane* by up to the edge's certified end tolerance (≤ ε),
   which `on_both_carriers` never sees. The fix is to read `ψ` at
   `p.corner(s, t)`, not V's residual. Both E and R do that.
2. **"Encloses 0 or not" is not a rounding test.** The keel's value
   `[8.838e-17, 8.838e-17]` is an honest enclosure: the stored data really
   put V off by 8.8e-17. No f64 reading will put a turned plane through
   three or more f64 vertices.
3. **The brief's "false certificates sit about 1e-9 off" is ε itself, not
   seven orders above any reasonable scale.** It is the tolerance (measured
   above), so whether they are false is the Ev question.
4. **K3 (a plane widened by δ) is not a separate final state.** It is E or
   R spelled as a slab, and δ must still be bounded by ε or by a rounding.
   A slab separator also needs a radius about V where both faces may lie in
   the slab, so it concedes more than reading the corner's value does.
   Rejected (sure).
5. **K2 (exact upstream) is infeasible.** An f64 point can lie exactly on
   a turned plane only by accident, and only one vertex can be the plane's
   own origin. Storing V's residual stores a derivable value twice
   (`[one-way.readings]`). Rejected (sure).

### The design (E)
- **`sign_on`'s `Zero::Point` arm** (`injective.rs` ~18400). For a plane,
  `ψ` is read at the corner by its value over `|∇ψ|`, decided zero at the
  band (`is_zero`), whether the plane lists V exactly or only to the band.
  Today's `banded` clause becomes the rule, and `on.holds(&Along::at(v))`
  alone no longer reads zero. Membership stays for `Zero::Through` and for
  collapsed sides, which have their own concession
  (`vertex_at_singular_point`).
- **Soundness at Interval.** A piece's departure from its corner c is
  decided by sign, as before. With `|ψ(c)|/|∇ψ| ≤ ε` decided, each piece
  lies on its side of the plane except where it dips below by at most
  `|ψ(c)|` in `ψ`. So two faces can meet unread only within a crossing of
  depth ≤ ε off the separator, beside V. That is `[topology.tiers]`' "a
  distance decided within ε where the proof concedes it beside what the
  cells share", held on its own and not summed with V's tolerance.
- **The conceded quantity:** the presented corner's distance off the
  separator through V, in metres, at ε (the run's one ε). No `few_ulps`.
  One scale, ε, for every corner read on a plane listing its vertex,
  including the conic-end case the module docs already list (the two
  merge).
- **Under R instead:** the same reading, with `|ψ(c)|/|∇ψ| ≤
  few_ulps(s)`, s = max(|c|, |V|, |carrier origin|) in coordinate scale.
  At unit scale that is about 1.8e-15. In the 100-units-out pose few_ulps
  of 1 would refuse (a residual of about 1e-14), so the scale is |V|, not 1.

### Callers whose behaviour changes (at `11e9d78`)
- `sign_on` `Zero::Point` (`injective.rs:18400-18411`): shared by every
  plane through a vertex. EMBEDCHART owns this unit.
- `first_order`'s `at_vertex` (`injective.rs:19142`) drops
  `on_both_carriers`, and `on_both_carriers` (`:19470`) is retired, with
  its unit row `a_shared_vertex_is_decided_on_a_carrier_only_as_a_rounding`
  (`:27932`) rewritten as the crossing row below. EMBEDCHART.
- The one-shared-vertex arm (`:19225`) and `notch_apart` (`:19348`) gain
  the value reading. That **subsumes**
  `work/embedsmooth/the-vertex-arms-read-a-corner-at-v-by-membership-where-v-is-off-a-carrier.md`
  (EMBEDSMOOTH). Close it with this unit, or let EMBEDSMOOTH land the same
  `sign_on` change. One change, not two.
- `pieces_parted`'s planes through a shared edge list its ends, so a
  `Zero::Point` at an edge's end is read by value too. Measure the census:
  the change only adds certificates, at ε.
- The module docs' "A separator concedes once more" paragraph is
  rewritten to cover any vertex, not only a conic's end. E removes one
  reader of `few_ulps` (EMBED's P3 row: one fewer scale). R adds one.

### Rows
- The keel `a_fate_corner_inside_an_edge_of_its_faces_division_builds`,
  turned about z, builds on the gate merge (E and R). The row says it
  builds without the decision, and E reads 8.8e-17 as Zero just as
  membership did.
- `the_door_refuses_the_bodies_whose_faces_meet_off_the_shared_edge`:
  - E flips it to `…_certify_as_conceded_within_ε`, pinned `Embedded`.
  - Add the same three at `d = ±1.5e-9` and `±3e-9`, which must not
    certify: refused, or shown to cross.
  - R keeps it as is.
- **A crossing negative at the conceded scale** (a unit row, on the
  `straight_at_vertex_1` fixtures). The partner's corner is stored k·η off
  the plane on the crossing side, with η = ε under E or few_ulps(|V|) under
  R:
  - at k = 0.5 it parts;
  - at k = 2 it does not;
  - with a partner that really crosses 2η deep beside V, it never parts.
  - Repeat it 100 units out.
- **An in-plane offset row:** an edge whose line at V's parameter lands
  0.5·ε in the plane off V's stored point, and a partner meeting there. Red
  under today's membership reading.
- **Mutants**, each red on the rows above:
  - membership restored (the in-plane row);
  - the bound dropped, so any finite value reads zero (the k = 2 row);
  - under R, few_ulps of 1 for few_ulps of |V| (the 100-out row);
  - `on_both_carriers` kept (the keel).

### Cost
M under either E or R: a small code change, then the census, the sweep
pin and the module-doc concession paragraph. F is C.

### Confidence
- That E is DESIGN's letter: sure.
- That E is what Ev intends: likely.
- The keel building under E: likely (not run: it needs the gate merge).
- The in-plane gap: likely, unwitnessed.
- The measured 9.99999997e-10: sure.
