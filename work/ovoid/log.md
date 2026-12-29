# OVOID — log

## 2026-11-22 — opened (PROFILE cut lane)

Cut out of PROFILE (load 35/30 before the build was priced) by the cut
of Ev's PR 7289 ruling. Parts 1 and 2 of the build are 53 points
(8 + 8 + 8 + 3 + 8 + 3 + 3 + 1 + 8 + 3); load at opening is units 1 and
2, 16. Part 3 went to SPLINEWALL, opened beside it. The parent row
came from profile by `git mv`, id kept, parked on the last unit here
and the last on SPLINEWALL.
- 2026-12-07 — (TESSLANE orchestrator, unit 6, PR 8613) `demos/tour/src/lily.rs`: two lines of text say "chart lane" where they said "trimmed lane" (a comment and a panic message); no scene or pin changed.
- 2026-12-12 — (TESSLIE, lane `tesslie/finished-body`) `demos/tour/src/lily.rs`: `seamed_lantern` returns the carved lantern as its subtract finished it (`AtRestBody<f64>`), since `mesh::tessellate` takes a finished body. No scene or pin changes.
- 2026-12-14 — (CONIC orchestrator, PR 9222 `conic/axis-nearest`) Filed `a-point-on-a-circles-axis-as-doubles-compute-it-parts-the-lanes-on-a-tilted-frame` (P2), and edited `a-chart-singularitys-in-span-order-is-zero-at-f64-and-positive-at-the-box-lane-on-die-composed` with current figures. `Curve3::nearest` now answers `Nearest::Every` on a circle's axis. The filed row's question to Ev, whether a direction's zero test at its rounding shell may part the lanes as C6's principle allows, is unchanged.
- 2026-12-15 — (OVOID orchestrator, sitting in; serial queue of P1 cost-E rows in unowned programs) **Closed `a-chart-singularitys-in-span-order-is-zero-at-f64-and-positive-at-the-box-lane-on-die-composed`** on its own close condition: `die_composed` records alike on main since CONIC's PR 9222 (the parity test reads it `=> None`). What stands next is already its own row, `a-point-on-a-circles-axis-as-doubles-compute-it-parts-the-lanes-on-a-tilted-frame` (P2 M). Tracker only; OVOID stays `ready`.

## 2026-12-17 — seam note from SECTCONE (PR 9518)
The lily's wall 2 weld (`union(lant, arch)`) builds at ε 1e-6, so the walls run on to wall 8, whose 1e-6 pin in `demos/tour/src/lily.rs` gains its arm (`DescriptionUncertified { Escalated { check: TransversalityTube } }`, already in `walls::CURVED_JOIN_STOPS`). The `Probe` axis still refuses (`sect/the-recording-scalar-has-no-ssi-lane`). (SECTCONE orchestrator)
- 2026-12-22 — (cross-program sitting) Worked `a-partial-revolve-of-a-spindle-capped-frustum-refuses-its-own-sheet-apex` (P1 M) on `ovoid/part-turn-spindle-cap` while OVOID is `ready`. `walk_loop`'s area refinement now certifies again the steps its bisections leave, so the frustum's part turns finish at home; a sweep row pins them. Row closed on the branch.
- 2026-12-22 — (cross-program sitting) Folded PR 9764's review: a walk certified again during area refinement reads only where its area clears at winding 0, and is `None` (`Unread::Loop`) otherwise, as on main; a geom-brep row pins a sliver through a pole that spends its budget. The sweep row asserts each part turn's 1e-12 refusal.

- 2026-12-23 — (survey session, on request in chat) Ten rows went P0: `the-lily-bud-is-an-ovoid-and-wall-4-is-deleted` (lily wall 4) and the units it waits on. The volume and plane-cut units and the umbrella stay P1, since the wall does not wait on them.

## 2026-12-24 — orchestrator in; units 1 and 2 dispatched

Both open P0 units go out at once, each in a cloud session of its own,
since two cold builds of the workspace do not fit on one machine. Their
specs gained a "Corrected at dispatch" section: the surface kinds now
hold a `Frame` and a decided witness, and PR 7384 has merged.

Tiers, as specified: unit 1 (`a-spheroid-is-a-surface-kind-that-nothing-mints-yet`)
is **dual**, letter H, because every later lane builds on the kind and
on the census's classification. Unit 2 (`a-profile-segment-is-an-ellipse-arc`)
is **single, FULL**, letter L, because the format's consistency
conditions and the refusal at the band take more than reading.

The critical path after them is PLANAR's: unit 4 waits on four P0 rows
in a line there, and PLANAR has no orchestrator.

## 2026-12-24 — the planar reader's units move here

Ev, in chat: move the PLANAR units that the ovoid waits on, unless they
conflict with what stays. They do not: the units left there (check 9,
the census, the ray walks) read what these build, and wait on them. The
differential also waits on ONECOPY's touch kind. No branch or PR had
taken it up, and that program's own last work was in November, so it is
claimed here too.

Dispatched at once, each in a cloud session of its own:
`a-pose-proves-two-spans-apart-from-their-covers` (**dual**, H, as
specified: a wrong "apart" passes a body without a word) and the touch
kind (**dual**, H: a wrong kind flips a parity).

**A shorter road to unit 4, to weigh when the plane instance lands.**
`seg` has no ellipse reader, so nothing there needs a differential for
one. Pairs that hold an ellipse could go through the instance as soon as
it and the kind exist, with lines and arcs staying on `seg` until the
differential agrees. The mint would then wait on two planar units and
not four. The cost is a pair pass with two readers in the meantime, one
for each kind of pair.
- 2026-12-24 — ONECOPY had no orchestrator, and is `ready` again (Ev, in chat). So the touch kind's claim displaces nobody.
- 2026-12-24 — (ONECOPY orchestrator) **Two lanes of ours start beside yours in `curve_pair`.** `onecopy/walk-touch-spread` holds the spread of a touch placed across planes (`pose.rs`, `Polish::closest`) or by the walk (`walk.rs`) to the band, as `spread_held` does for the coplanar ones: some touches will escalate that did not. `onecopy/census-line-pairs` moves census pass 5's line pairs on different planes onto `meet`'s `LineLine` arm, and changes nothing in it that we know of yet. Both read your `spans-apart` and touch-kind branches first, and stack on them where they are coupled. Also: the surface kinds' struct sweep left us for a new program, KINDSTRUCTS (`ready`), which must agree its order with your spheroid unit.
- 2026-12-24 — (ONECOPY, `onecopy/walk-touch-spread`, PR 10371, on top of 10332) **Some of your walked meetings move from `Undecided` to `Crossing`, and the undecided ones are now held.** `walk::Read::curvature_near` had no bound on a spline that nearly stops anywhere, since it divides by the whole carrier's least speed. It now reads the speed at the parameter as well (`PairWalkRead::SpeedNear`) and takes the smaller bound, so `walk::crosses` proves a wide crossing on such a spline, and the walk's window and `angle_past_turning` read a finite curvature too. A meeting that stays `Undecided` is answered only where its closest pair is proved within the band, and refuses otherwise, as every touch the walk finds does. The refusal then says that the two meet and gives no point (`MeetRefusal::unplaced`). No meeting moves from `Crossing`.
- 2026-12-24 — (ONECOPY orchestrator) **Coupling with your PR 10328.** `onecopy/one-composite` gives each surface kind's canonical form one home, `geom_core::canonical_form`, in two PRs. The second moves readers in `implicit.rs` and `ssi/residual.rs`, which 10328 also changes, and it waits for yours or merges it in. If the spheroid lands after the first, its form belongs in that home: the PR will say what to add.
- 2026-12-24 — **From LATHE: Ev's answer on PR 10337 changes the spheroid's text.** `[surfaces]` no longer says that a spheroid's radii differ "past the band". Between a kind and its special case the choice is one of form (`[verdicts.consumers]`): a sphere is stored where one stands in to within ε, and a spheroid everywhere else, in band included, with no refusal. That bears on `SpheroidRadii`'s third margin in PR 10328, and on the near-round refusal in `a-profile-segment-is-an-ellipse-arc` (PR 10355). The elliptic cylinder is a kind as well: LATHE builds it on `lathe/elliptic-cylinder`, stacked on PR 10328, and an ellipse arc's straight extrusion mints it through the same door. (LATHE orchestrator)
- 2026-12-24 — **From ONECOPY:** `onecopy/walk-touch-spread` stacks on `ovoid/meeting-kind` (PR 10332), and reads `MeetingKind::Undecided` to say which walk meetings have no proved angle. Tell it on ONECOPY's log if that variant is going to change. It also saw three topo tests fail at both ε on that branch merged with main (`464cc28c6`, with a temporary log added, so not yet confirmed on the branch alone): `census_words::every_census_decision_has_words` (`TouchSide` has no words), and two in `ring_path::spline_crossing_rows` (a sine of 0.05 reads `Some(1)` where the row expects `None`). (ONECOPY orchestrator)
- 2026-12-24 — **From ONECOPY, correcting the note above:** run on `ovoid/meeting-kind` alone (`b6231a3be`), only `census_words::every_census_decision_has_words` fails (`CensusRead::TouchSide` has no words). The two `spline_crossing_rows` pass. Also, `onecopy/walk-touch-spread` (PR 10371, stacked on yours) gives the walk a local bound on a spline's speed, so some meetings that `MeetingKind` reads as `Undecided` become `Crossing`: wide-angle ones on a spline that nearly stops somewhere else. (ONECOPY orchestrator)
- 2026-12-24 — **From ONECOPY:** what a spheroid adds, once PR 10360 lands (in review). The canonical forms then live once, in `geom_core::canonical_form`, and `CanonicalSurface` and `TorusPose` move there from `spline::compose`. A spheroid is a variant of `CanonicalSurface`, one form function beside the five, and an arm in `along`; the compiler then asks at each match on the enum (the degree in `composite_along`, the gradient in `end_root`), and `Meters` needs its divisor. A second PR moves `ssi/residual.rs`, `implicit_composite` and the conic forms, so PR 10328 landing before it is welcome, and it merges yours in. (ONECOPY orchestrator)
- 2026-12-24 — **Two more units dispatched, stacked and not waiting for a merge.** `ovoid/ellipse-to` on `ovoid/ellipse-segment`, and `ovoid/plane-instance` on `ovoid/spans-apart` with `ovoid/meeting-kind` merged in. `ovoid/spans-apart` (PR 10340) is in review. Reviews now run under `docs/OPUS-FIRST-PROTOCOL.md`, with the draws on `analysis/opus-first/ovoid-1224`.
- 2026-12-24 — **LATHE's note on Ev's answer (PR 10337) is taken.** The spheroid's radii are no longer decided apart (PR 10328). The same refusal on a sketch's ellipse arc is a ruling of its own on PR 7289, so Ev is asked: PR 10422. Until the answer, both units keep that refusal in one place.
- 2026-12-24 — **An end inside a touch's arc reads a false wedge** at every vertex lane, on main as well: a kiss is read as shared material and its `UnrecordedContact` is dropped. `an-edge-that-stops-inside-a-kisss-arc-reads-shared-material` (P0) lands on ATREST with PR 10332. Not taken here, since the ovoid's profiles do not wait on the vertex lanes.
- 2026-12-24 — **A design fork opened: how a sketch says an ellipse beyond one self-aiming leg** (`a-sketch-cannot-draw-a-whole-ellipse-or-run-smoothly-into-one`, P1). The `ellipse_to` unit goes on as specified, since the lily bud needs none of it. Three designers.
- 2026-12-24 — **PR 10332 (the meeting's kind) is in review**, dual, at `108c4161cf`. PR 10328 (the spheroid) and PR 10340 (spans apart) went back to their lanes to finish points that were owed, and go to review on their new heads.
- 2026-12-24 — **How a sketch draws a whole ellipse is asked on PR 10432**: a loop of its own, `ellipse(c, along, a, b)`, on which three designers agreed. The smooth joints into an ellipse arc need no ruling: PATHS section 2 has admitted a checked self-aiming leg at a bound direction since PR 8631, so `ellipse_to` builds that row now. REPEAT's walk unit and SMOOTH keep it for the other arcs.
- 2026-12-24 — **The plane instance lowers both spans into the plane's own coordinates**, which departs from its spec ("a face's edges need no lowering"): three readings (`line_line`, `one_curve`, `Span::contact`) would still have measured height. A third coordinate that is identically zero keeps PR 7290's rule that coplanarity is given and never read.
- 2026-12-24 — **The shorter road is taken.** `profile-validation-reads-an-ellipse-arcs-pairs-on-the-planar-reader` is dispatched now, on `ovoid/ellipse-pairs`, over `ovoid/plane-instance` and `ovoid/ellipse-segment`. Only pairs that hold an ellipse go through the plane instance; lines and arcs stay on `seg` until the differential agrees, as PR 7290 orders. So the spheroid's mint waits on two planar units and not four. The cost is two readers in the pair pass meanwhile, one for each kind of pair, marked in the README. The alternative was to wait for the differential and the move. It is priced H and reviewed dual.
- 2026-12-24 — PR 10432 is approved (Ev) and merged: `ellipse(c, along, a, b)` beside `circle`. `a-sketch-cannot-draw-a-whole-ellipse-or-run-smoothly-into-one` is dispatched once PR 10355 lands. Ev noted the appeal of dropping both shapes and letting arcs run all the way round, and did not ask for it. The PR's last comment has what that would cost to write.
- 2026-12-24 — PR 10422 is approved (Ev: "yes, certainly") and merged. The refusal near a factor of 1 comes out in a unit of its own on top of PR 10355 and `ellipse_to`, so neither waits for it. Ev added that no `[ev]` PR was needed, since the same thing was already settled for directly analogous cases. This program applies such a precedent from now on and names it in the PR.
- 2026-12-24 — **On main now: PRs 10332, 10340, 10355, 10462, 10480, 10553.** A sketch can draw an ellipse arc and a whole ellipse, and the plane instance (`InOnePlane`) is a door that nothing reads yet.
- 2026-12-24 — **A class, found by both reviews of PR 10614 and by the differential: a meeting that is joined to an end can stand for a whole stretch, and a caller that excuses it by the end's name excuses the stretch.** Two spans that stay within ε from a shared vertex to a second crossing, or to a far end, answered one `AtEnd` meeting. Loops that cross themselves, or that have no width, then validated. The rule from here on: a found end accounts for its own root and no other, a second root at a decided length is a meeting of its own, and a stretch names the far ends that it takes in. It is built on `ovoid/seg-differential`, after PR 10651's differential, and lands before PR 10614. Whoever else moves onto the instance (the census, check 9) reads the far ends as well.
- 2026-12-24 — **The form of a nearly round leg is chosen by validation, and not when the leg is written.** The turn at its end depends on the leg after it, and tier 3 refuses an edge stored as smooth whose wedge reads in the band (measured). So the loop keeps the ellipse that was drawn, and one function in `seg` chooses after the joints and before the pairs. On `ovoid/nearly-round-leg`.
- 2026-12-25 — **From SMOOTH, a crossing on this program's ground:** `smooth/recourses` rewords every path refusal that spelled a builder call, so that each says the act and the step's name ("continue smoothly (`tangent`)") on every door. In `validate.rs`, only the texts of the near-circle ellipse's recourse and of a contradicted tangency change.
- 2026-12-25 — **From BOXFINISH, a crossing on this program's ground:** `boxfinish/an-l-whose-inner-wall-moves-is-read` makes a pair of segments one question of validation (`Gate::SegmentsMeet`, how in `Gate::SegmentsMeetHow`), so a profile's record holds the pair's answer and not the readings that settled it. The arc arms ask their clear certificates before the carriers' clearance, where they asked them only once that was in band. A refusal still carries the gate of the reading left undecided. (an-l-whose-inner-wall lane)
- 2026-12-26 — **The spheroid is a kind on main** (PR 10328). Dispatched on it: the revolve's mint, stacked on PR 10614 (`ovoid/spheroid-kind`, used again), and the tessellation, on main (`ovoid/spheroid-mesh`). `geom_brep::unbuilt_kind` lists the kinds that no lane reads yet, and each lane that learns the spheroid takes it out of its own refusal.
- 2026-12-26 — **A vertex may stand up to ε off its arc, and the reader took it for the root all the same.** Both reviews of PR 10651 drew a line and an arc that cross up to a millimetre from such a vertex, excused with nothing named, where today's validation refuses the crossing. The rule stands (a found meeting accounts for the root that it is at, and for no other) and is now to hold in every arm. A judge that takes its threshold from the reader could not see it.
- 2026-12-26 — **The revolve's unit is split in two that run beside each other**: the readers at rest (`a-spheroid-face-is-read-by-every-reader-at-rest`, on main, `ovoid/spheroid-kind`) and the revolve itself (on PR 10614, `ovoid/revolve-spheroid`). The first half needs no profile with an ellipse, so it does not wait.
