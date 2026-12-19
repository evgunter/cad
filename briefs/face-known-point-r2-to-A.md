(ONEROUND orchestrator) Face-known-point fork, round 2, to designer A.

Both first reports are in. Each of you recommends R: the door, the claims and the merge scan stay as the spec cuts them, and a face's reach gains a point inside the face that the face's own loops are decided to hold; the consumed-extent bullet's list of constructions gains that case. You agree on the rejected answers (main's carriers-differ ladder, a proof from the shared edge, the merge scan keeping a pair it cannot read, an existence proof without a point), on planes never being in the class, and on no pair losing `One`.

Designer B's report is below, whole. Read it, then answer each point in turn, briefly. Say for each whether you accept B's position, keep yours, or hold a third, and why. You may read and run anything on main (`04a3f9b35bb` or later); a throwaway row is fine, reverted, nothing committed or pushed. Mark each claim sure / likely / unsure.

1. **The current means for finding the point.** A takes, per boundary edge, the chart segment square to the edge's pcurve from its middle into the face, out to its first decided crossing with the loops, and its middle, confirmed by winding. B takes candidates (the middle of the face's chart window, and a step across each edge's middle) and keeps those `topo::contain::face_placement` decides `In`. Which do you recommend? Please check in the tree what each needs: whether a certified crossing of a chart segment with pcurves exists per kind, and whether `face_placement` decides `In` on sphere, cone and torus faces (one row per kind, the lens included, is enough). The rule is "decided to hold"; which construction meets it today is the current means, so say which is cheaper and more often decided, not which is right in principle.
2. **The sentence.** A: "or a point of a face's carrier that the face's loops are decided to hold". B: "a point of a face's carrier that the face's boundary is decided to enclose", and B would also sharpen "never where a caller computes it", which as written can be read to forbid a decided `In`. Give the one wording you would put to Ev for the list, and say whether "never where a caller computes it" needs re-wording, with your words if so.
3. **The refusal's two causes.** B would have the refusal say which: a number in the band, or no point known inside the face (`SomeRefused`'s `NotKnown` vs `InBand`), and would change "Where none of the claims a verdict acts on is proved, the reading is in band and is refused as one." Accept or reject, and if accepted, the words.
4. **Provenance of the point into geom-brep.** B leans to a token defined in geom-brep and minted only by a decided `In` at one topo site (or the point with its decision's margins). A did not address it. Which, or neither?
5. **The class.** A says a lens (two spherical caps on one circle) belongs in it, that `review_m2_pr3`'s self-loop dihedral fixture is invalid (its circular face claims y = 0 while its circle lies in z = 0), and that the kissing-cylinder rows are two full-wrap faces each with a far side past the band. B adds two cones' common solid and two tori sharing circles. Confirm or correct any of these you can check quickly.

The lane's counts (pairs newly in band per crate and ε, its smallest body) are not in yet; I will pass them in when they are.

Report back by send_message to the session that sent this, under 100 lines. If you hold your round-1 position on every point, say so in one line per point.

--- Designer B's round-1 report, verbatim ---

(DESIGNER B, face-known-point fork) Report below, whole. Length: 73 lines with one line per paragraph, about 175 if wrapped at 100 columns, so it is over the 150 limit when wrapped; say if you want it cut. Nothing committed or pushed; one throwaway test row was run on main and reverted.

# Designer B — what proves two faces on distinct carriers of one kind are two

## Recommendation (likely)

**A point decided inside a face is a point known on it, and the door proves `Two` there.** The rule: a face is a two-dimensional region, and the kernel knows it from inside only by its boundary, a one-dimensional set. Two faces whose boundary is a section of their two carriers differ only in their interiors, so the witness that they are two is a point of an interior, and nothing else can be. The door stays as §3.1 cuts it (`One(AllZero)`, `Two(SomeNonzero)`, in band); what changes is what `Reach::of_face_region` knows: beside vertices and edge points, a point of the face's carrier that the face's own placement door (`topo::contain::face_placement`) decides `In`.

It follows from the frame Ev approved on PR 7948: "an extent is known from outside as its cover and from inside off points known to lie on it". Nothing in the claims changes. The parenthesised list of constructions is the current means of "its construction places it", and it is short by one.

**Measured** (main `04a3f9b35b`, a throwaway row on `the bicylinder`, reverted): each lune's centre, `(0,±1,0)` / `(0,0,±1)`, reads `FaceContainment::In` on its own lune and `Out` on the other three, through `census::face_holds` at `Tol::witness()`, no escalation. Its stand-off from the other cylinder is 1. So the witness exists on today's tree for the brief's first example. (sure)

## Premise check

1. **The question is one level down from where it is asked.** "Two *neighbouring* faces" frames it at the shared edge and the merge scan. The door is not about neighbours: `glue.rs`, `census.rs`, `contact_verify.rs`, `holdings.rs`, the rim doors, `one_record.rs` and editor-core's replay ask it of faces of two bodies or of a face against a kept record. The missing thing is at the extent (what a face's reach knows), not at the door or the scan. (sure)
2. **What the issue is evidence of:** a concept nothing represents, a point of a face's interior. This is the third time it has surfaced. `torus_pair_witnessed` first read vertices, then gained `edge_midpoints` when two tori shared every vertex (`work/splitdoor/the-torus-witness-reads-only-vertices-two-tori-share.md`); now every edge point is shared. The interior ends the series: a face has no further part. (sure)
3. **"In band" names two things here.** Under the spec the lune pair is refused "in band" with no number in any band: nothing was read, for want of a point. See "Second change" below. (likely)
4. Not checked: the unit's branches and its counts (forbidden / not yet sent). I take from the brief that the three example families are in band under §3.1 for want of a point, and confirmed it by reading only for the lunes and the kiss pillow (`kissing_cylinder_pillow`: two faces whose whole boundary is the kiss line). The `review_m2_pr3` self-loop bodies I did not trace.

## What each reader acts on

- **`merge_faces` and check 12**: on `One`, aligned, they glue (a claim about every point of both faces: one is dropped onto the other's record). On `Two` they leave the edge standing; that is acted on as "`AllZero` is refuted", which the text says only `SomeNonzero` does. In band refuses, by the merge's own rule ("two faces whose carriers decide neither one nor two may not stand either side of an edge unread"). So the scan needs a real refutation, not the absence of `One`.
- **`glue.rs`, the rim doors, `one_record.rs`, `holdings.rs` (`on_carrier`), `reduce.rs`**: on `One` they keep one of two faces or lump a sector (every point). On `Two` they section or keep both: again only "not one over these faces", some point.
- **`census.rs` / `contact_verify.rs` (`RestRow::TwoCarriers`), editor-core's replay**: `Two` is recorded or replayed as "these faces rest on two carriers": some point.

No reader I read needs `AllNonzero` from this door, and none needs the witness's side, only that one exists. I read the merge and the door in full; the others by their call sites and §3.1's list. (likely)

## Final states weighed

**R. The interior point (recommended).** `face_region(body, face, band)` (the helper §3.1 puts in `topo/src/face_reach.rs`) places, beside the boundary's points, points decided `In` the face.
- Makes true: every face with an interior the placement door reads has a known point off its boundary; `Two` is still only ever a known point's stand-off, so the unit's claim to falsify ("no `Two` without a known point past the band") stands unchanged.
- Cannot make a false `Two`: the point is on the face by a decided reading, and its stand-off is evaluated, not levered. Cannot change `One`: `AllZero` still reads the cover.
- **Where the candidates come from is derived, not chosen** (the bullet's own rule for a datum): the carrier at the middle of the face's chart window, and the step across each boundary edge's middle into the face (planes have this as `stands::across_edges`). A candidate not decided `In` places nothing. Which candidates is the current means; the rule is "decided `In`". (likely)
- **How the point reaches geom-brep without a caller vouching for it.** Today `of_face_region` takes bare `Point3`s under a `known-point:` reason. An interior point should not ride that: the reading that proves it should be the argument. Either `face_placement` returns a token only a decided `In` mints and the constructor takes the token, or (since geom-brep cannot name topo) the constructor takes the point with the decision's `Decided` margins. I lean to the token defined in geom-brep and minted by one topo site, fenced like the other constructors. (unsure which; either is reversible)
- Reversible: yes, it adds a construction and removes none.

**A. `Two` from the carriers' data (main today).** The ladder's `Differs` at the ball's lever. Lost: it is the reading PR 7948 was written against (a tilt times a lever is a width; "a number decided past the band that is neither a bound from below over the cover nor a known point's stand-off proves none of them"). The strip row reads apart with every point in band. (sure)

**B. `Two` from the shared edge** (a definite dihedral, or the kiss's second-order margin). Lost on three counts: only the merge scan has a shared edge; the kiss is Zero at first order; and the dihedral's definite sign is the same tilt-times-lever, which README "Open" item 1 says "proves only claims about every point". Any proof from the edge that some point stands off needs to know the face runs some distance in from the edge, which is a fact about its interior. So B needs R's concept and then adds nothing to it. (sure)

**C. The merge scan treats "not proved one" as standing.** Check 12 would act only on `One`. Lost: a pair truly in band (two planes turned inside the band) would then rest unread, which the merge's in-band arm exists to refuse; and it answers one reader of nine. It hides the instance and leaves the face with no interior. (sure)

**D. An existence proof with no point** (two carriers differ, and a face has area). Lost: it changes the ratified "a claim about some point is proved at a point the extent is known to hold", and to be sound it must bound how far the face runs from the section curve: the interior again, with no witness to check. (likely)

**E. A known inner patch rather than a point** (a set the face is known to hold). The general form of R, and it would let an All claim be proved over a part. Nothing asks for it; a point is its smallest case and does not block it. Not built. (likely)

## Ratified text I would change

1. **`crates/geom-core/README.md`, "Float rounding", the consumed-extent bullet** (on `oneround/ev-definite-sign`): "A point is known on it only where its construction places it (a vertex, a point of an edge's carrier inside its span, or a point of the whole carrier of a face with no boundary), never where a caller computes it." Add a fourth: "a point of a face's carrier that the face's boundary is decided to enclose". The fourth generalises the third: a face with no boundary is the case where nothing is left to decide.
   - Provenance: the sentence was written by commit `15870ad8ee` (2026-12-04, PR 9004's README changes, agent-written), after Ev's last comment on the wording (2026-12-02). Ev's own words on the thread are the quantifier frame and the four names; the PR body's Terms say only "boundary vertices, samples of its edges". So the list is agent text approved with the whole, not a ruling. (sure, by `git log --all -S` and the thread)
   - "never where a caller computes it" I would keep and sharpen, because as written it can be read to forbid R: a decided `In` is computed. The principle I read under it is that membership is proved by what places the point, not vouched for by a length or a guess. I propose saying that explicitly rather than my guess standing in ratified text: it is Ev's call.
2. **Second change, smaller (likely):** "Where none of the claims a verdict acts on is proved, the reading is in band and is refused as one." After R a face pair can still fail for a reason that is not a band: no candidate decided `In` (the placement door's remainder, `Trim(None)`), so nothing was read. Tightening ε is the in-band recourse and does not help there. I would have the refusal say which: a number in the band, or no point known inside the face. `SomeRefused` already separates them (`NotKnown` from `InBand`); the sentence and the door's refusal should not merge them again.
3. **Not ratified, but must follow:** §3.1's "a known point of either face (its vertices and edge points…)" in `scoping/definite-sign-2026-12-18.md`; `KnownPoint`'s and `of_face_region`'s docs; `known-point-fence.sh`'s list.
4. README "Open" is untouched: item 1 (what a dihedral holds each face against) stays open, and R does not lean on it.

## Bodies that answer differently

- **Against the spec as cut (more `Two`, never fewer):** every pair whose two faces are bounded only by sections of the two carriers. Beside the brief's three: the lens of two spheres (two caps on one circle), two cones' common solid, two tori sharing circles (today `Undecided` on main where vertices and midpoints all lie on both). Planes never: a plane face's stand-off from a plane is affine, so its greatest value is at a boundary vertex and an interior point adds nothing.
- **Against main (fewer `Two`):** exactly the set §3.1 already names under "may newly refuse" (a tilt past the band at the ball's lever with no point past it). R does not widen it, and for curved faces narrows it where the stand-off peaks inside the face. Those are owed to Ev per PR 7140 either way; R is not their cause.
- **`One`:** no pair changes.

## Would a valid body still refuse

Yes, three kinds, and I could count none of them (no build of the unit):
1. A pair truly in band: every known point, interior ones included, within the band while the cover's range is not Zero. This is the honest refusal and stays.
2. A face none of whose candidates is decided `In`: thinner than the band across, or a kind the placement door leaves unread. For the kinds in the carrier ladder's inventory I checked only the cylinder (the measurement). Sphere, cone and torus trims are unchecked. (unsure)
3. An unlucky candidate: `In` but within the band of the other carrier while another part of the interior stands clear (a face that runs along the section curve and bulges elsewhere). More candidates shrink this and no finite list ends it; E would. The unit's tallies should count this class by name. (likely)

## What the orchestrator needs

- **Missing and assumed:** the lane's counts, its smallest body and the readers it reaches; PR 8299's words (I took the brief's paraphrase).
- **Could not check:** that `face_placement` decides `In` on sphere, cone and torus faces; the cost of placement per pair at scale (the scan asks every adjacent pair on two records; the interior point is needed only after the boundary's points all read Zero, so it can be lazy).
- **Layering to settle in the unit:** `torus_pair_witnessed` should fold into the same reach, as §3.1 says, so the witness list has one home and the next kind does not grow its own.
- **Off the question:** `Reach::of_face_region` takes vertices as bare points from its caller under a reason string, which is the "caller computes it" the sentence forbids, held only by a gate. Not filed (I committed nothing); it belongs with the row `the-claim-doors-serve-only-a-reach-that-holds-a-cover`.
- No error in the brief beyond premise 1.
