# Where a kept crossing stands along a region path's leg (lane C, reconciliation round 1)

## For Ev

**Recommendation (likely); all three analyses now hold it, and I see nothing in it that needs your ruling.** A crossing a search found leaves `OnSurface::meet` as a point *with its reach*: the length in metres within which the door proved the model's crossing lies. The region path decides every question about where the crossing stands along a leg with that reach as an allowance of the margin: ahead of the start, short of the end, before or after another crossing. The section side that PR 9176 reads at every scalar moves onto the same reach. Where the allowance leaves a question open (a *straddle*), the path is set aside **in band**, with its diagnostic kept, and the walk reads its next path. The class is the same for a steep and a shallow crossing.

**Terms.**
- *Leg*: one line or circle of a region path, from its start to an optional end. A corner is a *closed* end and a cone's apex an *open* one.
- *Candidate*: the one number the search proposes for a crossing.
- *Bracket*: what the search proved holds the model's crossing. At `f64` it is two adjacent scalars (steep) or a band bracket about `2Kε ÷ sine` long (shallow). At `Interval` it is a few ulps.
- *Reach*: the edge's length over the bracket (`Along`'s `arc`, which exists today).
- *Straddle*: the margin less the reach and the margin plus the reach do not decide alike.
- *Graze / in band / blocked*: the three ways a path gives no verdict (`RayFault`).
  - A graze keeps nothing.
  - An in-band fault keeps its margin as evidence.
  - A blocked fault is a limit no tolerance cures. It outranks every in-band reading when no path settles.

**What moved me in this round.**
1. *The straddle is in band, not blocked.* I had proposed PR 9176's blocked refusal (`CrossingUnread`) and flagged it as open. The tree's own rules settle it against me:
   - `RayFault`'s doc says a reading a tighter ε could decide otherwise is never blocked. A shallow bracket is `2Kε ÷ sine` long, so a tighter ε shortens it.
   - The same doc says blocked is a limit "met on definite decisions alone". A straddle is two bounds that did not decide alike, so it is not one.
   - `RayFault::InBand`'s doc already names both kinds of straddle as one class: "a margin in the band, which a tighter tolerance could decide, or an enclosure reaching past the band's edge, which only a narrower box could", told apart by the diagnostic and by no reader of the fault. A steep two-scalar bracket and an `Interval` bracket are the second kind. So steep and shallow do not differ in class. (sure, by the doc's text)
   - The ranking (`Evidence`) puts a blocked reading ahead of every in-band one, on the ground that a limit is "true of every reading it stopped". A straddle at one path's corner is true of that path only. Blocked would let it outrank the margins of every other path. (sure)
   - My one argument for blocked was that a silent graze would tell the user to move the point. In band answers it, because the margin is kept and reported. It is answered.
2. *The measured case was not a wrong answer.* Another analysis showed that on the fixture's geometry the bracket's other scalar stands about 240 bands off the leg's plane, so the storing door's check refuses it. The model's crossing is about `10⁻⁹` m from the candidate, so the candidate's "short of the end" was the model's answer. I accept this (likely; the arithmetic is theirs and I did not re-run it). The reader still has no way to know where in the bracket the crossing is, so the design is unchanged. What changes is the severity: the defect is latent, not a measured flip.
3. *The closest hit's face side needs no reach.* I had this as unsure. Two analyses give the argument: its sign is the sign of the residual's slope across the leg's plane, and the door proves that slope one-signed across the bracket. Now likely, with a doc line at the read for a parallel whose plane is tangent to the surface.

**What I keep from my first report.**
- *The flaw is the type at the crate boundary.* `CoMeeting::point` hands the candidate on with the bracket dropped, so every later reader reads the candidate alone by construction. All three analyses agree. (sure)
- *Reading every scalar (`Place::decide_each`) is a storing reader's tool.* It refuses every shallow and every `Interval` crossing as a stretch and has no pairwise form for order. All three reject it for the path. (likely)
- *The leg's start takes the same rule as its end.* The boundary pre-pass bounds the query's distance across the edge. A shallow reach along the leg is that distance divided by the sine. All three agree. (likely; argued, not measured)

**The final state.**
- **Layer.** `geom-brep` states the point and its reach together in `CoMeeting`. The reach is zero for a closed-form crossing and for an edge's own end. `topo` owns the leg, its ends and the fold over all edges, and asks every "where along the leg" question. `meet` sees one edge and cannot order crossings from two.
- **Place along a leg** is a span: the candidate's place plus or minus the reach, scaled by the course's own bound. The bound is 1 along a line; a circle states its own.
- **Start and end.** Each is decided where both bounds of the span decide alike, and today's meanings are kept: on the leg, off it, a graze where both read at a closed end, off the leg where both read at an open one. Any disagreement between the two bounds is the straddle.
- **Order.** `Crossings` already holds spans for the point-in-solid ray. The region's fold (`closest`) certifies the closest crossing on spans, with both reaches as the allowance.
- **Section side.** Read on the reach, with the section's distance to its bound as the margin. Shallow and `Interval` crossings are then read wherever they stand clear, where PR 9176 refuses every one.
- **Straddle.** In band, as above. PR 9176's blocked refusal (`CrossingUnread`) remains only for the composite's own reach windows, where its walk could not bound a reach at all. That is a limit.
- **Long (shallow) bracket.** A leg end, the start or another crossing within the reach leaves that path in band. Farther away, it is decided. A crossing shallow against one family of legs is steep against the other, so the walk's other paths usually decide.
- **Leaves possible.** A path set aside where the model alone would decide, in two cases: near the start within a few bands of an edge, and on an edge whose parameter steps coarser than the band (the measured fixture). The walk reads another path in both.
- **Reversible.** Yes. The reach is one field and the span fold exists.

**Worked example.** A spline edge crosses a ruling's plane at a sine of `10⁻³`. Its bracket is about `2·10⁻⁵` m long, nearly all of it along the ruling.
- Corner 5 µm past the candidate: the bounds are 15 µm past and 25 µm short, so this is a straddle. The path is set aside in band and the next aimed path is read. Today the path answers "short".
- Corner 50 µm past: both bounds are short, and the crossing is on the first leg.

**One small difference left, not for you.** When one bound reads exactly at an end and the other reads to one side, two analyses would graze and I would call it the straddle, as `decide_reaching` does. Both set the path aside. Mine keeps the margin, and it is one rule where theirs is two.

**No ratified text changes.** DL5.2 already gives a reader the allowance route. The fault class follows `RayFault`'s existing doc. So this is an ordinary code change, and I would not hold it for a ruling. If you see it at all, it is as a notice that PR 9176's "unread" refusal narrows to the composite's own limit.

**Confidence.**
- The recommendation: likely.
- The straddle's class: sure, on the doc's text.
- The start: likely.
- The face side: likely.
- The measured case being no wrong answer: likely.

## For the orchestrator

**What I read this round.**
- Reports A and B in full.
- `ray_walk.rs`: `RayFault`'s doc, its `rank`, and `walk`.
- `geom-core/src/ladder.rs`: `Rung` and `Evidence`'s ranking.
- `region.rs`: `RegionRefusal::CrossingUnread`, its `of_face` image, and the `landings` arm that raises it.
- Nothing was built or run.

**What each fault class does, as read.**
- `walk` maps `Graze` and `Unread` to `Rung::Passes`. Nothing is kept, and a walk of only these ends as `RayExhausted` ("move the point").
- It maps `InBand(e)` to `Rung::InBand`. The reading is kept, and it is the refusal when nothing is blocked. For the region, `e` is `RegionRefusal::Escalated(diag)`, which surfaces as `PointInSolidError::Escalated { face, diag }`.
- It maps `Blocked(e)` to `Rung::Blocked`. The reading is kept and ranked first, "true of every reading it stopped whatever the band". `CrossingUnread` surfaces as `SplineCrossingUnread { face, loop, edge }`.
- Any path that answers supersedes all of them (`Answering::Any`).

**Consequences of in band that the unit should handle.**
- *The edge's name is lost.* `Escalated { face, diag }` names the face and the row but not the edge. `CrossingUnread` named loop and edge. If the edge should still be named on a straddle, that is a field on the escalation or a row per reader. It is a refusal-text matter and not a fault-class one. I did not check what `diag` already carries.
- *The recourse text.* For a steep straddle on a coarse parametrization, tightening ε does not help. `InBand`'s doc says a reader of the diagnostics tells the two kinds apart (`geom_core::ladder::in_band`). I did not check that `k_stats::straddle`'s `Indeterminate` from an `f64` reach is classified as the enclosure kind and not the margin kind. If it reads as a plain in-band margin, the user is told to tighten a tolerance that will not help. Worth a row.
- *PR 9176's rows change class.* The two-halves and shallow-stretch rows in `ruled_region_rows.rs` now assert `CrossingUnread`. Under the section side on the reach they become in band where the reach straddles the section's bound, or decided where it clears it. Mutants M7 and M8 need restating.
- *One spelling.* B's count of two spellings is right. `Along::decide_every`'s `Neither` becomes `Unsettled::Reach` and then blocked, while `decide_reaching` makes the same event a straddle escalation. The edge's own span ends (`clear_of_ends` → `PlaceWhy::Reach`) are the same event in `geom-brep`. Whether those should also become escalations is outside this unit. It belongs on `the-crossing-reach-left-second-homes`.

**On B's premise (no wrong answer in the measured case).**
- I accept the arithmetic for `far_spline` and did not re-derive it.
- It makes the brief's sentence "two scalars the door could equally have stored" wrong for that fixture, and the item's "measured" flip a refusal-not-needed, not a wrong answer. The item's priority may want revisiting.
- It does not weaken the design. The path stores nothing and asks about the model's root, which the reader knows only to the bracket.
- It suggests a tighter reach the door could state for a steep crossing: the band's zero divided by the sine about a candidate that reads on. That is an optimisation for later and not part of this unit.

**Where I still differ from A, mildly.**
- A's table grazes when a bound lies within the band at one end of the span, and blocks when both sides are past the band. By the reading above, the second is in band. For the first I prefer the straddle, but a graze is sound.
- A's finding that the leg-across-edge arm reads the leg's end twice (the span's end rule in `meet`, then `short_of_end` in `offer`) is real and solved-root only. The recommended state should make the path's reading the only one, as A says.

**Unchanged from my first report (still unchecked).**
- The signed analogue of `decide_reaching` for a leg's advance.
- `Along::metres` needing `Bounds` under `ScalarLanes`. B notes the `no-extra-real-bounds` gate may bite.
- A round leg's wrap at the start, and its per-metre bound near the axis. A gives `R ÷ (R − r)`.
- `spline_crossings` charging half a bracket about a candidate that may be a bracket end.
- `Place::point()` and `Place::value()` being public and bare. B has the same lean.
- `landings`' window-middle arm. All three lanes name it.

**Does anything need Ev?** In my view, no.
- No ratified text changes.
- The straddle's class is settled by `RayFault`'s existing doc, not by a new choice.
- The user-visible change is that fewer crossings refuse, and that a straddle reports as in band instead of as an unread spline crossing.
- The three lanes' remaining difference (a graze or a straddle when one bound reads exactly at an end) changes no verdict.

If the orchestrator's procedure sends every reconciled fork to Ev regardless, the `For Ev` section above is written to stand alone.
