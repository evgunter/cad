# EMBEDCORNER: second-order-arm (implementer brief)

**Branch:** `embedcorner/second-order-arm`.
- It stacks on `origin/embedcorner/tied-vertex` (PR 8097, approved, landing soon).
- Open your PR with base `embedcorner/tied-vertex`.
- Merge it, never rebase, as it moves.
- Retarget to main once 8097 lands.

**Common terms:** `briefs/wave2-common.md` is binding, except its base clause, which this
brief supersedes.

**Review tier: dual (two Opus).** This is a new local certificate, E7's third. A wrong
certificate here certifies a self-intersection.

**Units, built as ONE arm** (Ev on PR 8059: "read at second order by one arm"):
- `work/embedcorner/a-tangent-contact-of-two-boundary-edges-at-a-vertex-is-read-at-no-depth.md`
  (P0, H), the vertex half. Read it whole, especially "Decided" and "How to build the arm".
- `work/embedsmooth/the-second-order-arm-certifies-a-declared-wedge-0-edge.md`, the edge half.
  It is EMBEDSMOOTH's row, and EMBEDCORNER builds it by agreement on 8059.
  - Leave a dated note on `work/embedsmooth/log.md` in your PR.
  - Close that row in your PR only if the edge half is fully built. Otherwise update it in
    place with what remains.
  - Its census (about 54 bodies, 35 cylinder/cylinder at the at-rest gate) is your witness
    list for the edge half.

**Read first:**
- DESIGN.md's `[topology.tiers]` tied-vertex sentence and the second-order sentence.
- ERROR-DESIGN E7's local certificates.
- The spike, `measure/second-order-spike.md` on `origin/embedcorner/second-order-spike`
  (`d05bbd1aea`). It is your design input.

**The reading the spike measured:** the per-cell enclosure of κ_rel, levered at **tier 3's
kept run**. The contact holds where ½·κ_rel·run² > K·ε, with the curvatures decided apart.
- The run, the sides, the parting direction and the in-band refusal come from
  `Geometric::facts().ties(v)`, the `TiedVertex` fact PR 8097 keeps.
- For the edge half, the fact is the declared wedge-0/2π edge's class.

**The spike's five pitfalls are binding.** Each refuses valid bodies:
1. Do not lever at the cell's run.
2. Do not enclose the hull of an edge's parameters in the cell. Enclose the piece that leaves
   the vertex.
3. Do not refuse on an unbounded enclosure. Split instead.
4. Do not read in-band from a cell's lower bound. The in-band refusal comes from tier 3's fact.
5. Do not choose the parting direction from the edges. It is tier 3's fact.

**Known gap in the fact (PR 8097's delta review).** A horn's kept `kappa_rel` holds only its
in-plane part. Where the pair is also a second face's corner at an angle, the out-of-plane
part of the parting is dropped. 8097's lane either keeps the full vector or files a row
naming the case; read what it did. Your arm must not certify on the in-plane part where the
out-of-plane part could close the gap. Refuse there, typed, if it is not read.

**Sibling lane, live:** `embedcorner/tied-interim`, also stacked on tied-vertex.
- It makes a cell holding a decided tie refuse at once with
  `Uncertified { shared: Vertex(v), arm: SecondOrder }`, instead of walking to depth 40.
- Your arm replaces that refusal with a reading wherever the contact is decided. The
  refusal stays only where the curvatures are not decided apart.
- Whichever of you lands second merges the other. Keep the refusal's shape identical so the
  merge is mechanical.

**Also read** `a-germs-second-order-sign-is-spelled-twice` (P2), as extended by 8097: four
policies over `tied_germ_turn`'s Zero/Singular. Do not add a fifth. If your arm needs the
sign, read it through one home, and close or narrow that row if you make the home.

**Witnesses:**
- the spike's 301 contacts on 32 bodies: VS (a plane tangent to a hole), VC (horns, lenses)
  and ES (End edges, NURBS, a chart pole);
- the parent row's Evidence;
- EMBEDSMOOTH's kiss row, `a_declared_wedge_0_kiss_refuses_naming_the_second_order_arm`. It
  should flip to `Holds`; flip its pin.
- `a-plane-cell-holding-an-arc-and-a-line-across-a-thin-face-reads-local`, which is parked on
  this row. Say whether it now reads.

**Measure.** Run every witness through the census door before and after, and the tour walk.
List what moved. Everything should move from refused to `Embedded` on valid bodies, and
nothing should move from `Crosses`. Build a near miss for each witness shape (curvatures one
band apart, both ways). The arm must refuse or certify by the true sign.

**Guards to pin, each with a mutant and a red row:**
- the sign decided apart;
- the K·ε comparison, strict;
- the run taken from the fact, not the cell;
- the parting direction taken from the fact;
- the piece leaving the vertex, not the hull;
- split, not refuse, on an unbounded enclosure;
- each one-ulp side of the comparison.

**Main's known reds** are not yours; show each on main.
- the cone-legs row;
- `recourse_roster`, which stops first on `containment_test_gap`;
- `offer_rows`;
- `square_search`, which is intermittent;
- `geom-core flagged_census`, which runs only if you touch `geom-core`.

**If a genuine design question surfaces** (two defensible answers that change what is
certified), finish what is unambiguous and report it. Do not decide it.
