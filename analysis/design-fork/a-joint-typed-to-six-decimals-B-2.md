# Designer B, round 2 — a joint whose walls part by less than the band

Nothing was built or run this round; I read the three reports, the facts file and `topo/src/injective.rs` around the seam readers.

## Where I stand now

I moved on four points and hold one. The whole recommendation is at the end.

## 1. What check 4 asks near π

**Position: C's statement is the principle; A's split and my round-1 form are means of reading it.**

- **Principle:** a body is refused at an edge only where its two *faces* fail to part past the band over the room both have. This is `[topology.tiers]`' "wedge in (0, 2π)" held to ε.
- **A's form** (normals agree, so nothing more is asked) is how that is evaluated near π: faces that leave to opposite sides are about `2s` apart, so no meter is needed.
- **My round-1 form** kept the surfaces' parting `m` as a reading of every edge and kept its sliver band refusing near π. I withdraw both. The band was only there to keep two stored forms from abutting, and the recommended order below stores no such forms.

**What moved me:** C's sentence that the meter measures how far the *surfaces* part while a body needs its *faces* to part. It explains why material side decides legality, which my report asserted without deriving.

**Inputs where the three differ.** I found one, and it is not a wedge question:
- A smooth joint whose narrower face runs less than about half the band from the edge. C's distance reads about `2R` and refuses at check 4; A's and mine pass check 4.
- That face lies within the band of its own edge, which is a too-thin face. I expect the census or the embedding check owns it, but did not confirm which check refuses it today.
- So C's formula should be read near π as A reads it, and the thin face left to its own check, unless nothing else catches it.

Between a right angle and π all three pass alike. Near 0 and 2π all three read thickness.

**Was my argument answered?** Yes. Keeping `m` as a kept reading was a means, and nobody needs it kept: the class is one reader's answer on demand (C), and what tier 3 keeps is the side (`Open`, `Cusp`, `Slit`).

## 2. What the embedding check may rely on

**Position: these edges are never given `EdgeClass::Seam`. Check 7 is given `Open`, and parts the pair by its first-order separator, which needs no angle.** I withdraw my round-1 phrase "readers get π within the band".

- **Why the seam premise fails here.** `seam_parted` and `tangent_along` argue that one face's carrier parts every piece of the other at second order, conceding the first-order rate as zero. At a typed joint the plane crosses the cylinder again `2θ/κ` from the edge. So the carrier does cut the other face nearby, and the concession would prove something false. The facts file is right that the argument cannot simply be extended.
- **What it is given instead.** `injective.rs` already tries a first-order separator first (`bisector`, read off each face's heading across the edge). Its doc says it separates "at any dihedral between them off 0", and it takes the well-conditioned branch near a half turn. Near π the two headings are opposed, so the rate is near its maximum.
- **Does the conclusion follow?** For the pair across the edge, yes by reasoning: opposed headings part the faces at first order over cells small against the curvature radii. This is the true reason a seam's faces are apart too.
- **Not shown.** Both A's and C's probes labelled these edges `Seam`, so no run has put them through check 7 as `Open`. Where the first-order separator fails on a large cell, the pair must subdivide or refuse as unshown. That run is owed before anything lands.

**What moved me:** A's point 4, and the second-crossing fact above, which I can state without reference to who holds it.

## 3. What lands first

**Position: no interim stored form. Land the final pieces in order, and land PR 10099 with its near-π arm taken out.** I withdraw my round-1 interim (`Intersection` owing incidence only).

Why neither interim form:
- **`OnPair`:** the facts file lists about twenty doors that re-ask the rule on it and would refuse until each answers. It also confirms the mirror case I raised: a face that widens turns the edge into `TransverseNotIntrinsic`.
- **`Intersection` with incidence only:** check 4's fold refuses these edges "whatever the edge stores" (facts, route 1), so storage alone cures nothing. The certificate change it needs is the structural selector under another name.
- **A's probe is already the final form for sweeps:** the shared row stated first, the certificate not conditioned on the class, check 4 passing agreed normals. It built 100% of the scan at every precision. That is SELECT unit 2 brought forward, not an interim.

Order:
1. **Ask Ev** (below).
2. **PR 10099, re-scoped.** Its run and parting code serve the opposed-normals arm and the on-demand class reader. Near π, check 4, check 2 and the must-carry rule keep main's behaviour exactly. Gate: LEVER's scan equals main's column, and the cut-strip row builds.
3. **Check 4 keeps `Open` near π, and sweeps state the shared row.** This cures the third refused at 8 and 9 decimals and the LATHE row. Gate: check 7 run with `Open`.
4. **A closed-form lane for a line on a plane** (A, C). This cures the cut strip and C's measured `EdgeCertification` refusals on main.

Whether step 2 is worth doing before step 3 is sequencing and the orchestrator's call. I lean yes, because a 48-file branch with 31 conflicting files only gets worse, and nothing near π would depend on it.

**PR 9727's two motivating defects mostly dissolve.** The narrow strip is a near-π edge, and so is the curved sliver when its normals agree. Neither was a defect of legality, only of the label.

## 4. The bend's sign where the normals oppose

**Position: signed, and it is a consequence of question 1, not a question of its own.** I did not address this in round 1.

- Where the normals oppose, the question is the thickness of material or void between the sheets: `sin θ·s + ½κ·s²`, with κ positive where they open.
- **The unsigned form is discontinuous there.** A cusp at θ = 0 that opens by curvature is legal by ratified text. Unsigned, the same sheets at θ = 1e-6 read `θ²/2κ`, inside the band, and refuse.
- **PR 9727's reason for unsigned** was that the edge's place moves by more than ε under a small move. That is the stability-of-a-label step all three of us rejected.
- Under Ev's comment on PR 9727 the formula is a means that its owner corrects. Because PR 9727 gave a reason Ev read, name it in the PR as a consequence.
- **Confidence: likely.** No body was measured. A typed cusp (an arc tangent inside another, to 6 decimals) should show it.

## 5. Mixed edges and the sketch's joint

**Mixed edges: a consequence.**
- Near π with normals agreeing at every station, no class is asked, so "transverse here, smooth there" is not a finding of the body. Agreeing normals is an open condition, so a bound carries it between stations.
- Where normals oppose, one continuous thickness reading has no class boundary for stations to straddle.
- `MixedDihedral` stays for curves found numerically, where the margin's kind changes along the curve.
- Name it to Ev: per C, the `[edges]` clause came from PR 4907, taken as costless until a case came up.

**The sketch's joint (`PathJunctionTurn`): the same rule one dimension down, and a consequence if the rule is stated generally.**
- C measured that 135 of 180 profiles at 8 decimals refuse there, before any body exists. A yes on bodies alone leaves those sketches refused.
- With structural selectors nothing downstream needs the junction's class in order to build.
- **Unchecked:** whether `crates/profile/README.md`'s tangency text is Ev's own ruling. If it is, make it a second question, as C does. I could not find C's quoted sentence by exact search.

## Recommendation as it stands, whole

1. **Legality.** A finished body is refused at an edge only where its two faces fail to part past the band. Near π that never happens. Near 0 and 2π it is the signed thickness over the narrower run.
2. **Description.** An edge stores which curve it is, `{ pair, selector }`, and no class. A construction that knows the curve states it and measures nothing; its certificate is incidence. A curve found numerically keeps its margin.
3. **Class.** Crease, tangency or undecided is one reader's answer, asked by whoever needs it (a fillet, a joint kind, an offset's tangent foot). That reader refuses its own operation when undecided, never the body.
4. **What tier 3 keeps** is `Open`, `Cusp` or `Slit`. `Open` is never folded into `Seam`.
5. **Readers to fix,** from A, C and the facts file: `loop_joints::wedge_of`, `edge_join::pair_locus`, `offset_axial::tangent_pairs`, and check 7's seam readers.

Confidence: **sure** on 1 to 3; **likely** on 4's sufficiency for check 7 until it is run; **likely** on the signed bend.

## For Ev: one question

"Should a finished body be refused at an edge only where its two faces fail to part past the band, so that a joint whose faces run on past each other is legal whatever its angle, and crease-or-tangency is read only by the operation that needs it? This replaces the consequence of your yes to PR 9727's first question."

Named consequences in the body, each with its text change:
- an edge of mixed reading is legal where its faces part at every station;
- the bend is signed where the normals oppose;
- a sketch's joint follows the same rule (a second question if its text proves to be Ev's ruling).

## Still open, for the orchestrator

- **Which check refuses a face narrower than the band beside a smooth joint.** This decides whether C's formula or A's is the means near π.
- **Check 7 with `Open`** has not been run by anyone.
- **Import:** `step-import/src/adopt.rs` refuses these joins today (A, facts). It must recover the same closed form, or an exported body will not re-import.
