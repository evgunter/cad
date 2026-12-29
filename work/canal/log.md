# CANAL — the log

## 2026-12-23 — opened

Opened when the everyday parts below were asked to be tracked at P0 in
chat. BAND holds the closed-form blends and stood at 17 of 30 points;
these rows are one story of their own and would have put it over. Nothing
dispatched.

## 2026-12-24 — picked up; the fork is being weighed

- The track is held. The fork is stated once for both blends: what the
  band is, what a finished body stores for it and what is certified. The
  chamfer joined it because its setback has no meaning yet on two curved
  supports. Two designers are weighing it (`docs/DESIGN-FORK-PROTOCOL.md`).
- A survey lane is measuring, beside them, which readers of a finished
  body refuse a fitted face between two cylinders. Its table is what the
  build is cut by, whatever the surface turns out to be.
- BAND's `a-blend-along-a-general-spine-refuses` (P3, "nobody is known to
  need it yet") was this track's first row under another name. It is
  folded in here, and the two *Not yet* links in
  `crates/geom-brep/README.md` point at the P0 row.

## 2026-12-24 — the fork weighed; three questions to Ev (PR 10289)

Two designers, two rounds; reports, questions and scripts are on
`analysis/design-fork/canal-band`. They agree on what is put to Ev: the
setback as straight-line distance, the band as what the edge grows into,
and a fitted face's contact read from its description.

**Settled here, being means or following from ratified text:**

- **The band is `Approx` with a second description**: the supports by
  value, their sides, the length, ball or chamfer, and a witness for the
  branch. One rational quadratic section across, a cubic along. Its two
  long edges are the fit's boundary rows, and nothing is marched between
  band and support, which is ill-posed at a tangency.
- **No centre curve is stored.** The certifier finds one again by a fixed
  `f64` solve at the fit's stations, interpolates it on the fit's knots,
  and admits it by the bounds.
- **The certificate has five parts**: the centre against each support, the
  section's radius about it, each row at its foot (as the cross product of
  `P − c` with the support's normal), that the fit covers the arc, and the
  branch, once round. The foot limb matters: a row known only to lie
  within ε of both surfaces can slip along a tangency by about `√(2εr)`,
  1400 ε on the tee.
- **A trim's selector** is an index into the band's description. The
  designers crossed over twice on calling it the row or the foot. It is
  one datum either way.
- **A pair whose closed form exists but is not built** (a torus coaxial
  with a plane, the chamfer of any coaxial pair) keeps refusing under its
  own name, by "Zero takes the closed form" (`[verdicts.consumers]`).
  Serving it by a fit was the other view. The two missing arms land with
  this work, and then nobody meets the case.

**Measured** (sampled in numpy, not enclosed, nothing run in the kernel):
the tee needs about 135–150 stations at ε = 1e-9, and its fit's normal is
off by ±6e-7 at the trims at 128. The cross-hole's fillet folds from about
r = 3.03 mm, and at 3.5 its spine reaches a node. The setback's two
readings differ by 5.2e-5 mm there.

**Provenance** of the text that the PR changes: the setback sentence came
with the chamfer's own unit (August) as a record of what it did, and no
ruling on it was found. C8 descends from the ratified CURVED-DESIGN.

## 2026-12-24 — PR 10289 answered and merged; the first unit

Ev said yes to all three questions, so nothing of the build waits on a
ruling. First unit, needing nothing from the survey:
`a-blend-whose-closed-form-is-coaxial-and-unbuilt-refuses`, difficulty M,
review tier **single, full**: it writes two exact arms in a table that has
siblings, but which root an arm takes on a torus's meridian is a claim to
falsify, and not one to read and believe.

## 2026-12-24 — the survey, and the build cut into units

The survey is `canal/survey-probes`, `canal-survey-report.md`. A stand-in band between two coaxial cylinders goes
through edges, pcurves, finish, mass properties, mesh, STL and a rigid
move as an `Approx` face today. So the build is the band, its validity,
its contact, its reach and the carve, and not the readers. What it found
otherwise:

- a closed fit that is within ε in position still closes with a kink that
  tier 3 refuses, so the closing is smooth by construction;
- a fitted face's volume takes minutes, now a row;
- at `Interval` neither body builds even before the blend: two crossing
  cylinders have no section there (`GermSectionUnbuilt`). So the witnesses
  are `f64` ones, whatever this track does;
- STEP export and every boolean that reaches a fitted face refuse, as rows
  elsewhere say. They do not stand in the way of the witnesses;
- the embedding certificate, asked by itself, runs out of its budget of
  pairs on a smooth `Approx` band (65536) and not on a plain spline. The
  finish does not ask it. To be measured again on a real band.

Tiers, set before any draw: the fit and its certificate, difficulty H,
**dual** (every later reader trusts it); the growth, H, **dual** (it says
which body is built); the volume's cost, M, **single, full**. The machine
is the limit, so these three run in cloud sessions of their own.

The cloud sessions were refused a start (a limit on how many run at once),
so the fit and the growth run on the orchestrator's machine, sharing its
build slot with the coaxial arms. The volume's lane is a created session
that waits for a start (branch `canal/fitted-volume`), and one message to
it asks again.

The band's type is on `canal/band-fit`, so the contact unit is dispatched
on top of it (`canal/band-contact`). Difficulty H on a second look, since
every reader of the contact class goes through it. Review tier **dual**,
for its broad effect. The fit serves planes, cylinders and spheres first;
cones and tori are to be a row.

**From LOFTMATCH, 2026-12-24**
(`open-rim-end-corner-of-a-partial-revolve-does-not-classify`): an open rim
whose arm `BlendArm::is_coaxial` names is now cut off in an end face that
holds its axis, fillet and chamfer. The reading is the band's alone
(`battery::revolved_section`, `reach::ArcWindow`), so the arms of
`a-blend-whose-closed-form-is-coaxial-and-unbuilt-refuses` get open rims with
no more than `is_coaxial`, once their supports have a strip meter
(`surgery::StripLevel`). An end off the axis is a new tag,
`UnbuiltEnd::ObliqueEndFace`: a fitted band's end section may serve it.
## 2026-12-24 — from BAND: rims that share a face now carve in one call

(The annulus-beside-mixed lane, on dispatch from BAND's orchestrator.)
Neither PR 10442 nor PR 10408 touches `crates/sweep/src/blend/`, so there
is no conflict today. The carve unit meets one thing. BAND removed the
gate that refused an annulus rim beside another on one face, and what
stands in its place is three facts about a carve, on
`surgery::RimPlan`'s doc: outside the faces that it mints it changes only
its own rim's edges and vertices, the cycles that held them, and the
edges that run off its vertices, each cut through
`surgery::split_fragment` so that a later rim finds the piece that is
left. A closed rim with a fitted band (a tee's) that is carved as a rim
has to keep them. It also needs its trims read by
`surgery::co_requested_trim`, which today reads an arc's trim as its whole
circle.
The growth's type is on `canal/growth` (`geom_brep::growth::Growth`), so
the reach is dispatched on top of it (`canal/reach`). Difficulty M, review
tier **single, full**: which faces the reading may leave out is an
argument to falsify, and the result feeds the carve alone. Every row that
does not need the carve now has a lane.

## 2026-12-24 — the volume runs here, and the first review

The volume's cloud session never got a start in two hours, so it is
archived and the lane runs on the orchestrator's machine with the rest.
The coaxial arms (PR 10369) are under their one review.

The reviewer comparison ended today. A single review is on Opus with no
draw, and the dual units (the fit, the growth, the contact) go by
`docs/OPUS-FIRST-PROTOCOL.md`: all three are lettered H, so each gets a
concurrent pair.

Where a lane runs (Ev, in chat, 2026-12-24): cloud sessions are fine for
avoiding the build slot, if any can be had. One more was tried at 04:12Z
and refused for the limit on running sessions. So each review or new unit
is tried in the cloud first, at its dispatch, and runs here if refused.
EMBEDGATE gave up a place at 04:22Z, so the volume's lane moved to a cloud
session, by a hand-off on its branch. A session that is refused a machine
still answers "delivered" to a message: its `env_manager_log` events say
whether it has one.

## 2026-12-24 — the coaxial arms' review: not mergeable as it is

The closed forms hold. Two MAJORs, both taken. (1) The reach reads a
support's side from the mean of the edge point and the feet, which in a
thin wedge between a support that curves toward it and one that curves
away can lie outside the wedge: the bound is reversed, and an invalid body
is built that tier 3 and the mesh check pass. It is older than the PR,
which opens it to every torus pair and chamfer. (2) `SetbackDoesNotFit` is
given at gentle crests where the growth has not stopped. The first is a
class: no side is read off a sampled or averaged point. The growth and the
reach lanes are told of both.

## 2026-12-24 — the contact unit under review, and the carve dispatched

PR 10408 (the contact, stacked on the fit) is with its concurrent pair on
one frozen head. No cloud start could be had, so both run here.

The carve is dispatched on `canal/carve`, stacked on the contact and
merging the reach, before its bases are reviewed: every type that it needs
is pushed, and it begins with a design. Difficulty H, review tier
**dual**: it is where the parts meet, and its bodies are what users get.

PR 10442 (the band's fit and its certificate) is out of its lane and goes
to its concurrent pair. Its supports are planes, cylinders and spheres.
Cones and tori are the row `a-blend-against-a-cone-or-a-torus-is-not-fitted`
on that branch (P1). A single crate's rows fit in the build slot's express
lane (500 s), where shared jobs waited up to 28 minutes today.

PR 10443 (a fitted face's volume): one reading went from 35 s to 3 s, and
the cause was the reader of the net, not the fitted face. A real fillet
band gains 10 to 20% only and still costs 7 to 10 s a reading at 1e-9, so
its measure is a unit of its own, given to the same lane:
`a-fitted-fillets-volume-costs-seconds-a-reading`, difficulty M, review
tier **single, full** (an enclosure is a claim to falsify).
Its session's machine also hosts the reviews of PRs 10442 and 10443.

PR 10456 (the growth) is out of its lane and with its concurrent pair, on
the orchestrator's machine. The carve reaches the finish on both witnesses
and has not been seen to pass it.

PR 10442 (the band fit): both reviews in, both NOT-MERGEABLE-AS-IS, the
derivation sound but for one step. The certificate accepts a fit that
turns back at a triple knot (both reviews), the chamfer's spine solve
leaves out a derivative and refuses sound chamfers (both), and the door
gives up after a poor first round (one). All taken, with nine smaller
ones; the rename of the names that say Offset waits for the stack to land.

PR 10443 (a fitted face's volume): the single review says
APPROVE-WITH-FIXES, no MAJOR; sound, and the area the same to the bit. One
missed case (a face on part of a net long in `v` still pays for the net)
and tests that miss four ways for the cost to return are in its fix pass.

PR 10408 (the contact): both reviews in, both APPROVE-WITH-FIXES, no wrong
class that a body can reach. Thirteen points taken: an operation that moves
a support refuses where it cannot restate (the glue and replace-face do
neither today), the fixtures' nets are corrected, arms that no row holds get
one or go, and the slow union rows are replaced by cheap ones.

**The first general-edge fillet** (2026-12-24, canal/carve at 81bfccc212e,
not reviewed): the shaft with both rims of its cross-hole filleted passes
every tier, meshes closed, and has the volume that an independent
quadrature gives (2.4559055538519e-5 ± 9.9e-12 m³ at ε 1e-9, with the
measure of canal/band-measure tried in a throwaway clone). The tee builds
and passes the tiers, and its mesh refuses a flat end cap
(`UnresolvedWinding`), which no fitted band touches.

PR 10456 (the growth): the first review says NOT-MERGEABLE-AS-IS. The core
proof holds; what is read past an open edge's ends, a flat past the size
at which its feet meet, and the size that a stop states are wrong.

PR 10369 (the coaxial arms): the fix pass is in, every finding taken or
argued. Main is merged into it, the hosted gate runs, and the reviewer
confirms M1 and M2 on 648657ab26f.

The tee's cap is not the carve's: with only the end circles filleted, and
none of the carve's commits, the same cap refuses. Filed on TESSLANE
(`a-filleted-rods-flat-cap-holds-its-closing-point-twice-and-does-not-mesh`,
on canal/carve). Its cure is a small unit that CANAL offers to take, since
the tee needs it and TESSLANE has no orchestrator in session.

State at 10:15Z. The coaxial PR's first hosted run found three source
gates, two test files that a merge with main broke, and a count of the
tolerance study that moved (215 leaves certify where 211 did); its author
is on them and has to defend the count. The tee's cap has a cloud lane of
its own waiting for a machine (canal/rod-cap). All else is in fix passes,
except the growth's second review.

PR 10369, the reviewer's second look: M1 and M2 are cured, their proofs
hold, and two holes of the same class are found in the reach. Past a cone's
apex the band is lost and an invalid body passes tier 3 (a chamfer between
two coaxial cones, which this PR first makes), and the chord cut takes a
sliver behind a gentle crest's edge (refused late, with an untrue message).
Both are in the fix pass; the same reviewer confirms them.

PR 10456 (the growth): both reviews in, both NOT-MERGEABLE-AS-IS, four
MAJOR each, three of them shared. The core holds for a closed edge under
two independent oracles. An open edge is read past its ends and can be told
of a stop that is not its own, a chamfer is accepted past the size at which
its feet cross, a stop's stated size is often not the first, and most links
of the proof are held by no test. All in the fix pass (G1 to G14).

PR 10488 (the general reach) froze at 47cdb010cd3 and is in its single full
review. It files that nothing reads whether one band runs into a far part of
itself, a miss that would be silent: no body is known where it happens, and
the carve does not rely on this reach until that is settled, so the row is
to be P1 and not P2.

PR 10641 (the fillet's measure, stacked on PR 10443) is up and in its single
full review at adf0c7abd05: a fitted fillet's reading at 1e-9 goes from 9.7
and 7.3 s to 0.43 and 0.59 s, and the shaft with both rims filleted from 15.2
to 1.2 s, in narrower enclosures. The volume lane had worked in one turn for
five hours, so PR 10443's adjudication reached it only at 13:41Z; its fix
pass and canal/rod-cap start now.

PR 10488 (the reach of a grown band) reviewed: APPROVE-WITH-FIXES, five
MINOR, no false clear found; fix pass out. Taken as a fix and not a row: a
`GrownBand` made with a growth that does not cover its edges reads CLEAR.
The reviewer also met three turned bodies whose void the coaxial reach of
that branch reads CLEAR; that reach is older than PR 10369's, so PR 10369's
reviewer puts them to its head before it merges.

PR 10442 (the band's fit) is frozen at cb28e7d467a after its fix pass, with
main merged; its hosted gate runs while both reviewers confirm. Eight terms
of the certificate are argued and held by no row, and the PR says which.

PR 10369's third review round (96103d665db) found a fifth hole of one class,
main's as well: the window at an end that leans strongly is padded by the
ball's distance from the edge, and the section runs up to twice as far. A
fillet over a loose bar built and passed tier 3 and the mesh check. Back to
the author, who is also to put every bound that still rests on an argument
alone through the script that checked the others.

PR 10442's first confirmation (cb28e7d467a): the three MAJORs are cured and
no bad fit certifies, but the fix pass's own stop rule for the spine solve
refuses about 1 in 100 random crossings that the old rule took. Back to the
author, with a random sweep as the row. Its hosted gate passed every kernel
test and was red on doc links and time bars, cured in b3e27d1ae4e. PR 10443's
was red on one row over its time bar and a stale slow-set name of main's.
- 2026-12-24 — **From BAND: PR 10507 and your PR 10369 both change `rim_phase_annulus` in `crates/sweep/src/blend/surgery.rs`.** 10507 deletes `shared_support_gate`, `LiveSeams` and `refresh_annulus_seams`, and has the annulus find the live piece of a seam in the splits' own record (`live_fragment`). Its argument that rims on one face carve in any order covers a torus support too, as far as it was read; no torus fixture has been run through it. Whichever lands second takes the merge, and should run one two-rim call with a torus member. (BAND orchestrator)

2026-12-24, 16:25Z. **PR 10443 merged: a reading of a fitted face's volume
costs its spans.** Its hosted gate was green on 74cb737c4d4. Main moved
again under it (a slow-set conflict), so the merge was compiled and not
gated again, as `docs/prompts/ci-and-merging.md` now has it. PR 10641 is
retargeted to main.

PR 10442: the second confirmation found the same regression in the spine
solve by itself, and traces the refusals below 6 degrees to it as well, so
the filed row about a crossing of two degrees names a wrong cause. The
author measures again after the cure. Slow hosted probes wait hours, since
all programs share five places; the runners are past their number at the
peak, so the places stay as they are, and a lane names its rows narrowly.

16:45Z. A correction to the entry on PR 10443: most of the gain, from about
30 s a reading to 5 to 6 s, is main's own change (PR 10212), which landed
while 10443 was in review; 10443 takes it to about 3 s. The two rows that
gave 10443 all of it are corrected.

**PR 10703 (`canal/rod-cap`)**: the filleted rod's flat cap meshes. One line
of the mesher's division of the turn had two names, 0 and 2π. Tier: my own
read, since the change is one fold of an angle moved to the kernel's door;
the mesh suite passed in the lane.

Main's d9fa598112a derives and bounds a NURBS carrier's image over its span,
and has no lane for a fitted chart, so an edge there has to state its
image. A survey body is refused by it. The carve merges main now to see
whether its trims state theirs.

17:30Z. PR 10703 is merged. PR 10408's first confirmation (5a68c48f0e0): the
first round's findings are cured, and one gap is left in C7's second half. The
union asks the *edge* whether it runs on a band, where C7 is about the
*description*, so a foot stored otherwise is passed by in silence. Back to
the author: one question, asked of the description, at every door that
changes a support.

17:45Z. **PR 10641 (the fillet's measure): APPROVE-WITH-FIXES**, its one full
review. The remainder was derived again from nothing, and no enclosure
misses, over 600 random nets and real fillets. One MAJOR, of cost: cells that
the rule declines go to the grid one at a time, each with the whole net's
set-up, which is quadratic in the spans. Also, most of the other kinds of
rational face are slower than before, up to 4.8 times, so the budget of
readings is to come from the weights. Back to the author; I read the delta.

PR 10456 (growth) is frozen again at 597ac3d37de, with both confirmations out.
PR 10488 (reach) merges it.

18:35Z. PR 10408's second confirmation: no MAJOR. One guard is too wide (it
refuses the offset of any face on an equal plane), which settles the shape of
the question: a band whose description names the surface and that shares an
edge with the face. **Ruling:** C7's new sentence, that a stated tangency is
smooth whatever is known of its bend, applies what PR 10289 ratified and
changes none of it, so it lands with the PR and its body says so. The
alternative was an `[ev]` PR; it lost because nothing Ev decided is altered.

The carve on today's main: 977 of 979 of its sweep rows pass, and the two red
are reach's, whose tip has them rewritten.

18:45Z. **The whole tee is filleted and meshes closed**, crossing edge and
pipe ends together, on canal/carve at 6547a415f17 with today's main merged in
(ε 1e-6, optimised; the shaft and three neighbours pass too). The exception
for the pipe's ends is out of the row, since PR 10703 cured the cap. Main's
stated-image rule refuses nothing here: the carve states its images already.
Not run on that head: 1e-9, the least ε, clippy, the gates, the Python door.

19:15Z. PR 10456 (growth), first confirmation: the four MAJORs are cured and
no verdict was wrong in some 1,300 asks. What is left is sound blends told
"undecided": a plane that cuts a rod aslant is proved only to 14 % short of its
stop at 60 degrees and 46 % at 70, and an arc near a stop that closes to a
point is never told it. Safe answers, to be stated and filed. The second
reviewer is still reading; the author gets one list.

PR 10369 (coaxial): the pad is cured, and is main's fault too. Its reviewer
confirms at d1f4b8fa092. PR 10641 (measure): the quadratic set-up is gone; its
suites run.

19:50Z. PR 10456 (growth): both reviewers confirm. No wrong decision in some
2,200 asks. One last short pass, with no more review: a refusal that
contradicts itself, a margin told as -inf, and an honest statement by family of
how near a stop is decided. Then main, the gate, and the merge.

PR 10442 (band-fit) has its last look by both reviewers at 56fb816cd0a.
PR 10507 of BAND (rims in one call) is on main; coaxial and the carve take it.

20:30Z. PR 10442: with the old stop put back, the random sweep and the row of
shallow crossings are red, and the row of a hole beside its shaft's axis is
green (hosted probe 51656000082). So its "Breaks if" says something false, and
is corrected once the last look is in.

## 2026-12-28

07:50Z. Every lane stopped at the usage limit on 24 December, about 20:40Z,
and was resumed today at 07:30Z. No work was lost.

PR 10442 (band-fit): the first of the two last looks is in at 56fb816cd0a. The
cure holds. One early refusal turns away sound bands where ε is a few per cent
of the part, and goes back with the merge of main, which compiles only after a
change (`Isometry::motion` is gone there; git saw no conflict).

08:05Z. PR 10442: the second last look agrees, and each found the same two
MINORs by itself. The author pushes the cures; then I read the delta, the row
of the protocol goes on last, and the gate runs.

PR 10369 (coaxial): the pad is confirmed. Its new random row found an older
fault, main's too: at a corner where a patch meets a leaning end, the region
said to be wholly the band's reaches past it, so a feature there is refused
with a false reason. One line cures it (238 seeds: 0 red, 3 before). No false
pass was found. The author has the merge of main and that list.
- 2026-12-26 — **From CURVE:** CONIC, NURBS and ISOTAIL are one program now, `work/curve/`, and PLANAR is in `work/cpair/`. Your PR 10488 (`work/cpair/` and `work/nurbs/`) adds rows: when you merge main, put those for a directory that is gone into `work/curve/`. (CURVE orchestrator)
- 2026-12-26 23:57Z — From ONEROUND: **merge main before PRs 10424, 10408, 10369 land.** PR 11713 removed `UnitVec3::squared`, `checked`, `held` and `through_isometry` from `geom-core`, and these branches still call one of them, so a merge without main's change stops main from compiling, as PR 11177 did for 13 minutes on 2026-12-26, with no conflict to warn of it. A direction is made by `UnitVec3::along` now, and turned by `RigidMotion::turn`.

2026-12-28, 08:40Z. Main's three notes are read. PR 11713 (`UnitVec3`) goes
to every lane: each merges today's main before it lands. The mug's handle (a
torus and a cylinder with no common axis) is the next unit once PR 10442 is in,
with cones: the fit serves planes, cylinders and spheres today. The disk was at
3.4 GB; the finished reviewers' clones are gone, their probes kept.

The carve's Python door found that a document's fillet of the tee was refused:
the pipe's seam crosses the band twice and both vertices had one name. The name
gains the crossing's sense, as N2 has it for boolean crossings.

08:50Z. PR 10442 is pushed at e209b0f1ee7 with today's main; one more commit
to its early refusal comes. PR 10408: I read the delta since 5a68c48 (one
question, `Body::bands_on`, asked at every door) and have nothing against it.
Its author merges band-fit now.

09:00Z. PR 10488 (reach) is frozen at 17d7b3fc7da, its fix pass done, and I
have read it: what is not shown clear refuses. It lands after growth, with one
more merge. **Ruling:** that a grown band is not read against a closed-form
band of the same request harms nothing until something is carved from a growth,
so it does not hold reach. It does hold the carve (PR 10424), which carves both
kinds at once.

09:05Z. PR 10641 (measure) is read at 3716464f49c, with nothing against it. Its
suites ran in the cloud session; the three reds are main's of 24 December and
main has cured them. It takes main once more when PR 10442 is in, then lands.

09:45Z. PR 10424 (carve) stands at 6a622d532e2 and waits for its bases. A
document's fillet of the tee refused, since the pipe's seam crosses one band
twice; `BandCross` carries the line's sense now. **Ruling:** the clause added to
N2 in the names README applies N2 as it stands ("where one face meets one line,
it is a `Crossing` with its sense"), so it lands with the PR, which quotes it.
Names of that kind change, and no file in the tree holds one. A grown band is
read against the exact bands of its request, on a copy with its images. Next:
its bases land, it merges them and main, then the draw and the dual review.

10:20Z. PR 10456 (growth) is ready: I read the delta since 597ac3d37de (the
last list, a cone about the point it is held at, a flat's sine and cosine, the
work bounds' marks); its protocol row is its last commit, cd4e1f29e0d. The four
sweep rows at the least ε are hosted run 52265905636, still queued. Coaxial
(PR 10369) is pushed at b96dd384357 with today's main; I have read it, and its
author's last runs are out.

10:40Z. PR 10456's gate (run 52272793279) found one red of ours: a chamfer of
1.5e308 m is told undecided at 0. Its author measures where that starts and
cures it if the cure is small. The other two reds are main's and filed under
`work/green/`. The slow set passed. Hosted probes with `slow=true` wait for
hours today (one of 07:46Z is queued still): run locally, or leave it to a gate.

10:47Z. PR 10442 (band-fit) is in its gate at c4f4a58cb51: run 52277933235. (A
push and a ready mark in one breath left the draft's run in place of the gate's;
back to draft and ready again started it.) Its delta since 56fb816cd0a is read,
`transform.rs`'s hand merge with it. PR 10408 (contact) is ready at 380a23c5d4c;
its two merges and last commits are read, and its protocol row is drafted. It
goes to main once 10442 is in.

11:16Z. **PR 10442 (band-fit) merged** as 6621bdea117, first of the stack. Its
gate had three reds and none is its own: the moved near-ε face and the large
turned ball (both filed in work/green), and the 0.25 s bar put on
`the_resolution_bounds_each_section_tables_carrier`, whose file the diff does
not touch (the check matches tests to a diff by name). PR 10408 (contact) holds
that main, has main as its base, and is in its gate at 3e3cc94ea1d. PR 10641
(measure) and the carve are told to merge.

11:47Z. **PR 10408 (contact) merged** as 88a65a074db. Its gate's reds: three of
main's (all filed in work/green), and the time bar, for which one row of its own
went to the slow set. The merge with main 8fcfe1457b7 passed the gates and
compiled with the tests of topo, geom-brep and sweep; the tests were not run
again on it. PR 10424 (the carve) has main as its base now. PR 10641 (measure)
merges by hand onto main's own flux strips (9cb6f23da7c): its rational.rs and
cells.rs are to be read whole.

12:20Z. PR 10456 (growth) is ready at f947f209c9f, read, and in its gate
52293570466: a size far past the edge is told the stop that one just too large
is (steps are shares of the edge's length). **It lands before PR 10369
(coaxial)**, which overlaps it in seven files and in meaning: the lantern lip's
chamfer, which growth judges for want of an arm, has one there. Coaxial merges
growth before its own gate. PR 10488 (reach) merges growth and main now.

13:09Z. **PR 10456 (growth) merged** as 0f3f0bca3af. Its gate's two reds are
main's (the large turned ball at the least ε, the Python row of an unmet
resolution); its slow set was green. Main had moved by five code PRs: the merge
passed the gates and compiled with the tests of six crates, and the tests were
not run again on it. PR 10488 (reach) has main as its base. Reach, coaxial and
the carve are told to merge main.

13:11Z. The carve is pushed at 0acec5522d4 with contact and main 88a65a074db.
Its tee and shaft rows went from 18 s and 9 s to 368 s and 507 s (dev, two at a
time), the time in `rational_patch` and its area pass. Not shown which commit;
main's 9cb6f23da7c is the suspect. **PR 10641 (measure) now lands before the
carve's review**, and is asked to time the fillet on today's main with and
without its rule.

13:36Z. PR 10641 (measure) is pushed at 1f15ccfffcd, merged by hand onto
main's strips. Its lane is read whole (rational.rs, cells.rs, the rule's delta):
nothing against it. Still its author's: about ten sweep rows, and the bench of
fillets with and without the rule. Its author holds that the arm 9cb6f23da7c
took out never served a fillet's band, so the cause of the carve's slow rows is
open. The carve tries this head on a throwaway merge.

14:03Z. PR 10369 (coaxial) is ready at ad9aae6cd4b with growth and main
e9e0ec42f40, all of it read, and is in its gate. Its room decision is now
`ChamferRoom`, beside growth's `SetbackRoom`. PR 10641's bench on today's
main: a 1 mm fillet's volume and area 12.4 s to 0.63 s (release). Main did not
get slower on that face, so 9cb6f23da7c is cleared of the carve's slow rows.

14:04Z. PR 10488 (reach) is ready at 409a6dbcbdb and in its gate. Its
`grown.rs` moved onto main's `clearance` after the approval of 17d7b3fc7da, so
it was read again whole: nothing against. Its seven planted faults were last
put in before that move, and its author is asked to put them in again before
the merge. It meets coaxial in `.config/nextest.toml` alone.

14:21Z. Coaxial's gate: `python suite` red on main's filed row
(`test_an_unmet_resolution_answers_its_bracket_inside_the_box`). Reach's gate:
`test (kernel)` red on the time bar alone, by the bare module name
(`work/vigil/a-declared-module-name-marks-unrelated-tests-new.md`), 8,369 rows
passing. Both said once on their PRs.

14:36Z. **PR 10369 (coaxial) merged** as 57dae86f478. Its gate's reds are
two of main's, both filed: `test_an_unmet_resolution_answers_its_bracket_inside_the_box`
and the bearing plate's tight gap (`work/boxfinish`). Main gained no code since
the main that its gate tested. PR 10488's gate is done, red on the false time bar alone.

14:38Z. The carve's slow rows were a false comparison, and its author
withdraws them: 18 s and 9 s were read at opt 2 and ε 1e-6, 368 s and 507 s at
opt 0 and ε 1e-9. Like for like (opt 0, 1e-9, local), PR 10641 takes the tee
from 366 s to 129 s and the shaft from 495 s to 242 s. A hosted probe of
1a2657b75ab at opt 1 is out, to set against 91 s and 126 s on 6a622d532e2.

14:39Z. Closure, not the gate, found a red of reach's own on 409a6dbcbdb:
`refusal_concision_chains::every_blend_detail_renders_within_the_budget` reads
the blend's source for each refusal's words, and `GrownBand::of` raised three
through a closure. Written out at their raise sites, on top of the merge with
main 57dae86f478. The gate runs no `editor-core` row for a diff of `sweep`
and `geom-brep` alone, so a blend PR runs `refusal_concision` by hand.

14:40Z. Reach's seven faults were put in again on 409a6dbcbdb, and each
turned a row red; so did a spent budget that reads clear (10 of 14 rows). An
eighth, dropping a support's edge's leftover windows, stayed green: filed as
`no-row-holds-the-windows-left-when-a-supports-edge-runs-out-of-work`, and does
not hold the merge.

15:28Z. PR 10488 is pushed at e8d1a7f3a10 (coaxial and the three
refusals) and in its second gate, which runs its slow rows: here the test build
of `sweep` at opt 1 was killed for memory beside another build.

15:52Z. **PR 10488 (reach) merged** as 352cc1b5752. Second gate, on
e8d1a7f3a10: 211 slow rows and 8,375 fast ones green, red on the false time bar
alone. Main had gained 113 files since; merged, it passed the gates and compiled
with the tests of topo, geom-brep and sweep, which were not run on that merge.
The carve and PR 10641 are told to merge main. Left of the stack: those two.

17:40Z. 10641 (measure) has final limits. Its
1 mm fillet at ε 1e-9 takes 0.61 s for volume and area, against 12.5 s
on main, and the worst of 600 random nets is 2.0 times slower. Its last
run, on a merge of main, has not reported. 10424 (carve) is pushed with
main, reach and coaxial merged in, and still owes the reach's check
wired in, the P1 row about closed forms, and its dual review.

18:40Z. PR 10424 (carve) is out of its lane, frozen at 6e3c013d96a, and
with its concurrent pair, on this machine: the account's session limit refused
two cloud sessions. Its row for a grown band beside an exact one builds at
0.02 mm clear and refuses 0.02 mm past touching. PR 10641 found in its last run
that one planted fault no longer turned a row red, and is adding one.

19:24Z. PR 10641 (measure) is read whole at c96f45bba5e and in its gate
at f47b6c8f69b (main merged). All fifteen planted faults turn a row red. What it
leaves: up to 2.0 times slower on 600 random nets, tracked in `work/quad/`.

19:44Z. **PR 10641 (measure) merged** as 57ce9f96c57. Gate at f47b6c8f69b:
14,930 fast rows green at 1e-9, 11,467 at each of the two other ε, 247 slow
ones, and the closure; red on the time bar alone, for a row that the diff slows
to 0.27 s, now on the slow list. That line is all the merged head has over the
gate's. Left of the stack: the carve, with its two reviewers.

19:45Z. The fit against a cone and a ring torus is dispatched on
`canal/cone-torus-fit`, from main, since the carve holds a list of the kinds
that it takes and does not open to these by itself. Row
`a-blend-against-a-cone-or-a-torus-is-not-fitted`; the mug's row waits for it
and for the carve. Difficulty M, review tier **dual**: every later reader
trusts the certificate, and a bound that is wrong ships a wrong band unseen.

21:11Z. Both reviews of PR 10424 are in on 6e3c013d96a: APPROVE-WITH-FIXES
twice, and no wrong body in about 200 that they built. One MAJOR, raised by one of
them: an intact body refuses `BodyNotIntact` when the two walls' seams meet the
rim close together. My adjudication: every finding is taken. The order check stays
and what it compares changes, since a strut's place is scaffolding and may not be
ordered against the other wall's seam. Two seams that meet a one-vertex rim at its
vertex may stay refused if the reason given is true. That nothing reads a band
against a far part of itself is stated in the PR and does not hold it: it is
filed as P1, and no body that shows it is known. The fix pass is with the author.

22:24Z. The fit against a cone and a torus is ready as PR 12072
(bc122930041) and is frozen for review: letter M, dual, so one review first and
the drawn one after the fix pass if it raises a MAJOR. Its report shows a unit
that the mug still needs and that no row held: the certificate of the band's
edges on a cone or a torus. It goes to the same author on
`canal/band-edge-kinds`, stacked on that head.

23:44Z. PR 12072's review is in on bc122930041: APPROVE-WITH-FIXES, no
MAJOR, so it is the unit's only review. It derived the bound by itself and found
nothing certified past it. Taken: the chamfer foot's loose bound, which refuses
sound chamfers after seconds; `NoRoom`'s untrue words; the row that is missing for
a band that passes a cone's apex along part of its spine; the row that shows the
wall's normal along the edge is needed. The notes are taken where they cost a
line. The fix pass goes to the author, who then merges it into
`canal/band-edge-kinds`.

23:45Z. `a-grown-bands-far-parts-are-not-read-against-each-other` is
dispatched on `canal/far-parts`, from main: once PR 10424 lands, a body could come
of it. Letter H: whether a proof or a reading closes it is not known. Review tier
**dual**: it is the last thing that a fillet's existence rests on and does not hold.

00:20Z. The certificate of a band's edge on a cone and a ring torus is
ready as PR 12083 (287954879), stacked on 12072 and frozen for review. Letter M,
tier **dual**: it decides whether an edge parts its two faces, over the whole edge.
In a trial merge with the carve the mug's handle fillets on both rims, once the
carve's list of walls takes the kind and a ring's second seam, a parallel, is cut
in its own plane. Those two are the mug's unit, after PR 10424 and not in it: the
tee needs neither.

00:41Z. `canal/far-parts`, interim: no fillet is known that runs into a
far part of itself, and for most pairs of supports it is proved impossible. The
pair that PR 10424 carves and no proof covers (a ball inside one cylinder and
outside the other) gets a reading, so 10424 does not wait. **A grown chamfer
can**: two rods of radius 10 mm, axes square and 4 mm apart, its feet meet on the
second rod at a setback of 8 mm, long before it folds. None is carved today. It
gets its own P1 row, and carving a grown chamfer waits for it.

01:15Z. `canal/far-parts` is pushed at 021d4a42775 and has no PR: the
harness's permission check blocked the author's command that committed one more
test change without attribution, pushed it and opened the draft. The reason given
was oversight, and not which part. Nobody retries it. It is Ev's to decide.

01:42Z. PR 10424's fix pass is in at 1d075b37277: all 14 items are
answered, main is merged, and the tee and the shaft pass at the other two ε for the
first time since the faster measuring. Each wall's trim now reads its own seams
only, and a slit starts at any crossing that serves. Both reviewers confirm it.

01:50Z. PR 12083's review is in: APPROVE-WITH-FIXES with one MAJOR. For a
ball's band the certificate held against all of it. A chamfer's chord can pass
through its support's tangent plane along the edge; the edge then turns both ways,
and is read as one crease, because a described edge skips the whole-edge proof
that a measured one has. It is older than the PR (a cylinder shows it on main), and
the PR opens it to cones and rings. No chamfer is carved on a grown edge, so no
body has it. Fixed in 12083, or refused there and filed; then the drawn second
review.

02:41Z. `canal/far-parts` reports at 021d4a42775. Fillets: proved for a
ball outside both supports, inside both, or on a plane or a sphere; every other pair
is read, and the fold is now asked at every size on the way, which the proof needs
and the growth did not say. The one pair of PR 10424 that is read and not proved is
a ball inside one cylinder and outside the other. **The mug waits for this**: a ring
with a cylinder is not proved either. A test change and the PR wait on the
permission. PR 10424's first reviewer confirms its fix pass, with two sentences and
a guard's row to put right; the second is still at it.

03:25Z. The search hits that `canal/far-parts` had left open, 23 of
them, are artefacts of its steps, and 48,470 ring and cylinder shapes like a
handle on a cup show no true touch. The reading accepts the plain mug at 1 to
8 mm. It gives up on a few leaning handles near the stop, after about 20 s: filed
as `the-far-parts-reading-gives-up-on-some-sound-handles`.

03:27Z. PR 12072's fix pass is in at 5fd09d7a628: the 366 lawful chamfers of
the review that pass the room check now fit, a refusal says which of three things it means, and
a fold is named as one. I read the new bound of a chamfer's foot, and it is right; the reviewer
confirms the pass on that head. Then its row and the gate.

03:28Z. PR 10424 is confirmed by both reviewers on 1d075b37277. A last short
list goes to the author: a check that they both found bodies for and the text says
has none; a start of the slit that fails for its seams has to give way to the next;
and the slit's seam, and so its name, can change with the ball's radius (its row
goes to P1). Then the row and the gate.

04:39Z. PR 12072 is confirmed. I put right four notes on wording, merged main and
added its row (57b8cbacee7); it is out of draft and the full gate runs. The author of
12083 had not had the review's findings of 01:35Z: they are sent again.

04:45Z. PR 12072's gate: `test (kernel)` has 4,385 rows green and is red on the
false time bar alone (`carrier_resolution`, by the bare module name `tests`; filed in
vigil). Said on the PR. The slow set, the lints and the mesh job still run.

04:52Z. PR 12072 is merged (1e51d1aed73): fits against a cone and a ring torus.
Its gate was green but for the false time bar. PR 12083 now points at main.

05:50Z. PR 10424 is ready at 33e8951090b: a start of the slit that refuses for its
seams gives way to the next, and the pieces of a trim are at least 30 ε long. I read
that delta, merged main and added its row; the tee's row closes in it, with the rows of
PRs 10442, 10456 and 10408, which had stayed open. Out of draft at 5672f0af1f5; the full
gate runs. PR 12115 put the tracker on main.

06:21Z. PR 10424's gate had two reds of its own, both lists: the Python census did not
name `UnbuiltRun`, and a renamed row kept its old name in the slow set. Put right; the
third red, the bearing plate's in the demos, is main's. The gate runs again. For the next
brief: a new public type means the binding census, and a renamed row the slow set.

06:23Z. PR 12083's fix pass is in at 67f5bb4ddbe: a described chamfer's edge has to be
proved one crease over the whole edge, as a measured one is. The drawn second review
is out on that head. The PR rewords half a sentence of C7 ("a chamfer's crosses them").
Ruled: it lands with the PR. What Ev decided in PR 10289 is that a smooth contact is known
from the description, which stands; the half about a chamfer stated a fact, and it is false.

06:39Z. Ev, in this session's chat: there is no implementer experiment now, so
implementer commits carry the usual attribution, the model included. That lifts the
"no trailer" of rule 5 of the Opus-first protocol for implementers, and my own addition
to it (no session link). Reviewers' commits and reports still name no model. The last commit of
canal/far-parts and its draft PR, held up since 02:05Z, go ahead on it.

06:44Z. PR 12137 ([ev]) takes the no-trailer rule for implementers out of the Opus-first protocol, as Ev asked in chat. It waits for Ev on the PR.

06:56Z. PR 10424 is merged (f31636a2830): a fillet along a closed run of edges between
planes, cylinders and spheres is carved, the pipe tee's among them. The second gate was
green but for the bearing plate's red, which is main's. The viewer job had not ended; it
passed on 5672f0af1f5, and only two lists and the review row changed after that.

07:04Z. The mug builds on canal/mug at 1e-9: both rims, apart and together, the cup hollowed
before or after, with volumes that agree with a quadrature. Its author found a slip in the
carve as merged: at a drilled hole's wall the foot that picks the slit's start is taken on the
wrong side of the ball. No wrong body is known from it. The fix lands with the mug, and the
row of PR 10424 has it as a later escape.

07:26Z. PR 12083's second review is in: approve with fixes, no MAJOR. No wrong answer in
some 1,000 contacts of a ball and 900 chamfers. A last list is with its author, for the ring's cap
that no row holds and three sentences that say too much. I read that delta, and
then its gate runs.

07:45Z. PR 12137 is merged on Ev's "looks good!" there: implementers carry the usual attribution,
in every program. Draws from now on name protocol 1a309b8744c.

08:09Z. canal/mug at 441026a2da0 fillets the mug, six more pairs of walls, and the mug from Python, and it
agrees with canal/far-parts in a trial merge. Its author argues that the wrong foot of
PR 10424 cannot change an answer; I see a gap where a ball inside a bore is over half the
bore's radius, and asked for a body. PR 12083's last list has not been started.

08:55Z. PR 12163 (`canal/far-parts`) is ready at c299c16d7ef and frozen. Letter H, tier dual, a
concurrent pair: it argues from geometry that some fillets need no check, and a wrong
argument lets a body through that meets itself. The draw follows.

08:56Z. PR 12163's two reviews are under way, on c299c16d7ef.

10:17Z. One of PR 12163's two reviews is in; what it says waits here for the other. PR 12083's
author has the last list since 10:03Z: messages to a cloud session wait for the end of its turn.

11:07Z. Both reviews of PR 12163 are in: approve with fixes twice, no MAJOR, and the arguments
hold on paper for both. One found that a sound fillet main builds is now refused within
some 3 % of its fold (a pipe of 10 with a rod of 3, 7.2 off axis, at 13.8 mm), and that ten
planted faults go unseen; the other, that neighbouring stretches overlap where the
argument has them meet. The fix pass has the union, ten items, the lost fillets first.

11:32Z. PR 12083's last list is pushed at 7b563316e63, and I have read it: all of it is there. It raises
two caps of the wedge walk that every edge shares, so I asked what that does outside
chamfers before it is ready.

12:33Z. The gap I saw in the wrong foot of PR 10424 is a false refusal on main: a blind hole
of radius 5 mm with a slanted floor, and a ball over half that. `canal/mug` cures it and holds
it with a row. PR 12083 at d40589b524a gives a band's edge caps of its own, so
no other edge reads otherwise; its author is verifying.

13:21Z. PR 12083 is ready at d40589b524a. Merged with main and with its row in my worktree; it is
pushed once clippy passes there. `canal/mug` merges that head next and then opens its PR.

13:51Z. PR 12083 is merged, over a red of `test (kernel)` that is a false one: every test
passes, and the 0.25 s bar for new tests was held against two old rows, by the bare module
name `rows`. PR 12163 adds such a module too and will meet it.
