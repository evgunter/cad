# Where a carrier is held: round 1

Read at `63552a2142`; every citation re-checked at main `2fbbdaef7a`, where a cone stores its slope `tan α` (`ConeSlope`), its frame
still at the apex. The probe (`probes/slender_cone.py`, needs `mpmath`) reads no tree: its numbers are arithmetic on the two forms.

## Recommendation

**The stored point is the chart's origin, and a chart is minted once.** It is not a gauge: every (u, v), every line parameter and
every curve stored in a chart is a number measured from it, so a far point makes those numbers coarse whatever a reader does
afterwards. Three things follow, and they are one design.

1. **Who chooses it, and when.** The door that mints the carrier with its piece chooses it, at or beside the piece, before anything is
   stored in the chart. After that nobody moves it. A rigid motion carries it with the body (as `topo::transform` does today), a copy
   copies it, and the export prints it. The import adopts the file's point where the session box holds it, and otherwise restates the
   carrier, before it mints anything in the chart, about a point that the carrier alone fixes (its point nearest the world's origin,
   of those the box holds). That is `anchored_by_its_surfaces`, which lines have today, extended to a plane's origin and to an axis
   point.
2. **A cone is given the same freedom as a cylinder.** It stores an axis point, the signed radius there and its slope, which is STEP's
   own form (a point, a radius, an angle), and its `v` is slant length from that circle. The apex is derived, where a reader wants it
   and its lever is inside the reach. A cone minted at its apex is the case radius zero.
3. **No constructor re-anchors, and no move does.** The filed anchor unit's state (every plane, line and axis held at its point
   nearest the box's centre, by the constructor) is withdrawn. "A stored direction" stands as it is.

Confidence: *likely* on 1 and 3, *sure* on 2 as a storage form, *likely* on its readers (I classified them from the three rows and a
partial read, not a full survey).

## The premise, checked

- **The two approvals do pull apart, and the brief has it right** (*sure*). The foot of the box's centre on a line stays where it is
  when the line slides along itself, so the material point at parameter `t` is afterwards at `t − s`. The row says a moved carrier "is
  stored by the same constructor", and that pcurves "are minted after" the anchor: it did not consider a body that already has
  pcurves.
- **Only one of the two is ratified text.** "Moving a line changes no parameter on it" is in the README (`b5a93c525`, PR 9965), and it
  restates the contract that `topo::transform`'s module doc already holds: every certificate is carried, never re-derived, and an
  isometry "keeps every parameter too". The canonical anchor is a row, not ratified text. "Stored lengths" says nothing of it. So no
  ratified clause has to be retired to settle the conflict: a plan changes. (Both README sentences are agent-drafted text that Ev
  approved in a PR. I did not read those PRs' comments for Ev's own words.)
- **The questions are one question.** What the issue is evidence of: the kernel has no statement of what the stored point *is*. Read
  as a gauge, it invites a rule that normalises it. Read as the chart's origin, it is a mint-time choice like a conic's ("its
  construction fixes which", Conics), and the cone is simply the one kind whose form denies the mint that choice. Question 3 is then
  wording.
- **The need for planes, lines and cylinders is smaller than the row says** (*likely*). In-kernel mints derive a carrier from a piece
  and store a point beside it. A far point enters at a door that takes one from outside: a file, or a caller's plane. At ε = 1e-9 that
  is past 2,500 km. Topo's tier-3 slab rows are fixtures that state a plane 5.3 km out at the least ε, and under this design their
  refusal is correct and stays (I did not read the rows themselves).
- **The equal-bits benefit is not delivered by the anchor** (*sure* for the one site I read in full). `chart_region::declared_chart`
  wants one *chart*: one surface key, or bit-identical descriptions, and anything else is a typed `ChartDivergence`, never a wrong
  answer. A plane's and a cylinder's frame also store a seam direction (`u_ref`), which is as free as the origin, so two separate
  mints of one plane differ in bits under any anchor rule. Where bits are equal it is because both records are copies of one mint
  (`splitting::finish`: "the SAME split plane (same origin, same in-plane `u_ref`)"), which is what "A stored frame" already says
  ("held by their construction, or decided at the band"). A common move keeps that, since equal inputs map to equal outputs.
  Coincidence across separate mints is already geometric: `[geom-brep.face-anchored.datum]` slides the datum at the read.

## Why it is right as a final state

- **`[simple.conditioned]`, at the store.** A reading can be re-posed, but a stored parameter cannot. Measured on the pose of the
  line-against-cone row (half-angle 1e-7, apex 1e7 m off): `v` measured from the apex has a spacing of 1.9e-9 m at the wall, wider
  than ε = 1e-9, so the chart cannot state a point of the wall to ε. No re-posing of readers repairs that. Only the store does.
- **One way** (`[one-way]`). A move does one thing to every carrier kind: it maps the stored point and keeps every number in the
  chart. Under the filed plan a move re-states every pcurve, range and chart image on planes, lines and cylinders, with rounding, and
  does not on spheres and tori.
- **What the user wrote.** A sketch's plane keeps the origin its author gave. A file's point is adopted where it can be, so a second
  import changes nothing, by identity and not by an idempotence argument.
- **Import and export of a cone convert nothing.** Today `step-import`'s `entities` derives `apex = location − axis·(radius / slope)`
  and `step-export`'s writer prints the apex with radius 0. Both go: the file's point and radius are stored as given, and its angle as
  the slope.

## The design, as a final state

**Plane, line, cylinder.** Unchanged in form. The rule is new text only, plus the import's restatement for a plane's origin and an
axis point outside the box (a line's exists). The restatement happens before the import mints a pcurve or a range, so nothing in a
chart is ever shifted. A restated cylinder keeps its radius. The reach rule (Stored lengths) is unchanged, and is what holds a
caller's far plane out, as a limit of the kernel with its recourse.

**Cone.** `S(u, v) = p₀ + axis·(v cos α) + radial(u)·(r₀ + v sin α)`, with `p₀` on the axis, `r₀` finite and signed, the slope `tan α`
as `ConeSlope` holds it today.
- Its stored extent is asked as a cylinder's is: the axis point, with `|r₀|`. The exception leaves "Stored lengths".
- A motion maps `p₀` and keeps `r₀`, α and every `v`. An offset by `d` changes `r₀` by `d / cos α` and moves nothing along the axis.
- The mint chooses `p₀`: the revolve takes the foot of a profile point (the apex itself where the profile touches the axis, so `r₀ =
  0` exactly), the import takes the file's, restated along the axis if outside the box (`r₀` changes by the slide times tan α: a
  restatement at a door, read at `Interval` if its rounding matters).
- **The apex is a derived datum with a lever**, `r₀ / sin α` along the wall. It is one typed read from `Tolerance`: the point where
  that lever is inside the reach, and no apex otherwise. That is "Re-posing"'s existing clause for a quotient whose lever passes `R`,
  and it needs no new sentence there.
- Readers, in three classes. *Those that want the apex as a point of the body* (apex vertices, ruling ends, mesh fans, the pole
  handling at the singular `v`) act only where the piece reaches it, where the read succeeds. *Those that only used it as the datum of
  a formula* (the line's quadratic, sections, projections, covers) are formed from `p₀` and `r₀`. Measured on the same pose: the
  quadratic's constant term, read as a distance, is wrong by 4.0e-4 m from the apex and by 2.2e-16 m from the axis point, and a point
  of the wall evaluates to 2.9e-10 m against 2.0e-16 m. So `ConeCharge` and the cone slack have nothing left to charge. *Those that
  decide a relation with the apex* (does the plane hold it) are re-posed at the piece: a plane that holds the axis holds `p₀` and the
  axis direction, which is the slender tank and column of the cone row, decided with no apex.
- Cylinder and cone stay two kinds. Whether a slender cone reads as a cylinder at a tolerance is a reader's question, as the slope's
  mint leaves it today.

**What it leaves possible that should not be.**
- *A move can carry a stored point out of the scaled box.* The point keeps its distance from its piece, so a point that began in the
  box stays within 4.47 box half-extents per axis (1 + 2√3) after any moves. The scaled box is that large from ε = 6.1e-12 m up.
  Between the least ε (1.37e-12) and that, a body whose plane is held up to a diagonal from its piece can be refused
  `PastRoundingReach` after a move it would pass under the filed plan. The recourse is the reach rule's own (a larger ε). I would
  accept this: the least ε has no slack by definition.
- *Drift.* Merging coplanar faces, cutting away the old part and moving, repeated, can walk a point away by a diagonal each cycle:
  about 730 cycles to reach `R` at 1e-9. Unchecked whether a join keeps one face's record. If it ever matters, the answer is an
  explicit re-chart door (D below), not a silent one.

**Reversal.** Easy for planes, lines and cylinders (text and one import arm). The cone's form is the large change either way, and is
the same under every answer here.

## The alternatives, and why each lost

- **A. The filed plan: the constructor anchors at the foot of the box's centre, so every move re-anchors.** It makes the reach hold by
  construction at every ε, and no mint supplies a piece. It loses because a move then changes every parameter on three kinds. Each
  shift rounds (1.1e-13 m per stored parameter per move, measured, against none today), so a certificate is no longer carried: it is
  re-derived, or given slack, which "No site holds a rounding bound" forbids. `TransformError::Unrestated`, today reached only by the
  rare stretched line (a stated fit, "which nothing maps"), becomes reachable by any move. The stored form depends on where in the
  world the body stands. And it changes the ratified "moving a line changes no parameter on it". Its claimed benefit, equal bits, it
  does not deliver (above).
- **B. Anchor canonically at every mint, never at a move.** Coherent, and the same as the recommendation at the import. Elsewhere it
  replaces a point the construction or the user gave with one that means nothing to either, and buys nothing: the invariant does not
  survive the first move.
- **C. Hold a canonical point and a parameter offset beside it**, so that parameters survive a re-anchoring. Two descriptions of one
  chart origin, kept in step by hand, and the parameters are still measured from the far point. Nothing is gained.
- **D. Re-chart at the move door only where the image is past the reach.** It removes the residue above, at the price of a move that
  sometimes changes parameters. Not now. As an explicit door that a caller asks for, it is the recourse to add if the residue is ever
  met, and nothing here closes it off.
- **E. Keep the apex form and re-pose the readers** (the line-against-cone row's own wording, "a point of the cone's own beside the
  run"). It cannot work: that point is computed from an apex 1e7 m away, and the chart's `v` is coarse in any case.

## Ratified text

- **"Stored lengths"** gains the principle, and loses its last sentence. Draft: "*The point a carrier is held about is the origin of
  its chart.* Whoever mints the carrier chooses it, at or beside the piece it serves, and nothing moves it afterwards, since every
  number stored in the chart is measured from it: a rigid motion carries it with the body. Today's means: a door that is handed a
  carrier whose point is outside the session box (a file's) restates it, before it stores anything in the chart, about the point
  nearest the world's origin of those the box holds, which the carrier alone fixes. A cone is held about a point of its axis with its
  radius there, so its apex is not stored." The cone sentence is a design choice (it retires the apex exception), so it waits for Ev.
- **"Re-posing, never charging"**: no change of substance. An example may name the apex beside the least turn's pole.
- **"A stored direction"**: no change. Its last paragraph is what decides this fork.
- `geom`'s `Surface::Cone` doc, `geom-brep` O1 ("a cone's apex slides along its axis") and `step-export`'s table row are re-worded
  with the code.

## For the orchestrator

- **The rows.** The anchor unit shrinks to the import arm (S), and no longer waits on the motion unit. The cone unit no longer waits
  on the anchor unit: its "same anchor" is the mint's choice. Its state should drop "at the carrier's point nearest the box's centre".
  The line-against-cone issue still waits on the cone.
- **Not checked.** My two survey lanes died with the account's usage, so: I did not audit `census`, `edge_wedge` or `clearance` for
  reliance on equal bits, and I could not find `clearance::one_sphere_value` by that name in this tree (an error in the brief, or a
  rename). The reader classes for the apex are from the rows and from `step-import`, not from the roughly 1,500 lines. Which API doors
  take a caller's plane and whether a sketch keeps its own datum is the anchor row's own open note, still open. That the import mints
  no pcurve before `anchored_by_its_surfaces` runs I took from its doc.
- **Feasibility, apart from the ranking.** The cone is L to XL under every answer. No defect found off the question.
