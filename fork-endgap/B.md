# Designer B — first report (For Ev verbatim; For the orchestrator summarised)

## For Ev

**Recommendation (likely): do not build an "exit" certificate at all. Read a span that runs within the band of a face's carrier against that face's trim the way the kernel already reads a curve lying on a carrier: cut it at its meetings with the face's boundary edges (the boundary pass, which reads curve against curve through the curve-pair table), and place one point of each piece between cuts with the face's placement door. A boundary meeting at the span's end is the end vertex's, and it takes its whole stretch. Say so once, by extending C5's stretch rule from curve pairs to a curve against a face.**

Terms. *Band*: zero ε, escalate Kε, the gap between. *Span*: an edge's carrier over [t0, t1]. *Placement door*: `contain::placement_on_carrier`, a point of a face's carrier read In / OnEdge / OnVertex / Out. *Boundary pass*: `geom_brep::curve_face::boundary` / `located`, a span's meetings with each boundary edge and vertex of a face, each read by `curve_pair::meet`. *Exit certificate*: PR 7876's new reading in `carrier_touch.rs`. *Stretch* and *meeting* are C5's words (`crates/geom-brep/README.md`): a stretch is a longest interval of one span nowhere definitely off the other; a meeting is a longest interval everywhere definitely on it; "a stretch holding exactly one meeting is reported as that meeting, which takes the whole stretch".

### The premise

The question as asked ("what does the band say about points it cannot separate from the end") already has a ratified answer, for two curves: C5's stretch rule above. The points at chord (ε, Kε) from the end are the end's meeting's stretch. No reading owes a verdict on them one by one, and a reading that tries cannot succeed: any passage from "on" to "off" crosses the gap, so a cover of the span by per-point band decisions never closes across a boundary. DESIGN `[verdicts]` says what to do instead: an instrument "is posed so that the choice does not arise".

So the fork is evidence of something else: **the face reading has no way to read a span where the face's boundary passes through it.** Its only instrument (`face_reading::ball_off_face`, used by `carrier_touch::off_face` and by `face_reading`'s windows) is a ball that must be clear of every boundary edge. At a boundary it is blind, and both demo witnesses sit exactly there. The exit certificate fills that hole with a third description of the face's boundary (a tangent line at the end's foot, a curvature allowance, a side), beside the two the kernel has: the placement door and the boundary pass. `[one-way]`: "two ways of deciding one fact can decide it differently inside the band". The review's finding is that sentence happening: the exit certificate proves a crossing 0.5ε outside the rim off the face, and the placement door reads the same point `OnEdge`.

The reading that is missing already exists twice elsewhere, for an edge lying wholly on a carrier: `reduce::lying_on` (through `carrier_cross::boundary_crossing`) and `overlap::edge_witness` (cut at `Located::cuts`, place each piece's middle). `Located::cuts` states the invariant needed: "no member crosses the open run between two cuts outside every window". A stretch of a span within the band of the carrier is the same thing over part of a span.

### A (recommended): the trim is read by the boundary pass and the placement door, nothing else

Final state.
- One reading, in one home beside `face_boundary`: *a stretch of a span within the band of a face's carrier, read against the trim*. It runs the located boundary pass over the stretch, cuts at the meetings strictly inside it and at the ends of any window the pass could not read, and places one point of each piece between cuts, taken where the boundary is decided clear of it.
  - Every piece `Out`, and no meeting strictly inside: the stretch is off the face. A meeting at the span's own end is the end's (the vertex rows record it, as today).
  - A piece `In`, or a meeting strictly inside the span: the face holds it; the lane keeps what it does today for a touch or a boundary landing.
  - A window the pass could not read, or a meeting in the gap: the refusal is the pair reading's own (`BooleanDecision::CurveMeeting` / `BoundaryMeeting`, predicate `curve_pair_meet_stretch`), naming the two curves.
- `carrier_touch::off_face` and `face_reading`'s window reading call it for any cluster whose ball the boundary reaches; a ball clear of the boundary is read as today. `lying_on` and `overlap::edge_witness` call the same reading over a whole span. The two files' localization (already filed as verbatim twins) is one function.
- `Exit`, `exit`, `tangent_line`, `exit_clears`, `by_exit`, the past-floor cut and the four `bool_touch_exit_*` predicates do not exist. PR 7876's other two changes stand: a piece settled by its own ball as the walk reads it, and a piece wholly within the zero band of a span end being that end's meeting (`Span::place_param`'s rule, chord decided Zero).
- Text. C5's stretch paragraph gains its curve × face sentence: a span meets a face along stretches too; the face's side of a stretch is read at its boundary meetings and between them, never point by point; a stretch holding exactly the end's meeting is the end's. `wall_crossing`'s comment "a root the band cannot separate from an endpoint is that endpoint's own incidence" is reworded to match `place_param` (a root whose chord to the end decides Zero is the end's; in the gap it refuses), since today the two read differently.

What it makes true. One point gets one answer because only two readings ever speak about a face's boundary, and `carrier_cross` already holds them against each other (a meeting the pass finds that the placement door puts off every boundary entity is `Unread`). The end-placement readers, the crossing roots, the composite count's face reading and the placement door all end at those two. No metric side is decided with `prove`; `k_stats::prove`'s own doc already rules that out ("a gap in metres asked whether it is in band is `decide`'s"), and `bool_touch_exit_side` is such a gap.

Worked example, measured on the review's fixtures at ε 1e-9 (quarter cylinder sheet, rim at height 1):
- The witness class: a spline leaving the rim tangent to the wall to fourth order. Boundary pass: one meeting, `End(Start)` on the rim edge, no cut inside. The stretch's middle, placed: `Out`. Off the face, the end's meeting. The same spline entering the face: `End(Start)`, middle `In`: kept. No point at chord (ε, Kε) was asked anything.
- A span in a plane face leaving its straight edge at grazing slope α: α = 1, 1e-2, 1e-4 read `End(Start)` and `Out`. α = 1e-6, 0 and −1e-4 refuse as `curve_pair_meet_stretch` / `curve_pair_meet_window` in the gap. That is the band deciding the right quantity: whether the end's stretch holds one meeting.
- The review's crossing 0.1·R along the rim and 0.5ε outside it: nothing in A can drop it. Its cluster's ball holds the rim, so it goes to the boundary pass and the placement door (`OnEdge`), which keep it. (On that polyline fixture the pass itself answers `Unread`, a limit of the curve-pair walk; unread keeps the door.)

What it leaves possible that should not be. Where the boundary pass cannot read (a face holding a lone vertex, an edge with no certified curve, a pair the walk exhausts on) the reading refuses where the exit certificate might have cleared. Those are the pass's limits, shared by every caller, and worth fixing there. The step "a piece between two cuts lies on one side of the trim" rests on the stretch staying within the band of the carrier and the pass leaving no boundary curve within the band of the open run; that argument is `overlap`'s and `lying_on`'s today, but for a stretch only in band of the carrier (not on it) it needs writing down once (likely sound: the foot of a point within the band of the carrier and past the band from every boundary curve does not cross the boundary).

Reversible: yes. It removes code and adds one caller of existing readings.

### B: keep the exit certificate, reshaped as a one-sided window

The end's stretch is certified as the curve-pair walk certifies a meeting at a span end: over a window from the end, the signed side of the boundary is proved monotone (a proof's inequality, `prove`'s proper use), and at the window's far end the side is decided off by the band. Pieces inside the window are not cleared as off; they are the end's stretch.
- For: closes the review's finding (the 0.5ε crossing lies in no window whose far end is decided off before it); works where the boundary pass has a limit.
- Against: it is still a third description of the boundary (lines and circles only, its own foot, its own curvature allowance), kept in step with the other two by hand; and it restates in `topo` a certificate `curve_pair` owns. I would not take it.

### C: let the gap belong to the end (chord not decided past escalate is the end's)

Clears both witnesses with a one-line rule. Wrong: a genuine second root at chord 3ε from the end would be silently absorbed, where `place_param` and C5 refuse it. It also contradicts `[intrinsic.no-guess]`.

### D: decide the exit's side by the band and stop

Sound, and what the question's last paragraph describes. Both witnesses refuse. It leaves the hole (no reading at a boundary) as it was.

### Confidence

- The premise correction (the missing thing is a boundary-aware face reading; C5's stretch rule is the answer to the pointwise question): sure.
- A over B: likely. A's soundness note above is the open part.
- A clears the sweep rim-arc witness's class: likely (measured on the PR's own rim fixture, not on the demo).
- A clears klein walls 3 and 4: unsure. Not measured; it turns on the pass reading klein's seam against the neck's rim as an end meeting.
- C is wrong: sure. D is sound but leaves the defect: sure.

## For the orchestrator (summary)

- Evidence branch `splice/fork-endgap-3172`: probe rows `designer_probe_boundary_pass` and `designer_probe_grazing` in `carrier_touch_rows.rs` (`cargo test -p topo --lib designer_probe -- --nocapture`).
- Not measured on the demo witnesses. For klein, an implementer should first run the pass on seam 10v1 against face 4v1's boundary; if it does not read `End`, the defect is in `curve_pair` (`cpair/the-curve-pair-walks-tangency-floor-assumes-a-quadratic-parting`).
- Provenance unchecked (shallow checkout). geom-brep README is Ratified in DESIGN's companion table; the added C5 sentence waits for Ev; deleting the exit and rewording `wall_crossing`'s comment do not.
- On the polyline fixture the boundary pass answers `Met(Unread(Unsettled(Exhausted)))` against a circle rim at every δ: a creased spline beside a rim is unread by the pass today.
- `wall_crossing`'s doc and `Span::place_param` state the end rule differently; the code follows `place_param`.
- A's one-home step also resolves `splice/the-face-readings-window-localization-shares-the-off-face-readings-two-gaps` and makes `splice/an-end-on-an-ellipse-or-spline-rim-or-at-a-face-corner-reads-no-exit` moot.
