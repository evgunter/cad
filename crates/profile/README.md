# profile

`profile` is the kernel's planar sketch layer. A profile is a set of
closed loops on a `SketchPlane`; a loop is a vertex chain in which each
segment is a **carrier** plus a signed interval on it — a line between
its two vertices, or a circular arc stored as centre, radius and signed
sweep Δθ with |Δθ| ≤ 2π, so a full circle is one segment at one vertex.
Vertices are stored verbatim and are authoritative; validation verifies
that they lie on their carriers. The **bulge** b = tan(Δθ/4) (b = 0 a
line) is the `arc_to(Bulge { p, b })` mode's input, lowered to the
carrier form once, at the algebra.

Loops are authored through the PATHS algebra, a typestate lattice whose
closing verbs return both the lowered loop (`ConstructedLoop`) and the **program**
that produced it (the verb sequence as data). In a document the program
is the profile's definition and the loop is a derived value replayed
from it. `Profile::validate` is the one gate to a `ValidatedProfile`,
the only form sweeps consume; the plane's rigid placement lifts the
validated 2-D data into 3-space (`SketchPlane::to_world`). The algebra
itself (binding lattice, verbs, junction rules, the fillet family) is
specified in `docs/PATHS-DESIGN.md` and is not restated here.

## Where in the code

| Topic | Module |
|---|---|
| Loop data, `RawLoop` doors, `SketchPlane` | `crates/profile/src/lib.rs` |
| Typed authoring surface, `PathError` | `crates/profile/src/path.rs`, `path/family.rs`, `path/verbs.rs` |
| Step vocabulary, transition table, replay driver (V1) | `crates/profile/src/path/program.rs` |
| Arc-carrier fillets, candidate selection, enclosing tangency | `crates/profile/src/path/arc_fillet.rs`, `sugar.rs`, `fillet_select.rs` |
| Structure record for guided replay (V2, V3) | `crates/profile/src/structure.rs` |
| Validation ladder, canonical form (V6) | `crates/profile/src/validate.rs`, `seg.rs` |
| The v1-form → program lift tool (V5) | `crates/profile/src/lift.rs` |
| Expr-bearing program, slots, the value-free door check (V2, V4) | `crates/editor-core/src/program.rs`, `node.rs` |
| Persisted form (V4) | `crates/editor-core/src/program.rs` (serde derives), `crates/editor-core/src/persist/wire.rs` (`plane_ref`) |
| Evaluation: resolve, replay, validate, naming anchor (V2, V3) | `crates/editor-core/src/eval/mod.rs`, `eval/wire.rs`, `eval/anchor.rs` |

## Profiles as programs

**V1 — The stored program is the constructor-call sequence as data.** A
loop program is an ordered list of `Step`s, one per algebra verb, each
holding only authored data: the verb tag plus the author's arguments
(`Via`/`Center` arcs keep their authored points and derive the bulge at
replay). The lattice markers are a compile-time property of the
authoring surface; the stored form is the erased step list.

**Replay** re-arms it: `profile::replay(&[Step<T>], tol)` holds the
in-flight tip as `DynTip`, an enum over the lattice states each carrying
the typed `PartialPath` value, and applies a step by a match on
(state, verb) whose arm can only call the one typed binder well-typed
there. Typed method, driver arm, `Step` variant and `Verb` tag are
projected from one `transition_table!` row, so a transition cannot exist
in one surface and not the other. The row also carries the word the verb
is CALLED, which is `Verb`'s `Display` — the authoring spelling (the
method name), for a sentence an API reader reads about a step they
wrote; `Debug` is the variant identifier, which the table-coordinate
sentence renders. A GUI words a verb for a person itself.

The typed surface records as it lowers: a closing verb returns
`ClosedLoop { loop_, program, structure }`. Replay is the only path from
steps to geometry: `replay`, `replay_recording`, `replay_guided`,
`replay_drawn`, `replay_drawn_recording` and `pen` are one driver walk over the steps, and serde
(in `editor-core`) is transport, never a constructor. `replay_drawn`
also returns, beside the replay's result, one `FilletConstruction` per
fillet step, every fillet verb's (the bare `fillet(r)` included),
recorded at the raising site as each thing is bound: the incoming side
when the step opens it, the arrival side when its binder fixes it (which
may be a later step), then the fit's answer — the fillet circle, or, on
an anchor-fit refusal, the overrunning candidate circle and its tangent
points. A step refused between its two sides still has the first.
`replay_drawn_recording` is the same walk keeping the structure record
too. The record is filed against the fillet step, and a refused fit's record is
the last one of that step with no fillet circle. The editor draws the record in its construction
colour and marks each refused corner (`CornerRefusal::at`); nothing
decides on it. Two refusal classes
(`ReplayErrorKind`):

- `Transition` — a verb or arc mode ill-typed at the tip's `TipState`.
  No authoring surface produces it, so it is the
  corrupt-or-hand-edited-file class, refused typed at load.
- `Path(PathError)` — a well-typed chain whose geometry refuses under
  this binding. Legal at rest; it surfaces as the node's typed
  evaluation error.

A refusal is filed against the step its recourse edits
(`ReplayError::step`), which need not be the step the replay was
applying when it refused (`ReplayError::raised_at`). Three refusals are
raised after the step they are about: a fillet's, where the step
fixing its arrival resolves it; a fillet arc's stored form, re-read
where the loop closes; and an arc read back where the loop closes.
Each is `PathError::Deferred`, filed at the fillet's or the arc's step,
and its sentence names that step and the one that raised it. A
resolution's refusal whose only lever is the arrival's own anchor, and
a junction read at the fillet's run in, stay the raising step's.

Record → replay bit-identity is pinned for every closing verb the suites
author (`tests/common/mod.rs::pinned`).

**V2 — Expression binding.** In the document form (`editor-core`'s
`ProgramStep`, the mirror of `Step`) every continuous scalar is an
`Expr`: coordinates, lengths and radii are Length; `angle`, `turn` and
the `circle_split` phase are Angle; a ray director's components are
Length; bulges are Scalar. A director holds one `Direction2` (PATHS-DESIGN
§1b), written as an angle or as a ray. Structural data (the verb tag, `Start`,
side/winding tags, the `circle_split` count) stays literal; no slot edit
changes it.

An expression is addressed `SlotId::Profile { loop_, step, arg: StepArg }`,
`StepArg` being the closed per-verb role enum. Step indices are stable
under every slot edit because structure changes only by
`DocEdit::SetProgram`, which replaces a live profile's program whole,
says which old step each new step keeps by its minted id, and reports
every name on a step it drops (`crates/editor-core/REFERENCES.md` DM7).

Evaluation resolves the program at f64 (`ProfileProgram::resolve`),
replays it and validates it there. Structure — junction classes, fillet
fits and candidate picks, loop orientation, loop roles — is selected
once, at f64, identically for every scalar lane (the rule the code
cites as C6). Every evaluation then resolves the same program at its
lane scalar and replays it through `replay_guided`, which consumes and
re-verifies the f64 pass's `ReplayStructure` instead of re-deciding it
(the profile-parameter lift, `crates/editor-core/README.md`); at f64
the lane is the first pass itself. Junction checks re-run under every
binding, and every constructed tangency is re-verified by `validate`,
never trusted.

A profile drawn on a frame may hold steps that read a face's trace in
the frame's `xy` (`editor_core::trace`), and any profile may run a leg
to a written `x` or `y`. The profile itself reads no surface. Before
the replay, an evaluation lowers each such step to the kernel step it
lands on, from the pen its prefix leaves (`profile::pen`, the
driver's walk over the prefix, reading the tip it stops at):

- a leg to a crossing, or to a written `x` or `y`, becomes its length;
- an arc to a crossing becomes the crossing's point;
- a heading along the trace becomes the trace's gradient components.

The first pass reads the traces off the nominal f64 evaluation, and
every lane re-reads them at its own scalar.

What a prefix has drawn is its own door, `profile::prefix_emission`,
the same walk read at its end: per piece a step of the prefix emitted,
named by its step and role, where it starts and what it runs along (an
arc's centre, a straight's ray, the director its segment stores). A
piece no step of the prefix emitted is `NotYetEmitted`, a fillet's
run in and arc included until the step that binds its arrival. A piece
its fit draws as no segment is reported from its construction: where
its run would start, on its side's carrier (PATHS-DESIGN §1b,
"constructed"). No later step moves an emitted piece's start or
carrier, but for the seam fillet's close, which retrims the first
piece, a straight (`tests/prefix_emission.rs`). On a line incoming the
start moves along that piece's director and its ray stays; on an arc
incoming the start is the tangency's projection off the fillet's
centre and the piece takes its ray again from its chord, so both its
start and its ray leave the old line by the construction's rounding.

The edit door and the load door ask a program only its lattice of
verbs (`ProgramRefusal::Transition`), which no binding moves: the walk
`chain_shape` takes over the steps with their values erased
(`ProfileProgram::lattice`). Resolve + replay + validate
(`ProgramRefusal::{Resolve, Geometry, Validate}`) run at evaluation, per
binding: each member of a family, each analysis sample, the nominal.

**V3 — Caches and provenance.** Replayed segments, the structure record
and the naming anchor are derived values: memoized per node under a
content key that hashes the program's structure, its steps' minted ids
and its resolved values (and the lane-resolved values under `Guided`),
never persisted, rebuilt on load; D9 makes the rebuild bit-exact.

Every verb that consumes a profile — a loft's sections included —
iterates its CANONICAL positions, and the canonical form keeps what the
author wrote wherever validity allows: `validate` orients each loop
(outer counterclockwise, holes clockwise) and keeps its AUTHORED start
vertex and the authored hole order. So canonical segment `k` is the
author's segment `k` for a loop authored in its canonical sense, and
segment `n − 1 − k` for one authored against it.

A canonical position is not a name. Profile-entity names
(`ProfileEdgeRef`/`ProfileVertexRef`) spell the piece a position is —
its step's minted id and its role in that step's fixed list
(`crates/editor-core/src/names/README.md`, "N1, the profile pieces") —
which the replay records per segment (`ReplayStructure::pieces`), so no
value edit, loop-role change or sense flip moves a name. Which piece a
segment is comes from the value-free walk's schedule, and the replay only
fills it (the names README, N1, "One namer: the walk's schedule").
`eval/anchor.rs` reads each loop's reversal as a `LoopAnchor` off the f64
validation's own record (`CanonicalStructure`), and pairs each
canonical segment and vertex with its piece (`ProfilePieces`). A step
`SetProgram` drops takes its id with it, and its names resolve Vanished.

*Record: `SetProgram`'s semantics were ruled by Ev on EDIT's `[ev]`
PR #2904 (2026-09-20) and on #3193 (2026-09-25); the canonical numbering
on PR 3102's thread (2026-09-23); names spelling minted step ids rather
than canonical positions on #3193, with the role lists on #3202.*

**V4 — The stored form, chain-only.** `Node::Profile` carries
`ProfileProgram { loops: Vec<LoopProgram>, ids: Vec<Vec<StepId>>, on: Option<DrawnOn> }`,
`on` the frame and faces a drawn profile reads (none for a free one).
`LoopProgram` is `Chain(Vec<ProgramStep>)`, `Circle { centre, radius }`,
`CircleSplit { centre, radius, n, phase }` or
`Rectangle { centre, width, height }`, the complete-loop forms being
one-step programs whose form is structural. There is one wire
vocabulary: no raw vertex-table loop exists at rest (VQ1).

The wire shape is `ProfileProgram`'s own serde derive with
`deny_unknown_fields`, which denies an unknown KEY: a `plane` written by
an older build refuses. The format carries no schema version and no
migration, and a file this build cannot read refuses
`PersistError::Unreadable` with the regenerate recourse. A profile is
2-D: it reads no plane and has no DAG input, and a construction over it
computes in the profile's own coordinates (D10); a placement puts the
construction where it stands.

Raw loop data stays kernel vocabulary through the `RawLoop` trait
(`new`, which takes the canonical form, and `polygon`) and the
`test_support::bulge_loop` helper, which hands a bulge chain to the
lowering; both are omitted from the `pncad::profile` façade.
`ConstructedLoop::fixture` reads a table as the lattice's construction
with given constructed joints, for the rows that pin a construction the
geometry contradicts; it exists under `test`/`test-support` only. `ProfileLoop`'s fields are private, so outside
this crate a loop exists only through the lattice, the `map_scalar`
materialization door, or those fixture doors. In any build satisfying
neither `test` nor `test-support` the trait is declared `pub(crate)` and
the helper's module does not exist. `ProfileLoop`'s own docs are the one
home for the door list.

**V5 — The v1-form → program lift is a development tool.**
`profile::lift` mints a chain- or carrier-vocabulary program from a
lowered loop (its vertices and stored segments), reading its tangent
junctions as validation derives them:

- tangent junctions become `.tangent()`; every other junction becomes a
  sharp `line_to`/`arc_to` (an arc about its stored centre,
  `arc_to(Center)`);
- the seam is rotated to the first joint that is not tangent; when there
  is none, the program is seamed at 0 with the closing target carrying
  joint 0's tangency (`Start.arrives_tangent()`);
- no director is ever emitted, so no `sin_cos` quantization enters a
  lifted program;
- fillets are not recovered (un-trimming a corner is inference, not a
  flag read).

Structural walls are `LiftRefusal`; geometric walls are the driver's own
`ReplayError` through `LiftOutcome::ReplayRefused`. `lift_checked`
lifts, replays and compares, reporting `Fidelity::BitIdentical` or
`ValueEqual`. It never runs at load: a v1-form document refuses at the
persistence header door.

**V6 — What programs do not change.** The verify layer runs unchanged on
replayed output under every binding: constructed tangency verified,
never trusted (`TangencyContradicted`); a value-decided junction
recorded; same-carrier continuation is a tangent joint, constructed or
decided; fit gating. A `ValidatedProfile` is minted on segments by the
doors its type's docs list (the validations, and two crossings of a
canonical form already validated: `value_channel`, `on_plane`; a
fixture's `lift_onto` is behind `test-support`);
extrude/revolve/fillet/loft/sweep never see a program. Junction
predicates classify at replay exactly as at typed authoring. Replay is
deterministic (libm-pure, no ordering effects). A chain's seam still
sits at a junction or fillet, never mid-carrier (PQ4); `circle` and
`circle_split` author no seam (their split is a private lowering), and
`rectangle`'s seam sits at its lower-left corner, a junction, so all
three are program forms, not a PQ4 relaxation. The differential suite
(`tests/path_differential.rs`) compares against recorded fixtures and
independent closed-form oracles.

**V7 — Question ledger.**

- **VQ1 — Chain-only.** One program vocabulary; adding a raw vocabulary
  later would be additive, removing one is not, so none ships.
- **VQ2 — Derived segments are not persisted.** See V3.
- **VQ3 — Edit addressing is (loop, step, argument role).** The Expr
  sub-path mechanism (`Expr::descend`) is reused unchanged.
- **VQ4 — Exact directors.** `toward(dx, dy)` stores the ray's
  components as written and normalizes them at lowering; `angle(θ)`
  stays for genuinely angular authoring. Both are forms of one
  `Direction2` whose value is the unit ray, and a heading read off a
  piece is that piece's ray, never normalized again; against it is the
  exact negation.
- **VQ5 — A step keeps what was written.** A step's arguments are the
  variables its author wrote, numbers or 2-D poses (PATHS-DESIGN §1b);
  the document's program stores them as such,
  each step lowering to the table's core verbs at replay, and no stored
  number is computed from them (`[recipe.forms]`). A builder whose
  numbers already are some table step's arguments (`polygon`: its
  corners) expands to those steps at authoring and stores nothing of its
  own.
- **VQ6 — One tolerance.** Replay-time junction checks and both
  validations run under the run's `Tolerance::get()`, reached through
  the `Tol` witness; there is no per-call tolerance value.
- **VQ7 — NURBS legs are not implemented.** `ProfileLoop` has no NURBS
  segment; the program form carries them the day the segment layer does.
- **VQ8 — Plane placement is not an expression slot.** It is a frame
  node reference (V4), stored apart from the loop programs.
- **VQ9 — Values bind once, at evaluation.** A program whose geometry
  refuses at some values is legal at rest (V1), so the doors judge only
  what no binding moves, and every value is judged at every binding
  evaluation runs (V2).

**V8 — Acceptance shape.** The record → replay differential pin (V1),
plus a corpus scene with a real parameter driven from geometry into a
typed refusal naming the step
(`crates/editor-core/tests/corpus/plate_param.rs`).

## Where an arc's consistency is decided

D1 asks that an arc's consistency conditions (start on the carrier, the
sweep landing on the far vertex, 0 < |Δθ| ≤ 2π) each be checked at
validate or hold by construction, and never be decided twice. Which one
applies is a fact of the loop's provenance, carried by its type.

- **A table** (`ProfileLoop`: the fixture door, a hand-built loop,
  `map_scalar`) is checked: `Profile::validate` decides
  the three as ε-decisions at the validating scalar
  (`Gate::ArcStartOnCarrier`, `Gate::ArcLanding`, `Gate::ArcSweepRange`, and first
  that a table's stored radius is positive, `Gate::ArcRadius`) and refuses
  `InconsistentArc`. A check whose difference the scene cannot resolve
  at ε (its scale times the check's stated rounding bound in ulps past
  the band) refuses `ArcBelowSceneResolution` instead.
- **A loop the path lattice closes** (`ConstructedLoop`, minted at the
  lattice's closing by the builder and by every replay) holds by
  construction: `ConstructedProfile`'s validate doors, `pncad::validated`
  and the loft's constructed sections do not decide the three again. A
  construction's proof holds over the reals. A `Center` arc's landing
  is the path door's own predicate (`Gate::PathArcCenterEquidistant`), and
  a fillet arc's ends are the door's own decisions where its
  resolution decided the offset carriers tangent or a leg's fit exact,
  each made inline at every scalar (`Facts::Decided`); every other
  construction's facts are the identities it registers on the values
  it built (`BuiltArc`, `Facts::Registered`).
  - **At an exact scalar** (`Interval`, and the symbolic tier over it)
    the stored arc encloses the arc its construction proved, and the
    registered identities are the check. Re-deciding them could only
    confirm Zero or escalate on dependency width, never catch an
    inconsistency, so nothing is decided again.
  - **At a point scalar** (`f64`, and every scalar whose witness is
    inexact) the stored arc is the arithmetic the construction ran,
    which can lose the digits its proof is about. So the path door
    reads the stored form back once against the authored data, before
    the chain stores it (`seg::read_back_arc`):
    - its start on its carrier (the stored radius);
    - its landing on its end vertex;
    - a `Via` arc's carrier against the through-point `q` it was
      authored by, which the stored form does not keep;
    - its branch: the stored arc's signed length against the turn
      sense the construction states (a winding, a side, a corner's
      turn, the side of the chord `q` or a target lies on), since the
      other arc on the carrier lands exactly. For a `Via`, `Center`,
      side-run, tangent or fillet arc that sense is the same decision
      that fixes the sign of the quarter-tangent its sweep was computed
      from, so the read catches a defect after that sign, not one in
      it. A `Bulge` leg states no sense apart from its bulge, which is
      the authored data, and its branch is not read.

    Every constructed arc is read, however flat its stored form, except
    a `Bulge` leg whose authored bulge reads as a line: validation reads
    it as the line it was authored as, keeping no carrier.

    A miss is a loud refusal naming the step, the read, the authored
    point and the miss (for the branch, the turn authored and the turn
    built). It is `PathError::ArcMissesAuthoredPoint`, a kernel defect,
    only where both hold: the authored data's magnitude resolves the
    read, and the miss clears the read's own rounding at the magnitude
    it was taken at by the band. Every other miss, and any read that is
    not finite, is `PathError::ArcMissBelowSceneResolution`, with its
    recourse: a sound arc is never called a defect. A read in the band,
    or poisoned, escalates, for every arc.

    An arc whose end is on its carrier only to the door's inline
    decision (`Facts::Decided`) is read like any other, except that its
    landing is read against the end vertex moved along its ray from the
    centre onto the landing's circle, which leaves out the distance from
    the centre that decision admitted. What is read is the stored sweep,
    which no decision was about. So the read-back decides only what no
    inline decision decided, and none of these facts is decided twice.
- Giving up the provenance (`ConstructedLoop::into_loop`) makes the loop
  a table again, and it is checked.

## Enclosing tangency

A fillet rounds the corner between two legs with a blend arc tangent to
both leg carriers. For a circular leg of radius R the blend circle's
centre lies on the leg's **offset carrier**, the concentric circle of
signed radius ρ = R − σ·τ·r, where σ is the corner's turn sense and τ
the leg's sweep sense (`sugar::offset_radius`). ρ > 0 is the ordinary
tangency. ρ < 0, which is exactly σ·τ = +1 with r > R, is the
**enclosing** tangency: the only circle of radius r tangent to the
carrier with those senses contains the carrier whole, hence the corner,
which is a point of it, so the arc cannot touch the corner it was asked
to round. ρ < 0 on one leg forces ρ < 0 on its partner unless the corner
is degenerate.

**Decision.** The enclosing class is permanently unreachable: no door,
shipped or future, emits it, and a request whose radius demands it is
answered by a typed refusal, not by construction. An arc that cannot
reach the corner is not a fillet of that corner.

**Where it refuses.** `sugar::arc_fillet_trims` classifies ρ for every
circular leg (`Gate::FilletEnclosingCarrier`, linear band) as soon as σ is
decided, before any candidate centre exists; both legs are classified so
the bound named is the tightest. Negative refuses
`ArcTrimRefusal::EnclosesLegCarrier`, surfaced as one entry of the
refusal envelope below — `CornerReason::EnclosesLegCarrier { side,
carrier_radius, offset_radius, largest_tangent_radius }`:

- `side` is `None` when both carriers are swallowed (the ordinary case);
- `carrier_radius` is the class bound (necessary, never sufficient);
- `largest_tangent_radius` = (R₁ + R₂ − d)/2 is the existence bound the
  recourse endorses when the corner's two circular carriers define one.

Zero (r within ε of R, with those senses) refuses too, in its own words:
`ArcTrimRefusal::CoincidesWithLegCarrier`, surfaced as
`CornerReason::CoincidesWithLegCarrier { side, carrier_radius,
offset_radius }`. The fillet's centre is then the carrier's centre and
its circle the carrier itself, so no point of it is a tangent point. The
margin decided is ρ; the sentence names the carrier's radius and says
the two are equal, and the recourse is a smaller radius (the radii next
below may refuse in their own words, each naming its own lever:
`tests/fillet_centre.rs` follows them to a build). ρ in the band
escalates `Gate::FilletEnclosingCarrier`. ρ is classified once per circular
leg, on both legs, arc × arc and line × arc alike; only a ρ decided
positive reaches the construction, and nothing after reads its sign.
Both refusals ride the construction channel with the other corner
refusals rather than aborting the resolve, because the carrier pair's
other crossing turns the other way, where ρ is R + r, and may serve the
same radius. Each is its own reason, not laundered into a "no corner"
one: the corner exists; a fillet of it at this radius does not.

**Where the centre is placed, and what the joint promises.** The
fillet's centre P is placed by geom-core's `Circles` from the offset
radii (the product form, on line × arc as on arc × arc): the radical
foot and the half-chord are products of the clearances the gates
already decided, so where the clearances are decided well apart P lies
on both offset circles to a few roundings of the scene's magnitude,
however short ρ is (`tests/fillet_centre.rs` re-takes it over R from
1e-2 to 1e2 and ρ down to its band). Where the offset curves cross
nearly tangentially P slides along the thin lens between them by its
lever 1/sin θ, θ their crossing angle, with sin θ = sin(sweep): at a
small sweep and near a half turn. The joint, the stored tangent point,
is P pushed out along `P − O` to the leg (`Leg::tangent_point`): a point
of both curves, on the leg's carrier to a rounding of R and on the
fillet's circle to a rounding of r. Along them it is promised only to
the stretch over which the two curves agree within ε, as a crossing's
root is (geom-core's "Float rounding"): P's rounding across its spoke
slides the joint along the leg by that rounding times R/|ρ|, while the
fillet and the leg lie within ε of each other over `√(8·r·R·ε/|ρ|)`
about it. At a small sweep P's own slide runs along both legs at once
and the arc along itself, so it moves no point of the body either.

So no verdict reads a joint's place along its leg, nor the centre's
place along the offset curves at a small sweep. Reach
(`Gate::FilletLegReach`) is the sign of P's side of the line through the
leg's centre O and the corner (a straight leg's: P's height along it
from the corner); a centre decided past the corner on either leg rounds
nothing and its fit is not read. Fit (`Gate::FilletLegFit`) asks how far
the fillet's arc would move if the fillet ended exactly at the leg's
end (`Leg::fit`). Take the fillet tangent to the leg at its end A, its
centre P_A = O + ρ·(A − O)/R on a circular leg and A + n·r on a
straight one (n the normal toward the turn), on the leg's offset curve
by construction (`Leg::landed`). Then the margin is:

- under a quarter turn, P_A's clearance from the other leg's offset
  curve: `σ·τ·(ρ' − |P_A − O'|)` on a circular other leg, P_A's height
  over its offset line on a straight one (`Leg::clearance`). No crossing
  enters it. It grows by `s·|ρ|/R` per unit of run on a circular leg
  and by s on a straight one (s the sweep's sine), so the window in run
  is `K·ε·R/(|ρ|·s)`. The clearance is zero at P and again at the
  offset curves' other crossing P′, so it reads only where P_A is nearer
  P than P′. Where it is nearer P′ the landed fillet stands about P′, the
  arc moves by at least `|P_A − P|`, and the distance below reads;
- from a quarter turn up, the distance between P_A and P, signed by the
  run: the chord `2|ρ|·sin(Δθ/2)` of the offset circle, Δθ the angle at
  O from P to A, and `len − setback` on a straight leg. The window in
  run is `K·ε·R/|ρ|`.

The two readings agree to first order at a quarter turn, and the pick
between them, on `(t₁ − P)·(t₂ − P)`, is a choice, not a decision. The
pick by the nearer crossing is a decision about which fillet a landing
would be. At its switch the distance reads half the crossings' distance
apart, which the crossing's own decision put past the band. A decided
tangency has one centre on the line of centres, and reads the distance.

A margin within ε is a Zero fit: the fillet emitted is the one tangent
at the anchor, centred at P_A, its other joint P_A's foot on the other
carrier (both anchors where both legs fit Zero). Its arc lies within ε
of the asked one wherever ρ stands well clear of its band. Beside the
band, where the leg's circle and the fillet's differ by a few ε
everywhere, it lies within a few ε (3.3ε measured). A margin in the
band refuses and drops nothing. A margin past it builds at P, the joint
stored where P's foot is. The exact-fit window a recourse offers is the
margin's, read as a run on each leg (`Leg::exact_run`, the reach times
`R/max(R, |ρ|)`, leaving out the 1/s under a quarter turn, so it errs
toward the anchor).

**Which fillet a call asks for.** Every candidate on its corner's side
whose fit was read and not decided Negative stands in the one S8 ladder
(`fillet_select::first_in_ladder`), survivors and undecided alike, and
the call asks for the fillet the ladder ranks first. An undecided
candidate refuses only where it ranks first. Then whether the fillet
behind it is the answer is itself undecided, so the refusal is not a
lost answer. Behind a survivor it decides nothing.

A straight leg runs along its authored direction where it has one. The
refusal payloads carry the margin decided (`LegFit::margin`).
`tests/fillet_centre.rs` pins:

- the centre on both offset circles over a range of R and ρ;
- the Zero refusal, and the band and decided ρ beside it;
- the landing on either side, at the landed centre;
- a rival centre past the corner deciding nothing;
- a design reading the same verdict moved and rotated;
- a fillet turning 3e-5 rad reading one verdict in six frames;
- a 6° fillet's window in run, K·ε/s;
- a leg ending by the other crossing reading the distance, building the
  asked fillet, and one such design in six frames;
- an undecided rival ranked first refusing, a decided sliver ranked
  first building, and the asked fillet building with an undecided
  candidate ranked behind it.

**Near a half turn the crossing does not place the fillet.** There the
joints sit at opposite ends of the arc, and P's slide runs along the
arc's own normal at its middle, so the arc moves with P: a rounding of
either leg moves the middle by that rounding over `|u₁ + u₂| =
2·cos(sweep/2)`, u the unit directions from P to the joints
(`Leg::toward_joint`). No re-posing reaches a point of the body, so the
band reaches to the run's rounding reach, as the least turn's pole's
does (geom-core's "Float rounding"). After the crossing arm, for every
candidate on the corner's side, `sugar::arc_fillet_trims` decides
`reach·|u₁ + u₂| − 2·arm` on its enclosure's sign (`Gate::FilletHalfTurn`,
`least_turn`'s conditioning, the reach read through
`Tolerance::rounding_reach`). The arm is the session box, and the two
legs' roundings are summed, as the least turn's `2·arm` sums its two
directions'. A result not positive refuses
`ArcTrimRefusal::NearHalfTurn`, surfaced as `CornerReason::NearHalfTurn
{ chord, reach, radius }` on both doors (arc × arc and line × arc), the
sentence "the fillet turns so nearly a half turn that its legs do not
place it". Such a candidate yields nothing, and the corner refuses on it
only where no candidate survives. The recourse offers the radius that
builds when followed (`sugar::HalfTurnRecourse`, `HalfTurnRadius`):

- the largest radius that fits, where the offset curves touch (the
  decided-tangent arm builds it) and its fillet fits both legs, offered
  within the window over which the curves still read as touching;
- else a radius at or below which the chord from the half turn is twice
  its bound, a closed form (linear on line × arc, a quadratic's larger
  root under the asked radius on arc × arc), so the fillet turns clear
  of the class with room.

The margin is on cos(sweep/2), so it needs no side test and cannot
refuse at a small sweep, where the chord is near 2. A decided tangency
places one centre and reads no crossing. The class runs to
`2·asin(box/R)` of a half turn: about 0.023° at ε = 1e-9 and 23° at
ε = 1e-12. `tests/fillet_centre.rs` pins the review's lens and a line ×
arc cap refusing typed, the radius each names building, and the radius
named building on ten of the review's bodies whose legs do not hold the
touching fillet.

**What newly refuses, against the fitted gate this replaces.**

1. A fillet whose leg runs on past its joint by a stretch over which
   ending the fillet at the leg's end would move its arc by between ε
   and K·ε. It refuses and drops nothing. In run the window is
   `K·ε·R/(|ρ|·s)` (s the sine of the sweep under a quarter turn, 1
   beyond), wider than K·ε on a nested leg and under a quarter turn.
2. A leg whose ρ is within the band of zero: the fillet would be the
   leg's own circle.
3. A corner whose candidate ranked first by the S8 ladder has its fit in
   the band, where the fitted gate decided it, beside a candidate that
   fits. The rival may stand at the pair's other corner. It arises only
   where the rival's run is within its window.
4. A fillet within `2·asin(box/R)` of a half turn whose offset curves
   are not decided tangent: about 0.023° at ε = 1e-9 and 23° at
   ε = 1e-12. At 1e-12 that is a fillet rounding a hairpin, a direction
   turning by more than about 157°. The largest radius that fits still
   builds, through the decided-tangent arm.

Small-sweep fillets on nearly tangent legs, which the fitted gate
refused, build.

**What stays.** No construction is known to reach
`NoCornerReason::NoCornerSideCandidate`, since the class refuses
earlier. The pins are `tests/review_s2.rs`'s
`the_lattice_door_never_emits_an_enclosing_tangency`,
`enclosing_fillet_swallows_both_leg_carriers` and
`an_enclosing_leg_forces_an_equally_enclosing_partner`. The 3-D blend
verbs in `crates/sweep` are outside this decision.

## The fillet door never mints a joint the verify layer refuses

A fillet's constructed tangency is a claim about the carriers the loop
STORES, and a loop stores an arc as its chord and a carrier. Two things
can happen to that claim between the door's arithmetic and the stored
form, and both are refused at the door rather than left for validation:

- **The arc flattens.** A fillet whose sagitta `r(1 − cos(θ/2))` sits
  at or below ε is read back as a straight segment, its chord. The
  chord turns from each leg by half the fillet's turn over its own
  length, so at the shorter arm its joints turn by about four times
  the sagitta: within ε the declared tangency holds on the chord and
  the loop validates; in band the door escalates; past the band it
  refuses (`PathError::FilletArcFlattenedInStorage`; the levers are a
  larger turn or a larger radius).
- **The joint falls below scene resolution.** A joint's turn is read
  off its legs' headings, each a difference of coordinates at the
  scene's own magnitude over the length it is taken across, so levered
  by the joint's arm it resolves only to about that magnitude times
  2⁻⁵² times `arm/ρ`, at most about the magnitude times 2⁻⁵². Past the
  distance from the origin where that floor is coarser than ε, the
  joint cannot be classified, nor the stored carrier read against its
  own vertex (`PathError::FilletCarrierBelowSceneResolution`; the lever
  is the magnitude — the geometry nearer the origin, a radius no larger
  than its distance from it — not the turn).

Both read back through `seg::build_seg` and `seg::joint_tangency`, the
verify layer's own classifications, so the door's answer is the verify
layer's answer and no new predicate name enters the K stream. The
in-band twin of either is relayed as `PathError::Escalated` naming the
same classification. The pins are `tests/fillet_stored_tangency.rs` and
the three sentences' rows in `tests/fillet_recourse_followability.rs`.

**Every fillet gate's in-band verdict carries that gate's own recourse.**
Every decision the crate makes is a `Gate` (`src/gate.rs`), one closed
table giving each its `k_stats` name, its subject and its ending: its
own lever, and whether a smaller ε decides its margin. An escalation is
minted from a gate, and `PathError::Escalated` and
`ProfileError::Escalated` carry it, so each door derives its sentence
from the gate, the verdict and the door's site by an exhaustive match;
no ending is looked up by predicate name. The eight fillet gates' levers
live in `src/fillet_recourse.rs`, several gates sharing one because they
share a user situation (D4 ¶1's addendum). The door renders the corner
it was resolving with that lever and no coincidence tail: a fillet the
caller asked for constructs its joints, so "declare the coincidence"
names a declaration that does not exist. A gate whose margin is a size
the user may intend, and which a smaller ε decides in the request's
favour, adds the conditional, valued tighten — `Gate::FilletLegFit` on a run
in band only, since an overrun in band refuses at every smaller ε. Every
other gate ends in its lever alone: `Gate::FilletLegReach`, classified
against the exact-order band, which no ε moves. The
stored-form read is a site of its own (`EscalatedAt::StoredForm`),
whose escalations name the stored form's levers under the gate's kind,
and a guided replay names the parameter box first and the gate's lever
after it. Every funnel call takes a `Gate`, so no decision is named
anywhere but the table, and `tests/gate_endings.rs` holds each row's
ending.

Six of the eight take an in-band verdict from a request a caller can
author. `Gate::FilletLegFit` reads the run a fillet leaves on a leg against
the run's linear band, the band validation reads a segment's length on
(on a circular leg, in the currency of the centre — "Enclosing
tangency"), so a run validation would call degenerate is a Zero fit and
is never built, and one in the band escalates at the fit. Of the other two,
`Gate::FilletCornerArm` is shadowed by magnitude — its margin IS the lever
arm, so putting it in the band puts a length-shaped path gate in the
band on the same request — and `Gate::FilletLegReach` classifies against
the exact-order band, which no representable `f64` lies inside. One of
the six, the corner turn, is levered rather than radius-scaled, which is
why its sentence names the leg extent.

## The refusal envelope: every refusing crossing, named

**A refusal about a corner names the corner, and a refusal about a pair
names every corner it tried.** A carrier pair derives 0, 1 or 2 corners.
If any of them takes the fillet the resolve succeeds, so a refusal that
names a corner at all is `PathError::NoCornerOfPair { radius, corners }`
— one `CornerRefusal { at, reason }` per corner that refused, the point
beside the reason, and the deixis of every sentence is "this corner".
The requested radius is named once, on the envelope.

`CornerReason` has six arms, each with its own payload:
`OutsideAnchors(CornerWindow)` (the advance and reach windows),
`NoTangentCircle(NoCornerReason)`,
`AnchorOutsideTrimmedExtent { side, carrier, setback, available }`,
`EnclosesLegCarrier { side, carrier_radius, offset_radius,
largest_tangent_radius }`, `CoincidesWithLegCarrier { side,
carrier_radius, offset_radius }` and `NearHalfTurn { chord, reach,
radius }`.

Two refusals stay outside the envelope because they are not about a
corner. `NoCornerForFillet { reason, radius }` carries the pair-level
conditions that name no corner (`PathNoCornerReason`:
`CarriersTangent` and `CarriersDoNotMeet`, read on the carriers' own
metre margins, and `TurnWithinTolerance`, the corner's turn levered by
the shorter leg's arm or the anchors' separation, carrying both
factors and ending in its turn gate's recourse).

**Which corners are entries.** The resolve keeps two channels — corners
the anchor windows discarded, and corners that passed them and then
failed to admit a tangent circle — and the construction's channel
answers when it is non-empty. The entries are the whole of the answering
channel, never a pick from it, and therefore NOT every corner the pair
derives: a corner the author did not bracket is never listed beside the
answer about the corner they did. The channels stay separate for exactly
that reason — the envelope has one entry where only one crossing sits in
the windows. Merging them would re-rank nothing (nothing branches on
entry order, and both channels yield the same variant); it would only
add a sentence about a corner the author did not ask about.

**A refusal that names no corner outranks the envelope.** The pair-level
conditions (`NoCornerForFillet`) are facts about the pair; a per-corner
sentence in place of one of them would be a smaller and weaker claim
about a situation the whole pair is in. Nothing is
discarded silently: the entries such a refusal outranks are statements
about corners of a pair that has already been refused as a pair.

**Order is presentation, not truth.** Entries are sorted by the sum of
the distances from the corner to the two bracketing anchors, ascending,
ties on enumeration order — the first sentence is the corner the author
most plausibly meant. The sort key is an `f64` enclosure read of a
quantity nothing decides on; nothing in the kernel branches on the
order, and no entry outranks another. The pins are
`tests/fillet_refusal_envelope.rs`.

**One level down, the candidate.** At an arc-carrier corner the offset
carriers admit up to two candidate circles, and an anchor-fit entry
(`AnchorOutsideTrimmedExtent`) can have both of them round the corner
and overrun a leg. The entry reports the candidate nearest to fitting:
`fillet_select::nearest_candidate`'s ladder over the candidates' setback
pairs, the one home of "the nearest candidate at one corner" (a
candidate tie is unreachable by geometry, one candidate being shallower
on both legs). For that candidate it carries both legs' setback and the
extent each leg's anchor pins, and `radius_at_anchor`: the radius of the
fillet tangent to an overrun leg's carrier exactly at its anchor and to
the other carrier, the smaller over the candidate's overrun legs, each
leg's solution taken on the branch of the candidate it belongs to. The
tangency condition is linear in the radius on both leg kinds, so it is
a closed form at the site, not a search; it is `None` only where that
form degenerates. Beside it rides the same form with the anchor moved
toward the corner by half the fit band's coincidence threshold, the
far edge of the exact-fit band the rendering lands in.

The two numbers meter the two levers, each stated as the value to set
rather than an amount to add. A leg fits when its anchor lies at least
`setback` from the corner along the side, and moving the anchor along a
carrier that stays put changes `available` one for one, so `setback` is
the anchor's target; `radius_at_anchor` is this corner's bound for the
radius. The sentence names, for each overrunning leg, where its anchor
must lie, and the radius, each rendered strictly on the fitting side of
the exact value (the exact value's float can land on the overrun side,
so the rendering lands within the exact-fit band on the fitting side,
and the named fillet ends at the anchor):
"anchor that leg at least S m from the corner, or use a radius of X m or
less" (the sentence's cause clause has already given each overrunning
leg's setback and where its anchor is). It promises this corner's
anchor fit and nothing more; a smaller radius can still refuse at
another gate, in that gate's own words. Where `radius_at_anchor` is
`None` the radius lever is named without a value. A corner's recourse
is a closed `Recourse`, and a pair's one recourse is their exhaustive
merge, taking the largest radius bound among its corners. The pins are
`tests/fillet_overrun_nearest_fit.rs` and the two review probe suites
beside it (`review_fillet_overrun_nearest_fit_r1_probes`, `_r2_probes`),
and the radius lever's `tests/fillet_radius_at_anchor.rs`.

## The profile loop: format and tangency

Moved from DESIGN `[topology]` on 2026-10-17, verbatim. Bracketed ids (`[topology]`, `[coincidence]` …) are `docs/DESIGN.md`'s clauses.

- **Profile format**: a profile loop is a vertex chain whose segments
  are each a carrier plus a signed interval on it — a line (the chord
  between its two vertices), or an arc (centre, radius and signed sweep
  Δθ, |Δθ| ≤ 2π). Vertices are stored verbatim and are authoritative; a
  full turn is ONE segment at ONE vertex (|Δθ| = 2π), so a closed
  carrier is one edge. A segment also records the unit directions its
  construction made, a line's director and an arc's radial at each
  end (see `ConstructedSegment`). A line records its director and its
  length, minted together so that its start plus its length along its
  director is its end as a formula (`Stride`): the exact axis and the
  other component signed by the axis's sense, the chord's unit and norm
  from one read, or the length a verb stated beside the direction it
  drew along. The verb that drew the segment
  records them: a construction that has the direction holds it
  exactly, and a hop between two
  points is given its director by the one mint, which that hop's
  junction checks read too (the axis where a component of the chord is
  identically zero by the symbolic tier's structural question
  (ERROR-DESIGN E12), signed by a
  reading of the other component; the chord over its length
  otherwise). A line's stride reaches the chain only as its head holds
  it: a side a verb measured from the pen keeps that stride where its
  segment starts at the pen. Where the construction puts both of a
  line's ends on a held unit's ray, the line records that unit beside
  its chord read along it: a line×line fillet's run in along its
  incoming ray, from the ray's origin or a head trailing it on that
  carrier, and a first side that fillet retrimmed at the seam (its new
  start the corner moved along the side's director). Every other
  segment that starts at a tangent point has its stride minted from its
  own chord: a side or hop leaving a fillet ends where the pen does,
  off the tangent point's ray by up to the director's rounding times
  the setback, which a hairpin's setback carries past the band; so a hop a fillet trimmed records its trimmed chord's stride
  while its junction checks read the hop's director, two directions
  that agree over the reals. A table carries
  none, and has its minted the same way, once at validate. Each
  direction is a `geom_core::UnitVec2`, a unit by the maker that made
  it. A door that needs a direction or a line's extent reads it here,
  and the mint is the one place a recorded direction is the difference
  of two vertices divided by its length; validation's own segment
  predicates divide the chord again for their margins
  (`seg::ChordFrame`), and no door reads that quotient. The
  form is redundant (the vertices lie on the
  carrier, a recorded direction agrees with them, Δθ agrees with them
  mod 2π, 0 < |Δθ| ≤ 2π), and those
  consistency conditions are never trusted: each is either checked at
  validate (a table, whose lines' strides validation mints itself) or
  holds by construction (a constructed arc or line), proved by what
  built it over the reals and checked at the
  scalar it was built in, by an exact scalar's registered identities or
  by the door that built it reading a point scalar's stored form back
  against the authored data (a line's stride against its own segment's
  end; at an exact scalar a stride is its mint's form, which reaches
  that end over the reals, and is not read), and none is decided twice (where each
  is decided: `crates/profile/README.md`); a stored carrier is carried
  verbatim, including across scalars, and never re-derived from its
  vertices. The authored shape lives in the program, which is what a
  document stores and edits; the loop is its canonical cache, rebuilt
  from it and never persisted, and each arc mode's lowering is that
  mode's one conversion into this form. Each construction lowers what
  the user wrote into this form in the
  shape's own algebra (the radius as authored, the sweep as one
  `4·atan` of a quantity algebraic in the authored data, never an
  angle difference), so the symbolic tier, replaying the program, reads
  the authored shape through the stored fields. An identity the
  algebra does not close is registered by the construction that proves
  it, on the values it built; nothing about it is stored on the arc,
  and a copied or embedded arc claims nothing. The arc carrier is one
  type shared by the profile and the B-rep sketch segment. Bulge
  (b = tan(Δθ/4), DXF-compatible) is one of the path algebra's arc
  modes, lowered into this form once, at the algebra — not the
  storage. Winding is invisible to users (roles derive from
  containment). Downstream re-inspection of arc geometry uses the
  stored carrier data, never endpoint atan2.
- **Profile tangency**: each junction's tangency is a margined
  verdict. The PATHS constructors (`.fillet(r)`, the tangent
  continuations) author exact tangency by construction, verified, never
  trusted (`TangencyContradicted`), with fit gating
  (`TangentJointOutOfRange`); a junction decided Zero that no
  constructor made is a tangent joint all the same, recorded for the
  `unproven-coincidence` lint ([coincidence]); the sliver band refuses. Every
  zero-turn joint is a tangent joint. A junction's tangency is decided
  by its turn levered by the shorter of its two legs' arms
  (`seg::junction_turn`, `Gate::PathJunctionTurn`): one reading, at one
  arm, that the path door and validation both call; the sweep reads
  the same turn of the body's faces, levered at their reach; no new ε. The
  simplicity pass reads where a loop meets itself, never how far two
  adjacent segments run within ε of each other past their joint: that
  neighbourhood is the joint's own ([topology.census]). Whether a
  tangent cusp is a legal edge is decided where it becomes one, by the
  sweep's second-order arm. The tangent-joint
  set is derived at lowering, from the constructors and the junction
  verdicts, never stored.
