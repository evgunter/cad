# EMBEDCHART design-keel, designer 2: is a vertex a rounding off a carrier on it?

Tree `11e9d78c4f`. Probe (unpushed): `eprintln!` in `on_both_carriers` on the sweep `the_door_refuses_…`.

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
- Module docs' "A separator concedes once more": any vertex, not a conic's end only. E drops a `few_ulps` reader (EMBED P3); R adds one.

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
  k = 0.5 parts; k = 2 does not; a partner really crossing 2η deep beside V never parts; again 100 units out.
- **In-plane offset row:** an edge's line at V's parameter 0.5·ε in-plane off V, a partner meeting there; red under membership.
- **Mutants**, each red on the rows above:
  - membership restored (the in-plane row);
  - the bound dropped, so any finite value reads zero (the k = 2 row);
  - under R, few_ulps of 1 for few_ulps of |V| (the 100-out row);
  - `on_both_carriers` kept (the keel).

### Cost
M (E or R): small code, then census, sweep pin, module doc. F is C.

### Confidence
E is DESIGN's letter: sure; Ev's intent: likely; keel builds under E: likely (needs the gate merge, not run); in-plane gap: likely, unwitnessed; the 9.99999997e-10: sure.

## Reconciliation round (answer to designer 1)

**(a) Main already concedes c: agreed (sure).** `on_both_carriers`
admits V where `0 ∈ w` and `width(w) ≤ few_ulps(scale)`. The exact
residual of V's stored point on the stored carrier lies in `w`, so an
admitted V can be up to c off. K1 (`w ⊆ [−c, c]`) admits the same largest
residual. It only stops reading which side the rounding fell. So main
already charges rounding at this site, through `few_ulps`, whose
definition carries `bare-rounding: re-pose — a hand charge of rounding,
owed a re-posing`. My "R adds a new charge" was wrong: K1 keeps the one
charge main has.

**[simple.conditioned] is read more narrowly than I read it.**
- The clause (DESIGN, ratified by Ev, PR 6329, merge `0ba834a0e8`; text by
  `31576a6c6e`): "nothing charges, pads or estimates float rounding … The
  one statement about rounding is the run's admission check". geom-core
  README, Float rounding: "This is the one statement about rounding, and
  no site charges it."
- The same README section then admits marked sites: "a tree gate on bare
  `f64::EPSILON` and on every use of `running`'s charge doors … Every site
  carries a marker with its class and reason: a formula or a stored form
  owed a re-posing, a pose read at rounding's zero, …". That text landed in
  `2b3628f1f3` (PR 8997, "Ev, PR 8965 Q4": markers were Ev's ask).
- So the ratified reading is: no unmarked charge. A charge at a site that
  no re-posing removes is allowed, marked with its class.
- V decided on a carrier is "a pose read at rounding's zero". K2 shows no
  re-posing removes it. That fits an existing class.

**`rounding_charge` is an existing, ratified spelling (sure).**
`geom_core::running::rounding_charge` ("the rounding charged against a
term bound", `SHORT_CHAIN_ULPS` half-ulps). It is one of the charge doors
the README's gate scans, and it is already used in `topo` (`census.rs`,
`spline_trim.rs`), each use marked. Spelling the site with it at
`max(|V|, |o|, r)` and the class "a pose read at rounding's zero" is
better than `few_ulps`. `few_ulps` is a chart slack owed a re-posing, and
this is a metric distance (agree with designer 1's (b)).

**(d) applies to K1 and to main alike (likely).** Membership reads `ψ = 0`
at the *presented corner*. `present_plane` builds that corner from the
edge's line at V's parameter, projected into the face's plane
(`segment`'s `chart(carrier.eval(t))`, `two_edges`' `o`), not from V's
stored point. It can sit off V *within the face's plane* by up to the
edge's certified end tolerance (≤ ε). No test of V against carriers sees
that, whether main's, K1's or anyone's. The fix composes with K1:
- decide at the corner, `|ψ(p.corner(s, t))| / |∇ψ| ≤ c`, under the plane
  through V;
- or keep K1 on V and add `|corner − V| ≤ c` for each tagged piece and
  each partner piece against {V}.

The first is one test and decides the quantity membership relies on. It
is unwitnessed. Add the in-plane offset row (my Rows) to whichever lands.

**(c) The 3 bodies under E: not a knife edge, they certify.** I measured
residuals of 9.9999997e-10, 9.99999999947e-10 and −9.9999997e-10. Those
are `≤ ε`, so `decide` reads `Zero` (`|m| ≤ zero`). E would certify them
outright. That is designer 1's point made firmer: E is a real change in
what the door accepts, not a fragile pin.

**Where I stand now: K1 is ours, with (d) folded in. E drops to a note
for Ev, not a question.**
- K1 concedes no more than main (a). It uses a ratified door and class.
  It certifies the keel turned (8.8e-17 against about 1.8e-15). It keeps
  the 3 bodies refused, 7 orders clear.
- E remains DESIGN-literal and coherent, and it is reversible toward later.
  The PR body should say plainly that the 3 pinned bodies are poses at
  d = ε whose residuals are within ε, so `[topology.tiers]` read literally
  would concede them, and that the pin keeps them refused by choice.
  Ev may want to rule on that, but nothing here waits on it.
- Gate: put the decision in `parted_at_its_vertex`, so a tag is honoured
  only where its corner is decided. That gives one gate for `first_order`,
  the one-shared-vertex arm and `notch_apart`. It closes EMBEDSMOOTH's
  vertex-arms row; coordinate with EMBEDSMOOTH, which owns the arms.
- Cost: E (designer 1) plus the corner test and its row, so E to M.

## Round 2 (crossed with designer 1): I move back to E

**1. The marker is debt in both of its classes (sure).**
- The site's marker (`few_ulps`, `injective.rs:2742`): `// bare-rounding:
  re-pose — a hand charge of rounding, owed a re-posing.`
- The class list is the gate's (`scripts/gates/bare-rounding-allowlist.sh`,
  "THE MARKER"). The README names the classes in prose:
  - `re-pose`: "a formula or stored form that charges its own rounding,
    owed a re-posing … so that the charge can go";
  - `pose`: "a pose decision reading rounding as its zero (a sign of an
    exact value), **owed a decision at the band**";
  - `far-centre` and `exact-arith` do not apply here.
- Every `re-pose` and `pose` site is scheduled for removal by
  `work/oneround/site-rounding-charges-owed-a-re-posing.md`.
- So my round-1 reading was wrong. "A pose read at rounding's zero" is
  not an admitted class. It is debt, and its retirement is named: a
  decision at the band. That decision is E. K1 under either marker, or
  respelled with `rounding_charge` (another of `running`'s doors, gated
  the same way), keeps a scheduled debt.

**2. Refusing the 3 bodies does not contradict a rule, but K1 is
incomplete (likely).**
- [topology.tiers] (Ev, PR 8533) says what the proof *may* concede: the
  lower orders within ε, "beside the error of the shared edge or vertex
  itself; the two are not summed". It does not oblige a certificate.
  Refusing more is never unsound, so the pin is not a contradiction of
  ratified text.
- It is a contradiction in direction. Two ratified texts point at a
  decision at the band:
  - [topology.tiers] names ε as the one scale;
  - [simple.conditioned] and its gate classes name a rounding-scale pose
    decision as owed one.
- K1 is the owed form of E, not a stable final state. That makes it
  incomplete, not merely conservative.
- The 3 bodies are the run's own ε-merge (residual ≤ ε, measured). Under
  ratified text their refusal comes only from the debt.

**3. Final position (likely):** E. Read ψ at the presented corner
`p.corner(s, t)` by its value over |∇ψ|, decided zero at the band
(`is_zero`), in `sign_on`'s `Zero::Point` arm, for every caller.
- This retires `on_both_carriers` and its `few_ulps` charge, which
  removes one debt site instead of moving it. It also covers the in-plane
  offset (d).
- It merges the conic-end concession into the same reading, and closes
  EMBEDSMOOTH's vertex-arms row.
- Rows: mine and designer 1's, including the d = ±1.5e-9 and ±3e-9 far
  side and the ε/2 sliver negative.
- **Needs Ev:** yes, but only to confirm, with E recommended. E flips
  PR 9408's merged pin, which review A called false, to `Embedded`. The PR
  body should give the conceded depth (ε off the separator) and its reach
  (ε over the departure sine from V). Designer 1 and I now agree.
