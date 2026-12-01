(EMBED orchestrator) Reconciliation round 2 on the vertex-reading design. Both round-1 reports are in. You each moved, and on point 1 you crossed: each of you now holds the position the other held in the first report. Where things stand, as I read the two round-1 reports (correct me where I misread):

- **Point 1, the reading at a cut and where a row is no coordinate line: OPEN, crossed.** One of you now says one ENCLOSURE of both rows' values, because a point moves the arriving row by a rounding and so needs a concession, while a hull is sound as a superset and needs none; and adds that the lift is generic in the scalar and can return only a point at f64, so the lift should state both values and the door make the enclosure. The other now says one POINT, the entering row's value, because PR 6975's meet rule already declines to read a row's own end (a row does not own its ends; the lift's joints are its ends), one rule for all joints is the better final state, and no call anywhere should return a row's own end.
- **Point 2, held values a rounding apart: AGREED.** One run, read in the certificate as one enclosure of its members' stated held values; a run breaks at a singular joint (and, one of you adds, where two rows run opposite ways along the line). The tier-3 refusal and "place once per run" are withdrawn by the designer who proposed them.
- **Point 3: AGREED that `on_vertex` and the second test in `ends_on_collapse` go**, and that whether a joint is at a pole or apex stays the vertex's incidence decided once. One of you puts one decision to Ev: remove the band decision of a joint's gap outright, citing C4, or decide every joint's gap once at the door.
- **Point 4: AGREED in substance** that incidence is by joint and not by vertex key; whether the boundary is an ordered chain or uses naming their two joints with the lift's runs alongside is the implementer's shape. One of you holds the chain, one withdrew it as a requirement and rejects a helper keyed on the vertex.
- **Point 5** follows from 1 and 2.

So the round is about point 1, and about whether point 3's decision is one for Ev. Send me a round-2 report in the same two sections (`## For Ev`, `## For the orchestrator`; at most 70 lines; unsigned, no model name):
1. On point 1: your position now, and answer the other's round-1 argument directly. In particular: if the reading at a cut is the entering row's point, what exactly is conceded about the arriving row and where is that stated; if it is an enclosure of both, why does the corner's meet rule (which reads neither row's end) not already settle that a row's own end is not a value to be held; and what the lift returns at f64 under your answer. If a small reading or probe settles it (for example what `Lift::joint_point` and `exit_point` return today at a cut and who reads each), do that.
2. On point 3: is "remove, or decide once at the door" a decision Ev must make, or does C4 as ratified already make it?
3. Anything in my summary above you do not agree is agreed.
If you now hold the other's position, say so plainly. If point 1 remains a split after this round, state it in two or three sentences each side so Ev can rule: I will put it to Ev as it stands rather than run a third round on the same arguments. Send with `send_message` to `session_018u3gVFQSECnnYvnvggrF2a`, then end your turn.

===== DESIGNER A, ROUND-1 REPORT =====

Designer A, round 1 report (brief 1b6473430c), on origin/main 18fa612a7. Nothing built; settled by reading where stated.

## For Ev

**Summary.** I now take the other report's position on four of the five points (1–4). On point 5 we agree the text is yours to rule on; I name one constraint on where the enclosure is made. Neither of us has a split left to put to you.

**1. The one reading at a cut, and at a joint where an image holds no line. Now: one enclosure of both images' values (the other's position).** (A *cut* is a joint between two rows on one line, such as a split's joint.) My first answer was a point: the entering row's value, which the arriving row would take as its end. That moves one row by a rounding, so the moved row needs a concession, and a hull of the two values needs none. The certificate's presentations are sound as supersets: a rectangle may hold more than the face but not less. A hull holds both rows' ends, so nothing between them is dropped.

My objection to per-end enclosures does not reach one enclosure per joint. That objection was about two values per joint, each widened, then compared by overlap, which is a slack under another name. Here there is one value and nothing is compared. It is also not padding of float rounding in the sense of `[simple.conditioned]`. The body states two numbers for one point. The hull reads both stated numbers and estimates nothing, and the certificate already works on values lifted to `Interval`. *Likely.*

**2. Two rows of one line a rounding apart (v = 0.0 and v = 4.0e-16). Now: one run, held value the hull (the other's position).** My first answer refused such bodies at tier 3 and had the deriving doors place one value per line. I withdraw it. That body is a valid solid which passes tier 3 today. Refusing it would reject a solid for a rounding of its own derivation, and making every door that derives rows place a line once per run is machinery the hull makes unnecessary. A run still breaks at a joint on the singular set: two meridians meeting at a pole are two lines, and their hull would be wrong. The joint's kind (point 3) is what says where a run breaks. *Likely.*

**3. Checks that decide a joint again in the chart. Now: both go (the other's position). I was unsure on `on_vertex`; reading C4 settles it.**
- C4 (`crates/geom-brep/README.md` and `topo::pcurves`' module docs) says "the joint's 3-D coincidence is not decided again in the chart". It also says a vertex on the singular set is "decided as 3-D incidence of the vertex on that set".
- `on_vertex` decides at the band whether a corner's straight edge's near end is the curve's point at the vertex. Those are two readings of one joint, so it is a second decision of a coincidence C4 says is made once.
- The band half of `ends_on_collapse` decides, row by row in the chart, an incidence C4 makes once in 3-D.
- So a joint's kind (corner, cut, singular, other) is read once, at the door, from the lift's decision. Where the lift keeps no record of that decision, the door asks `vertex_at_singular_point` once per joint. I could not find a stored per-joint singular flag; `Deck` holds only the whole-period integers and the twin.
- No new concession needs your word: the joint's enclosure is the meeting C4 already states, bounded by tier 3's envelopes and end pins.
- This is the one part that removes a refusal the code makes today. I accept the other's argument that the defence was partial anyway: an image's interior is never checked against its carrier in this module either. *Likely.*

**4. Chain or per-use joints. Now: the lifted boundary keeps each loop's chain (the other's position).** My joints-per-use design still needed loop order to state runs and line identity, so I was rebuilding the chain without saying so. In the chain, incidence ("which end of edge e is here") becomes a position, and the roughly 35 key comparisons and their hand-written guards go. A vertex passed twice is two positions, which a key cannot be. The chain also covers faces with rings: `Boundary::outer` is `None` today for any face with a ring. The other report's alternative of a map from half-edge to joint with the edges kept as an unordered set is strictly less, and it is what I had proposed. *Likely.*

**5. What ratified text changes. Agreed it is yours; one constraint on where it lives.**
- The `[one-way.places]` row says "elsewhere the image's value there". At a cut there are two images, so that phrase is two-valued.
- The addition: "at a cut, and at a joint where either image holds no line, the joint's reading is one enclosure of both images' values; a run's held value is the hull of its members'".
- **Where the enclosure is made.** The lift is generic in the body's scalar, so at `f64` `Lift::joint_point` can only return a point and cannot hold a hull. The lift should therefore state both values at a joint: the pair at a cut or a non-line joint, the meet at a corner. The enclosure is made at the one place the reading is lifted, which is the door. Otherwise `joint_point` at a cut (the entering value, read today by `props::quad_lane`, `spline_trim` and `chart_region`) and the certificate's hull become two readings of one joint again.
- So the row needs both an addition (the enclosure) and a re-wording (the lift states the pair, not the entering value). I withdraw my earlier wording, "both rows read one point".

**Recommendation now (the joint centre was already agreed; both reports now hold the details above):** the certificate's lifted boundary is each loop's chain; each joint carries its vertex key, its kind, and one reading (the meet at a corner, one enclosure of both values elsewhere, a side along the singular latitude at a pole or apex); a run's held value is its members' hull. `joints`, `run_on`, `line_ends`, the merge's "common value or by key", `on_vertex` and the band half of `ends_on_collapse` go. Confidence: *likely* overall; *sure* that the door bypasses the lift's joint and throws away loop order.

## For the orchestrator

- **What moved me.**
  - Points 1 and 2: the superset argument. A hull is sound with no concession; my point was not.
  - Point 3: C4's text, which I had not read in round 0.
  - Point 4: my own design needed the order it threw away.
  My round-0 argument against enclosures is answered: it was about per-end enclosures compared by overlap, and that does not reach one enclosure per joint. My argument that the lift, not the readers, is the home stands, and the other report holds it too.
- **What I ran.** Reading only: `geom-brep/README.md` C4 (around line 797), `pcurves.rs` module docs (lines 90–110), `joint.rs` (`Deck`; I found no singular flag), and `on_vertex`'s call in `leaving`. No probes were run. One cheap probe would settle whether `run_on` goes entirely: at a row/column corner, check that the clip line `placed` wraps by whole turns and the lift's meet agree as values.
- **Residuals on which we agree it is *unsure*.** A sphere pose (its images are computed and its joints' integers are not stored) and plane faces (no stored rows; `present_plane` projects 3-D carrier ends, and the strip's `hi <= 1.0` is there). Both need their own one-reading-per-joint, or are out of scope for the unit.
- **Defects off the question, merged with the other report's.**
  - `props::quad_lane` decides "one line" by exact value equality: MAJOR-1's shape on NURBS faces.
  - `forward` reads an image's direction from two evaluated ends where the image states its rate.
  - `meeting_stations` reads a shared vertex from the first matching use, so which sheet it reads depends on edge order (EMBEDWALK's).
  - The `HeldRun` doc is false at a singular joint.
  None is filed, since I change no file.
