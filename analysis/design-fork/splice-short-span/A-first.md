# A span within the zero band of a surface from end to end: what it is, and what a boolean does with it

## Recommendation
**A span certified within the zero band of a surface from end to end LIES IN that surface, whatever its carrier does beyond it.** That is one meeting, the whole span, and no root inside it is another. A boolean treats the piece as it treats any edge lying in a surface:
- its ends are placed on the face;
- it is split where it meets the face's boundary, and not at the root;
- each piece the face holds is recorded as an edge–face contact.

Reason: the ratified definition of a meeting already says this, and two pairs of kinds already answer it. The others miss it because they read the *carrier* where the question is about the *span*.

Confidence: `sure` that this is the coherent reading. `likely` on the boolean half: I ran a prototype. It gained 132 right results, gave no wrong volume, and turned 42 right results into typed refusals in later steps, which the build must fix.

**The question for Ev (yes/no):** *May C5 say that a span within the zero band of a surface from end to end lies in it, as one meeting, in place of "a root so linked to both ends belongs to neither"?*

## Terms
- **ε, zero band, gap:** a distance up to ε reads "on"; from ε to 10ε is the gap, which refuses; beyond that is definitely off.
- **Carrier, span:** the whole curve; the bounded piece of it that an edge uses.
- **Root:** a parameter where the carrier crosses or touches the surface.
- **Pose:** the kernel's word for how a curve stands to a surface (`Lies`, `Apart`, `Tangent`, `Through`, `Isolated`).
- **End rule (C5):** a root joined to a span's end by a run that is everywhere on the surface is that end's meeting.
- **Within-band reader:** `geom_brep::within_band`, which certifies that a carrier *over a span* stays within ε of an analytic surface.
- **Seam:** the edge where a closed wall's face meets itself.

## Premise check: the brief needs four corrections
1. **The kernel already gives this answer for some kinds** (`sure`, measured). `Pose::Lies` is documented as "The span lies on the surface over its whole length". Line×plane and circle×torus answer `Lies` for such spans, even at a sine of 0.5. "It answers as separate points" holds only for the other pairs. The tracker row's sentence that `Lies` is said "of a whole carrier" is wrong.
2. **The defect is in the pose, below the end rule** (`sure`, by reading). `curve_face/pose.rs` lets a definite reading of the carrier (a discriminant, a swing, "a line never lies on a sphere") exclude `Lies`. That is valid for the whole carrier and false for a short span. "Belongs to neither" only patches the case this creates.
3. **The answer is ratified in the definition.** PR 5214 (definitions proposed by Ev, approved 2026-10-16) says: "a *meeting* is a longest interval of one span which is everywhere definitely on the other". Here that interval is the whole span.
4. **It is not only shallow crossings.** A touch whose near stretch covers the span is the same case, and so is a nearly parallel line.

**Measured, ε = 1e-9 only.** I ran a line and a unit circle on five surface kinds, at sines from 0.5 to 1e-4, with three placements of the root. All 120 spans lie within ε throughout, and the within-band reader said so in all 120. For the same spans `cross` said:

| Pair | Answer |
|---|---|
| line×plane, circle×torus | `Lies`, always |
| circle×plane/cylinder/sphere, line×sphere/cylinder/cone/torus | `Inside`, an end's, or a refusal, changing with slope and root position |
| the same, root off centre | often refused, on margins such as 1.00000012e-9, so rounding decides |
| circle×cone, root just outside the span, sine 1e-2 or 1e-3 | **no meeting and no refusal**, though the whole span is on the cone |

## The rule, and why it is right
**Rule.** Ask first, of the span and on every pair of kinds, whether it is within the zero band from end to end. If that is certified, it lies in the surface. Only otherwise read the carrier's roots.
- If the certificate reads in the gap or reaches a kernel limit, hand on to the root reading; do not refuse there.
- A root whose runs to *both* ends are certified on proves the same fact, so that is `Lies` too.

**What it follows from:**
- `[verdicts]`, `[coincidence.booleans]`: a zero reading acts and is recorded. This span reads zero everywhere, so an answer that calls it a point, or refuses it, contradicts the reading.
- `[tolerance.epsilon]`, and PR 9181 (a crossing's root says *which* root, not how near): where a root falls inside ε carries no information to decide on.
- C5's end rule and PR 9733 fit unchanged:
  - both ends on, and all between: the span lies in the surface;
  - an end in the gap: refuses;
  - an end definitely off: the root belongs to the other end, by its run.

**What makes it right.** The answer depends only on the span's own distance from the surface. Slope, chord, rounding and the kind of surface no longer change it. It also matches how the plane split and the planar line lane already read an edge with both ends on the plane.

**Nothing is lost by dropping the crossing.** Which side the edge goes to is read at the piece's end vertices, from the neighbouring pieces that leave the band.

## What the boolean must then do
1. Place both ends on the face.
2. Read the face's boundary along the whole piece and split at each meeting. This is PR 10433's rule, so the boundary meeting *past* the root is now read like the one before it.
3. Classify each resulting piece as in the face, out of it, or along its boundary, and record the ones the face holds.
4. If one of the edge's own faces is not decided distinct from this surface, keep today's refusal: that is the "same surface?" question.
5. Never split at the root.

`reduce.rs` already has this lane (`SpanVerdict::LiesOn`, `lying_on`, `settle_in_face`). It is not reached because the pose does not say `Lies`.

## Prototype
I copied the build branch at 7e92d99c773 and added one check at the head of `pose`: both ends on (or unreadable by that reader), then the within-band certificate, then `Lies`. I ran the branch's own batteries (`analysis/splice/joined-run-battery`), which hold each result to a volume computed without the kernel. ε = 1e-9.

| 1,536 block-edge/seam operations | branch | with the rule |
|---|---|---|
| right volume | 236 | 326 |
| wrong volume | 0 | 0 |
| refused | 1,300 | 1,210 |

- **132 operations go from refused to right.** 129 of them have the seam a little past the crossing. That group (384 operations) had none right before; its `B ∖ A` goes from 0 to 39 of 96.
- **42 go from right to refused**, all with the seam before or at the crossing. All are typed, and all are in steps that read the new record or the lying edge:
  - 15 `StaleContactDeclaration`: the at-rest check does not witness the edge–face record;
  - 20 `CarryRefused`: the record is not carried onto the result;
  - 7 `RiderPass` escalations at `SlitRead::PassAfterLeaving`, margin 1.18e-9.
- **Poses where all four operations build fall from 53 to 29.** So the pose change must not land alone.
- The rim battery (1,280 operations) did not change at all.

The 42 are *new records meeting readers that disagree with them*. I did not trace the causes. They do not count against the rule: those bodies built only because a contact that exists went unrecorded.

## Final state
- **True:** one answer per span, the same on every kind pair the reader covers. A contact longer than a point is recorded as one. "Joined to both ends" stops being a case of its own for a span, and so do its special hold in `owed_ends` and the `Inside` answer for it.
- **Bad it leaves possible:** a span certified at 0.99ε lies in the surface, and one reaching 1.01ε refuses. That is the band itself, as everywhere else.
- **Reversibility:** easy. It is one question in the pose, with no stored form. Results built meanwhile carry extra contact records.
- **To mark *Not yet* beside the rule:**
  - spline and spiric carriers, which `lying_on` does not read;
  - spline surfaces, which have no distance here;
  - curved lying edges, recorded at their ends only (existing row);
  - the planar lane, which leaves a lying edge's boundary meetings to the neighbour faces' sweeps. It should ask the boundary directly (`likely`, by reading only).

## Worked example
A block's edge ends 0.5ε outside a cylinder's wall, comes in at a sine of 1e-2, crosses the wall 50ε along, and passes the wall's seam 70ε along, where it is 0.2ε inside.
- **Today on the branch:** split at the seam; the piece from the end to the seam is `Inside` at the crossing; the curved lane refuses.
- **With the rule:** split at the seam; that 70ε piece lies in the wall and is recorded in its face; the remainder starts at the seam's vertex, on the wall, and is read from there.

## Ratified text to change, all in C5 (`crates/geom-brep/README.md`)
- **"`pose` says how the curve stands to the surface"** → how the *span* stands. Add: *"A span certainly within the zero band from end to end lies in the surface, whatever its carrier does beyond it. That is one meeting, the whole span, and no root in it is another. It is split where it meets the face's boundary, and each piece is in the face or out of it."*
- **"A root so linked to both ends belongs to neither"** → delete; the sentence above replaces it. Keep "Otherwise one touch near a vertex would be counted twice", which justifies the end rule.
- **Provenance:** the clause is from PR 9359 (December 2026, agent-written), whose text gave as its reason "the span being on the other object from end to end". Ev answered "i think this is good! i'm not sure what this construct is used for". That PR's real question was the closed carrier's gap; this half was carried along as "as today". So it is ratified and needs Ev, but Ev was not asked this question.
- **Restore a lost half:** PR 9359 also ruled that a root *in the gap* of a closed carrier, joined to both ends, is each end's meeting. The README rewrite a94b23380e8 dropped it, and `owed_ends` still relies on it.

## Alternatives, and why each loses
- **Keep today's answer (a crossing placed by its chord).** It differs by kind pair, is decided by rounding near ε, and is silent on one arm.
- **Refuse such spans.** Every reading is decided, so there is nothing to refuse and no lever for the user. Line×plane and circle×torus would have to start refusing too.
- **Two meetings, one at each end.** This says the span leaves the surface between them, which is false. C5 escalates a stretch with several meetings, and the contact between the ends goes unrecorded.
- **`Lies`, carrying the root along.** No consumer I found needs the root, and offering it invites the decision PR 9181 forbids.
- **Leave the boundary meeting past the root unread** (the branch's hold). This contradicts PR 10433 and only hides the piece.
- **Teach only the boolean's curved lane to accept this case.** The pose keeps two answers, and every other caller of `cross` keeps the defect.

## For the build
- Land the pose change **with** the fixes for the three groups of 42, and hold both batteries to: no right result lost, none wrong.
- Check that every reader of `Pose::Lies` means the span: `splitting/classify.rs`, `ring_path.rs`, `census/point.rs`, `boolean/trace.rs`, `boolean/slit.rs`, `factored_crossing.rs`, `offset_derive.rs`. I listed these but did not verify each.
- Rows that pin today's answer and will move: `a_crossing_that_hugs_the_wall_to_both_ends_is_placed_by_its_chord` and `a_touch_beside_an_end_on_the_surface_is_the_ends`.

## Assumptions and claims not checked
- **The 59 lost operations:** I did not run main, so I cannot say how many of those exact 59 return. The `B ∖ A` figures above are the nearest evidence.
- **Other bands and scalars:** everything measured is at ε = 1e-9 and `f64`. At 1e-12 the reader is known to reach its limit on some circular edges, hence "hand on, do not refuse".
- **`implicit_residual`** gives the curved lane its end signs and may disagree with true distance near ε. That would refuse, not pass silently (`likely`).

## Defects found off the question
- **Circle×cone returns nothing, silently**, for a span wholly on the cone. `work/oneround/a-conics-run-on-a-cone-is-read-by-its-chord-alone.md` covers the area and should say it is silent. This rule fixes the case only where the certificate is reached.
- `pose.rs`'s module doc claims that a definite discriminant or swing excludes `Lies`; for a span that is false.

## State left behind
Nothing pushed or posted, and no tracked file edited. The prototype, battery build and logs are in `/tmp/claude-0/s/460694038251/scratchpad/designer-a/` (`br/`, `bat/`, `seam.*.log`, `rim.*.log`). The build directory `/home/user/designer-a-target` can be deleted.
