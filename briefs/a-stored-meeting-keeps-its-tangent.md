# Unit: every meeting a body stores keeps its tangent, a touch included

Rows, both P1: `work/scalar/stored-beside-reads-a-huge-tangent-off-a-touch-at-a-dual-over-f64.md` and `work/scalar/other-arms-split-at-a-boundary-meeting-with-a-zero-tangent-at-a-dual-over-interval.md`. Common brief: `briefs/implementer-common.md`. Branch `scalar/a-stored-meeting-keeps-its-tangent` from `origin/main`, once PR 10047 is in it. One PR for both rows.

**What is wrong.** A parameter that `curve_pair::meet` finds is stored in a body as a split. At a dual its tangent can be lost on the way, and whoever asks for a derivative reads "this does not move" with no refusal. PR 10047 gave one arm a door that reads the tangent back (`curve_face::stored_beside`). Three arms still store what `meet` gives. They were left because they read touches by design, and at a touch the door divides by a rounding error at `Dual<f64>` and answers about −2·10¹⁵.

**What is wanted.** Each of these is right at `Dual<f64>` and at `Dual<Interval>`:

1. two curves that cross;
2. two curves that touch, where the model keeps the touch (two rims tangent on the ruling their walls share, a touch on a glued line);
3. two curves that touch at this pose only. **The answer is the tangent with the touch held** (corrected 2026-12-23: this brief first asked for a refusal). ERROR-DESIGN E4: the derivative is of the body that the build gated, at fixed topology, and is good only where a certificate says that the topology holds. E9: a derivative decides no topology and never refuses. So no rate of parting is read.

No answer at `f64`, `Probe`, `Interval` or `Sym` may move.

## Decide where the tangent is kept, before you build

These are candidates, and none is a decision. Say in the PR body which you took and what broke the others.

- **At the source.** The closed form's own candidate carries its tangent at `Dual<Interval>` too: it is the polish (`pair_held`) that drops it when an enclosure sends the iterate through `from_computed`, and the walk's witness that never had one. If `meet` handed out each meeting with its tangent, no arm would need a door, and the two that have one could lose it. What would the tangent of a polished value be, if the value moved and the tangent did not?
- **A fact beside the meeting.** `meet` says how the parameter was found, and the door leaves alone the ones whose tangent is known to be right.
- **At the door.** The door decides that the two curves are parallel, and not that a number is zero.

**Settled 2026-12-23: at the source.** `meet` hands out each meeting with its tangent and its value untouched. What a meeting's tangent solves is chosen for each candidate, by whether the band decided a double root of the two curves in one plane. It is not chosen by `Pose::Tangent`, which also names a conic touching the other's plane, and which leaves out a touch found beside a crossing (`Pose::Generic` in `subdivided`). Where the divisor has no bound, the tangent is handed on as not real, and nothing refuses (E9, and the last line of DUAL-DESIGN DL6).

**Stop and tell me** if the one you want needs a band, a lever arm or a tolerance that is not already in the code for this question, or if case 2 cannot be answered at `Dual<Interval>` and would refuse where a body is built today. Either is a design question. Send me the measured poses and your recommendation.

## Done when

- each filed arm (`carrier_cross::boundary_crossing` for `lying_on` and `interior`, `reduce::touch_on_glued_locus`, `slit::crossing_named`) has a row that runs *that arm* at a dual and reads the stored parameter off the body, against the closed form. The filing unit read these arms and did not run them, so first show the fault on each;
- the touching circles of the first row's table have a row, at both duals;
- a line or conic edge that touches a line or conic boundary edge of a spline face gives at `Dual<f64>` what it gave before PR 10047;
- a meeting at the middle of a span is right at `Dual<f64>` (the first row's second table);
- each new row reddens under a mutant that you name;
- the PR body lists every place that stores a parameter `meet` found, with what each does now.

Letter M: one reviewer, a full review, on the frozen head you report. Both rows stay open: I close them.
