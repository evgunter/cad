# Unit brief: a crossing's side of a trim edge is asked of the curve against the edge

**Branch.** Work on `scalar/a-crossings-trim-side-is-asked-of-the-curve-against-the-edge`, cut from `origin/main` after a fetch. Name the sha in the PR body and open the PR against `main`.

**Row.** `work/scalar/a-spline-crossing-on-a-trim-edge-within-its-reach-refuses.md` (P1). Read it in full, its last section above all: "Ruled (PR 9181, 2026-12-14): the re-posing, for every crossing". That section scopes this unit.
- The orchestrator edits the header at state-sync. A dated measurement section on the row is welcome.
- Read `[ev]` PR 9181 with its comments. A PR is its body and its comments.

## The rule you build to

DL5.2 in `crates/geom-core/README.md`, ratified on PR 9181. Read the paragraph that begins "Nothing is decided from an admitted proposal beyond what its check bounded" through its end. The sentence this unit makes true for a trim edge:

> A decision about where a crossing's root stands against a feature (an end, a trim edge, another root), searched or closed form, is asked of the model in a form the crossing's sine does not enter (today: whether the curve comes within the band of the trim edge; …). Where the model puts the two within the band of each other, the root and the feature are one meeting, which is the answer and where the body is split. Where it shows them apart, the side is read at the stored number, which stands on the root's side, since the curve between the stored number and the root stays within the band of the surface, and so cannot pass the feature without meeting it. Where it can do neither, the reader refuses as unresolved at the band.

Two consequences hold under it:
- **It applies to every crossing**, closed forms included, at every scalar. A straight edge and a spline edge over the same geometry read the same, and an `Interval` run and an `f64` run read the same body the same way.
- **Under it, #8145's own example reads on the edge.** That is a root 500 bands inside a trim edge at slope 1e-3, with the curve passing 0.5ε from the edge.

## The final state

1. **The trim side is asked of the curve against the edge.** At every site that places a crossing against a face's trim, the reading first asks whether the curve comes within the band of a trim edge near the crossing. The sites are:
   - `topo::boolean::face_reading::face_crossings` (its `(OnSpan::Inside, MeetingKind::Cross)` arm, today `contain::placed_within_reach`);
   - `boolean::reduce`'s spline-interior arm (the other `placed_within_reach` caller);
   - `face_reading::joined_on_face`.

   The question is today a curve × edge meeting through `geom_brep::curve_pair::meet`, which the boundary pass already reaches (`curve_face::read`/`located`, wired today only into SPLICE's stretch reading).
   - **Within the band:** the crossing's answer is that meeting (`OnEdge`/`OnVertex`), and the body is split there. The meeting is itself a searched root, under the same rule: it says which meeting.
   - **Shown apart:** the side is read at the stored number, with no reach carried for the trim decision.
   - **Neither:** the reading refuses, typed, as unresolved at the band.
2. **`placed_within_reach` no longer carries the crossing's reach for the trim side.** Say what it still carries, if anything, and for whom. If nothing, delete it.
3. **The rows that pin today's refusals now read the ruled answer.** These are `contain::reach_rows::a_shallow_crossings_containment_answers_one_way_or_refuses`, `boolean::planar_lane_carrier_rows::an_arc_crossing_a_face_on_its_trim_edge_refuses_within_its_reach`, `boolean::face_reading_rows::a_spline_crossing_within_its_reach_of_the_trim_refuses`, and SPLICE's joined-end rows that the row names. Re-baseline each with its reason.
4. **`crates/geom-brep/README.md`'s `curve_face::Stored` paragraph** ("placed … in a face's trim … for every candidate within the reach") is re-worded to what the code now does. It describes the code, so it lands with this change.

**Not this unit.**
- PR 9147's root pose and band stretch stay. They come out only after this unit and two sibling rows land (`the-composites-root-pose-and-stretch-are-an-interim-the-9181-ruling-retires`).
- Span ends and two close roots are sibling rows.
- Do not change DL5.2's text.

## Measure first

Check each of these against current main before building on it. If one is false, stop and report it.
1. `placed_within_reach`'s callers are still `face_crossings` and `reduce`'s spline-interior arm. A crossing that lands on a trim edge still refuses `Unsettled::Reach`, and the three rows above still pin that.
2. The boundary pass's curve × edge meeting is reachable from `face_crossings`. Find what it costs per crossing per boundary edge, and whether a face's boundary is already walked there (SPLICE's PR 8039 stretch reading, and `bbc878ec8c0` "a joined root is its end's in the face reading too", 2026-12-21).
3. For a curve nearly parallel to a trim edge, `meet` has its own pose. Read what it answers there.

## Measure before landing (the row's own list)

- **The new refusal zone.**
  - Where the curve passes a trim edge farther than ε but nearer than Kε, the reading now refuses. For a curve leaving across the edge, that is a root between ε ÷ sine and Kε ÷ sine from it: 1 to 10 µm at sine 1e-3 and the default ε. Those read "inside" today.
  - Count the suite, tour and demo rows that fall there, at ε 1e-9 and 1e-12, and put the count in the PR body with each row named.
- **The 56-band body** (1 km cylinder, sine 1e-3, ε 1e-12; the rows from PR 9147's review) against the exact-rational oracle. No answer may be on the side the exact model contradicts.
- **Before and after on one aligned body.** For example, a spline-bounded body and a box resting on one plane, where the spline edge meets the box's side face on its bottom edge. It refuses today and should build.

## Stop and report, rather than build

- **The reading is not "ask the edge, then read the point".** If the boundary pass cannot answer "within the band of this edge" for a strict crossing without a new type outside `topo` and `geom-brep`'s `curve_face`/`curve_pair`.
- **The refusal zone is large.** If it holds more than a handful of rows that people build (say more than 5% of the tour), report the count first. A refusal class that wide is a question for the orchestrator before it lands.

## Coupled lanes

- **SPLICE** owns the stretch reading and `joined_on_face`'s design; its last change there was `bbc878ec8c0` on 2026-12-21. Announce the seam in the PR: run `scripts/work.py territory` on your branch.
- **ONEROUND** `[ev]` PR 9580 touches `curve_face/composite/walk.rs`, and BOXFINISH PR 9751 touches `curve_pair/span.rs`. Neither should be on your ground. Say so if they are.
- **SCALAR PR 9245** (pcurves) and the recorded-end lane (`scalar/a-recorded-end-reads-its-run`, `edge_roots`) are live. Neither is on `face_reading`.

**Review tier.** DUAL, letter H: a concurrent pair on one frozen head (`docs/SECOND-REVIEWER-PROTOCOL.md`). The reason: the unit spans two crates, introduces a refusal class, and changes what three readers decide. Nothing here changes how you work; it is logged before the draw.
