# editor-core

`editor-core` is the headless document layer, between the kernel's
operation crates (`profile`, `sweep`, `topo`) and any client. A document
is a value, so every client is a consumer of the same few doors.

- **The document** (`Doc<P>`, `src/doc.rs`) is the recipe (the DAG of
  `Node`s, DESIGN D8), its variables, the tolerance ε, its profiles'
  drawings (W1), appearance and metadata.
- **A document answers for one node out of a table of all of them**
  (`src/kept.rs`): which variables a node defines, whose space it is in,
  what reads it, what a variable's value is, which members a family has.
  Each table is built the first time it is asked of, so a client may ask
  of every node on every frame. Which of two spaces that read alike one
  is depends on the client's words for a node, so it hands them in
  (`Doc::space_index`). A write of the nodes, the variables, their names or
  the nodes' labels goes through a door that drops them all. Outside the crate
  there is no other way to write one. Inside it a whole map could be put
  in another's place, which drops none, and no code does that.
- **Every change is a `DocEdit`** through `apply` (`src/edit.rs`), which
  is pure. It returns the new document and what the edit maintained on
  the way. Undo is keeping the old value.
- **Edit doors decide edits; the solve decides states.** What is wrong
  with a mate on its own is refused where it is authored, by the solve's
  own admission. What is wrong between mates, or comes to be wrong
  later, is met at evaluation.
- **Evaluation** (`src/eval/`) runs the live nodes in a deterministic
  order at any scalar, and a failure poisons only what descends from it.
  It reuses a prior result by content key: the key hashes every bit an
  operation reads plus ε, so equal keys mean equal outputs (DESIGN D9).
  That holds because an operation reaches its operands only through the
  one list its keys hash (`src/eval/wire/reads.rs`). Two reads stand
  outside it, a clearance's `f64` rebuild and an instance's part run,
  each held by its own guard. A run that stopped short primes the next
  with what it finished and what the runs before it left, and the keys
  choose between them; what it had built of a part it was still in is
  built again (*Not yet*:
  `work/ux/an-edit-throws-away-a-parts-finished-work-when-it-stops-the-run.md`).
  A served result brings what was read off it: a
  body's gather where no door assembled it, and whether its pieces can
  be counted. `evaluate_reads` runs only what it is
  asked for, and its answer is a type of its own, so no door takes it
  for an evaluation of the document.
- **Persistence** is `src/persist/`.

This page holds how a sketch is solved (W1–W9), the union over copies,
and the profile-parameter lift (PP1–PP6). Beside it:

| Page | Subject |
|---|---|
| `VARIABLES.md` | how a variable is represented |
| `REFERENCES.md` | what a recipe reference may be |
| `src/names/README.md` | persistent naming |
| `ASSEMBLY.md` | assemblies and mates |
| `IDENTITY.md` | identity across time |
| `CHECKS.md` | checks and what they may refuse |
| `docs/ERROR-DESIGN.md`, `docs/DUAL-DESIGN.md` | the analysis lanes |

## Where in the code

| Decisions | Modules |
|---|---|
| Sketches W1, W4, W5 | `src/drawing.rs` (`Drawing`, `DrawingFault`, `Doc::drawing`, `Doc::read_by_profile`); `src/var.rs` (`Sketched`); `src/edit.rs` (`Sketch`, `SetHeld`, `Redraw`, `CarryDrawing`); `src/doc.rs` (`Doc::upstream_of`, `Doc::bind_definitions`); `src/eval/mod.rs` (`NodeErrorKind::LooseNumbers`) |
| Group boolean | `src/eval/wire.rs` (`images_apart`, `fold_members`); `src/eval/counters.rs` (`judgements`); `crates/topo/src/separation.rs` (`Separation::apart`); `crates/topo/src/boolean/nary.rs` (`Apart`, `nary_boolean_apart`) |
| Profile lift PP1–PP6 | `src/eval/wire.rs` (`prepare_profile`, `lane_profile`, `section_value`); `src/eval/mod.rs` (`ProfileLane`, `content_key`); `src/eval/anchor.rs` (`derive_naming`); `src/program.rs` (resolution at `T`); `crates/profile/src/structure.rs`; `crates/profile/src/path/program.rs` (`replay_recording`, `replay_guided`); `crates/profile/src/validate.rs` (`validate_recording`, `validate_guided`); consumers `src/drive.rs`, `src/stackup.rs` |

## Drawn numbers and relations (W1–W9)

How DESIGN's `[sketches]` is kept. A profile's step may read a *sketched*
number, *relations* over the profile's measures fix it, and the *drawing*
is the *witness*: the stored datum saying which solution is meant. What is
solved is a pure function of the steps, the relations, the values and the
witness. Following a solution along the path of edits is banned, because
the result would then depend on how the document was reached.

*Not yet:* relations and the solve
(`work/sketching/a-profile-states-relations-between-its-own-pieces.md`,
`work/sketching/a-sketch-has-no-constraint-solver.md`). So W2, W3, W6, W7
and W9 are not built, and only a hold fixes a sketched number. What the
document holds (W1, W4, W5) is.

**W1 — The witness is the drawing**, typed and keyed by variable. It
holds each sketched number, and each other value that the profile read,
as they stood at the last act that wrote it. The values are there
because an upstream edit can move what the profile reads: without them,
sliding a sketch's anchor past a drawn point would mirror the result in
silence.

- *A sketched number is a definition* (VR3) that names its one profile and
  holds where it was drawn, so there is no number without its place in the
  drawing. A hold is one flag beside it, which its own edit writes, and it
  copies no value: a redraw moves a held number like any other.
- *The other values are the document's table*, by profile
  (`Doc::drawing` puts the two together). They are every variable that the
  profile's evaluation reads, however far up: at its steps and what it is
  drawn on, in the definitions of those, and in each operation that they
  stand on. A number sketched in another profile is read as a value, and
  nothing beyond it. What is worked out from the profile's own numbers is
  no value read, and an edit that makes a value so drops it.
- *What has no value to record is left out*: another profile's loose
  number, which that profile refuses for, and what is worked out from one.
- *A drawing goes with what it is of.* Deleting the profile deletes its
  sketched numbers, named or not (VR7), and reports each that has a name.
  Dropping a step takes its unnamed numbers and leaves a named one, which
  still has to be fixed. The last number takes the drawing with it, and a
  deleted variable its value.
- *A copy never makes a drawn number one that was meant.* A profile's
  second writing would read its unnamed numbers again, so it is refused
  until they are named (VR7). A split and an inline carry the numbers, the
  holds and the drawing.

**W2 — The solution kept is joined to the witness by a homotopy.** Every
value goes in a straight line from the drawing's to today's, and so does
whatever the drawn numbers miss the relations by, down to nothing. Newton
iteration proposes a solution at each piece of the way, and a containment
`K(X) ⊆ int X` (Krawczyk or Hansen–Sengupta), on a box carried along with
the solution, proves that it is the only one there and that the Jacobian
is regular throughout. The number of pieces is bounded, and past it the
call refuses. The containment is strict and rounded outward, so it either
proves this or proves nothing, and what is not proved refuses.

- *The way is part of the rule.* Where the values can circle a place at
  which solutions meet, two ways round it end at different solutions, so
  "joined by some homotopy" would not name one.
- *A choice that a measure rests on*, an arc's turn or a fillet's
  candidate, is held from the step or the drawing, and refuses by name
  where it stops existing. A sign that a value states is a value, and may
  pass through zero.
- *Joints, trims and crossings are judged at the end only.* No measure
  rests on one, and a rough drawing often fails them.
- *A repeat runs at today's count all the way.* Its copies share one
  sketched number, so a new copy brings relations and no unknown. A
  relation that names a copy past the count is an unresolved read.

**A proved solution is used only where it is known within ε.** The proof
says that one solution lies in a box, and where relations nearly repeat
one another that box can be wide. How far a solved point can be from
where it is computed is a length, decided against ε by a named trilean
([verdicts]). One not shown to be within ε refuses, and names the
relations that nearly repeat.

**W3 — A refusal says where the way stopped**: the value reached and the
value asked ("follows until `w` = 90 mm, and 95 is asked"), and the
relations and pieces involved. It offers another solution only where one
is found and proved, and taking it redraws. It is never worded as over-
or under-constrained, which is W9's, and never as "did not converge".

**W4 — Only an act of the person writes the witness**: a committed
sketch edit, a drag, a change of the relations, or asking for it. A
rebuild under new values never writes it back, which would be following a
solution through the document.

- A drag is a path the user supplies, so it may author the proposal.
  Crossing the wall where the margin vanishes is recorded as their
  explicit intent.
- *Each act writes the values beside the numbers whole*, as they stand at
  it, so a drawing never mixes two moments. The numbers that it does not
  move stay where they were drawn.
  - Sketching a number (`Sketch`) draws it at the value it has. A step of
    the profile has to read it.
  - A redraw (`Redraw`) carries the numbers it moves and the values it was
    made with, as the edit's own data. They are each value that the
    profile reads, and no other.
  - Making a number ordinary again (`DefineVar`) takes it from the
    numbers. The profile now reads it as a value, so it is written among
    them where it was drawn: the value that the act gives it is a changed
    value.
- No other edit writes one. A hold (`SetHeld`) moves nothing. A split and
  an inline write in the other document what the last act wrote in this
  one (`CarryDrawing`).
- An edit of the steps, or of a definition above them, can leave the
  drawing without a value that the profile now reads. The next act
  records it.

**W5 — It is an ordinary node.** The profile's value is what replays from
the solved numbers, a refusal poisons only descendants, and the drawing
is an input to the content key.

- The key covers the drawing whole, the values beside the numbers among
  it. A change of one builds the profile again, and with every number held
  it builds the same.
- A formula elsewhere that reads a sketched number reads the profile's
  result, so its node depends on the profile (`Doc::upstream_of`), and two
  profiles that read each other's numbers are a loop. The profile's own
  steps read theirs inside it.

**W6 — What is certified when.** At every evaluation, W2's containment.
At `f64` the solver proposes; at an interval, that proposal is what the
containment is taken about, and nothing is solved again. A dual's
derivative comes from one linear solve at the solution. A residual that
may be zero is squared by `powi(2)`, never `x·x`, which an interval
bounds loosely.

**W7 — The contract is certification, not the iterator.** An engine
inside `build` must be bit-identical across builds and platforms: libm
transcendentals, no iteration order from a hash or a pointer, a stated
termination. One that is not is a proposer of seeds outside `build`,
with a small deterministic Newton polish inside. W2 is what makes the
answer right either way.

**W8 — Mates take the same contract**: a stored placement that a person
accepted, a solution that follows from it with a proof, and no jump. The
box is then in a chart that is a deterministic function of what is
stored. *Not yet designed:* the mechanism
(`work/msolve/mates-that-need-a-numerical-solve-refuse.md`). `src/mate/`
places instances by a constructive fold and stores no such placement.

**W9 — What is fixed is a function of the graph** of relations and
sketched numbers alone, exact and free of floats: too few relations, or
too many. It may key a cache and never reads a coordinate. What it cannot
see, relations that repeat one another by a theorem (the three angles of
a triangle), is a fact of rank at the drawing, and is said in its own
words: these depend on one another here.

- *The editor keeps an extra relation as a check.* A person often states
  what already follows. Where a new relation is implied and holds, the
  editor stores it as an assertion and says so. Everywhere else it
  refuses, and the refusal names that assertion. Where a later edit
  removes what implied it, the refusal for the numbers then left over
  offers it back as a relation. This needs assertions over 2-D measures.

## A union over copies

A union of copies is an ordinary `union` over a family of placements
(DESIGN `[repetition]`; REFERENCES DM4). Copies of one body have a fast
path, and it changes nothing about the answer:

- **That two copies are apart is certified, never declared.**
  `topo::Separation::of` builds one tree of padded face boxes over the
  one body, and `apart(maps)` tests each pair in that body's frame.
  Boxes that are apart mean solids that are apart. Boxes that are not
  prove nothing, and that pair goes to the union's ordinary judgement.
- **A certified pair is judged nowhere** (`topo::nary_boolean_apart`).
  The body is the one the full judgement gives, because a solid is one
  piece of material, so a family that is wholly apart is one solid per
  copy. `EvalCounters::judgements` counts what was judged.
- **Names are any union's**: each copy's carry its `Member` segment,
  keyed by the index variables' ids.

## The schedule

**What a run says does not depend on what finished first**: no result, no
record and no refusal. That is the principle, and the rest of this
section is how it is met today (`src/eval/crew.rs`).

- **A node starts once everything it reads has its result**, and waits
  for nothing else. A referenced part is built the same way, as a step of
  its own that its instances read. Among the steps that are ready, the
  one earliest in the document's order starts first, so a run on one
  thread is the serial walk.
- **A node is handed what it reads and nothing more** (`Slots`, in
  `src/eval/results.rs`): asked for any other node, it is told that there
  is none, whether that node has settled or not.
- **A result goes into its node's own place** and is read by its place, so
  this is the first of the two shapes that DESIGN.md allows (the indexed
  parallel map), with the reads as what starts each slot.
- **What could leak the order is put back in it.** The member budget is
  charged in the document's order before anything starts, so it runs out
  at the same node on any number of threads. What a step records is held
  apart and joined in the document's order at the end. A refusal, and
  whether a node ran again or was reused, belong to the node, and a run
  reports them in the document's order.
- **What a value works out late is recorded by each of its readers**, the
  first as the rest: a `⊔`'s census runs where one first asks for it, and
  is kept with what running it decided (`product::Counted`).
- **Two exceptions.** Which nodes had settled when a run was canceled is a
  matter of timing, so nothing may read it as more than that. What did
  settle is what the whole run would have made. And where two nodes
  panic, the run hands on the panic that came first: a panic is a defect
  of the program, and no answer about the document.
- **No step waits inside another.** Steps that run at once run in
  separate thread pools. In a shared one, a short node waits behind a
  long node's own parallel work, or is held under it on one stack.
- **The threads grow with the machine, and not with its square.** A run
  has as many seats as the caller's pool has threads, `n`. Each pool
  that it adds is half as wide as the last, down to one thread, and a
  step starts in the widest that is free. So the pools it adds have fewer
  than `3n` threads together, each seat past the first is one thread
  more, and a long node beside short ones has a full pool. The pools are
  kept for the next run, as long as those kept have fewer threads
  together than three for each that the machine runs at once; past that
  the ones kept longest end. A node on one of them has the stack that rayon
  gives a worker, as it would in the caller's pool. A caller whose pool is
  wider than the machine asks for more than are kept, and starts threads
  at every run.
- **Runs that go on at once each have their own threads.** Nothing in the
  crate starts one inside another: a part is evaluated on one thread, and
  so is each sample of a sweep.
- **A run that cannot be split is walked serially**: one in a symbolic
  session or under a shape report, whose decisions belong to one thread.

`evaluate_seen` keeps the run in progress (`Underway`) where another
thread can look at it (`RunWatch`). In it a node is settled, running,
waiting for a node that it names, queued, or stopped. A run that is
watched pays for the looks taken, a copy of its list of results for each,
and nothing for a step after which nobody looked.

A door that reads a few nodes is handed those alone (`Underway::reads`),
as soon as they have settled. Asked for a node past them, it refuses with
a standing of its own (`NodeStanding::NotAsked`), so a door that asked
for too little is told so and never reads a node as missing or failed.

## Results that outlive a run

**An operation belongs to what it reads, and not to the run that began
it.** That is the principle. A caller that evaluates one document again
and again holds a `KeptResults` for it, and each run (`evaluate_kept`) is
served from it and adds to it (`src/eval/resident.rs`, over the slots of
`src/eval/kept.rs`).

- **Nothing is worked out twice under equal keys**, at once or in turn. A
  step whose result another run is working out waits for it, and gives its
  seat back meanwhile, so what does not read it goes on.
- **An equal key is an equal result, with its record.** What an operation
  reads and no key says is held beside the result, and asked before it is
  served; `src/eval/resident.rs` lists it.
- **At most two versions of one node run at once for the document's runs.**
  The newest starts beside at most one that it replaced, and otherwise waits
  for one of them to end; those asked for between are never started. An
  operation cannot be stopped part-way, so ten edits to what a slow one reads
  start it three times at most.
- **A trial is beside the document's runs, and none of them**
  (`RunOf::Trial`): an act tried on a scratch copy before it is pressed, or
  a round of a takeover. What the document's runs made serves it, and what it
  made serves them, so an act that was tried is pressed for nothing. It
  moves none of the states below, and its operations are not counted among
  the two versions above, so that nobody waits for one that it does not itself
  need, another trial neither. What bounds them is who runs them: a thread
  that runs trials has one at a time, since a stopped run is over once its
  operation is.
- **A run that is given up for a newer one finishes what it has running and
  places it** (`Place`, `InstantiatePart`), so that a window has a body to
  draw, and begins nothing else. It places one body, never a family of
  copies, which may cost any amount. **A run that is canceled places
  nothing**, and says that it was canceled (`CancelToken::give_up`,
  `CancelToken::cancel`). What either finished is kept.
- **What is held is handed out before anything works**, wherever it is in
  the document's order and at one seat as at many (`src/eval/crew.rs`), so a
  window never waits for a body that an edit did not reach. A run that is
  canceled, given up or over its budget hands it out too, since it costs
  nothing. So does a run over a prior. A stopped run that finds all it needs
  held is whole. One over its budget is not: that is said of the document,
  whatever was held.
- **What is kept is the last three committed runs' states** (two in a
  browser's page), **and one version more of each node**, and nothing is
  weighed. So a drag leaves nothing behind it, and an undo runs nothing, nor
  does the one after it. What a trial used stays as long as its caller holds
  on to it (`KeptResults::trying`), which is while the act can be pressed. The
  rule is written once (`src/eval/kept.rs`).
- **A refusal is kept as an answer is**, but for a family's own: its members
  are kept each, and what refuses the family is asked again.
- **What can serve no other run is not kept**: that a part was not found, or
  the build of one that lacks a part; a refusal whose search for what builds
  in its place was cut short by a stop; and a clearance that nothing holds to
  the rebuild it read.
- **A run over kept results has threads of its own** for every seat, the
  first included, since a slow step of the run it replaced may still be
  going.
- A run in a symbolic session or under a shape report takes and leaves
  nothing.

**A drive has a store of its own** (`src/eval/store.rs`). It holds
the results of one document over many boxes, so its key holds the box; it
keeps every box's result until the drive ends, where this one keeps a few
states; and its leaves never wait for each other, since they share one
pool, where a run here has threads of its own and may. None of that needs a
second store (`work/ux/a-drives-store-and-a-documents-could-be-one.md`). *In
neither*: a part's own nodes, which are worked out inside the part's build
(`work/ux/an-edit-throws-away-a-parts-finished-work-when-it-stops-the-run.md`).

## Whose a name is

A name's ids are this document's, down to an instance's mark
(`RoleSeg::OfPart`), and the part's under it
(`src/names/README.md`, N1). Every document's mint chain starts empty, so
a part and a host whose first edits are equal mint equal ids, and only the
mark tells the two apart. **Every door that reads a name's node, read or
step as the document's own stops at a mark** (`Doc::spells` in
`src/doc.rs`), and never asks where the name is read.

Deleting a copy strands its names, since the mark is the copy's own id:
what reads one refuses and says so, and the document still saves.

A document saved before an instance marked its copy's names can hold a
part's name bare. No migration respells it. It loads, and what reads the
name refuses by name where it is evaluated, until a `Rebind` at the copy puts
the marked name in its place. The refusal says that the mark is missing and
offers the marked name wherever the body's table has the name but for the
marks, a mark of one of this document's instances among them. It says neither
where this document minted all of those ids for something else, since the name
is then this document's for all that it says, nor past an operation that
changed more of the name than the mark. A name that lacks only a mark inside a
part, which no save wrote, is not told so either. So the load door lets through
a name whose node nothing minted, which a door that writes a name refuses.

## The profile-parameter lift (PP1–PP6)

A profile is a program (`crates/profile/README.md`): *replay* elaborates
its steps into loops, and *validation* canonicalizes them. **Structure
is chosen once, at `f64`, for every scalar; only geometry is computed at
the scalar.** Two scalars that each chose could legally choose
differently, and would then disagree about which shape they describe.

**PP1 — The `f64` elaboration is the witness.** Pass 1
(`prepare_profile`) resolves, replays and validates at `f64` and records
every discrete decision. Pass 2 (`lane_profile`) resolves the same
program at `T` and runs guided: it takes each decision from the record
and re-runs its predicate at `T`. Agreement proceeds. An indeterminate
refuses `Indeterminate`, which tells the subdivision driver to bisect. A
definite disagreement refuses `Flipped`: the binding has left the
nominal's structure. Nothing is ever ranked at `T`.

**PP2 — The structure record** (`profile::ProfileStructure`) holds, per
loop, what replay decided (each fillet's gates, candidate and signs,
each step's span) and what canonicalization decided (role, containment,
orientation, segment shapes, joints). It is derived and keyed, never
persisted.

**PP3 — Orientation and the containment representative are taken from
the record**, not re-decided. Both are decided on bands an ulp wide:
total at `f64`, and undecided at `Interval` on nearly every input. What
they induce is verified instead, and the containment forest, an ordinary
predicate, is run again.

**PP4 — Names are pass 1's.** They are canonical indices, and PP3 pins
the order they index.

**PP5 — The key feeds both.** The `f64` program is the structural
identity, and the numbers resolved at `T` feed the key as well, both
channels of a dual (DUAL-DESIGN DL2), so a seeded or widened parameter
never hits the nominal's entry.

**PP6 — Every evaluation takes both passes.** There is no option that
embeds the `f64` geometry instead.

- **At `f64`, over the nominal bit for bit, pass 2 would reproduce pass
  1**, so it is skipped by a sealed per-scalar fact (`ProfileLane`), and
  the node logs what pass 2 would have decided, so that verdict logs
  compare across lanes. `tests/m10_p_lift.rs` holds both against a real
  pass 2. A box whose axis binds another value (the Monte Carlo lane)
  runs it.
- **A loft reads its sections' values at the scalar**, as an extrude
  reads its profile. The skin's structure is chosen on their value
  channel where they are points, and over a range is what every value
  shares, or a refusal. The walls are computed from the values, so a
  seed rides to them, and an arc's weight is an interval at `Interval`.
  A wall's knots are points, so sections whose averaged knots are not
  refuse there (`SplineError::CarrierKnotNotAPoint`).
- **The sketch plane is exact**: a profile's placed coordinates are its
  own with `z = 0` (DESIGN `[variables.kinds]`), and a loft's later
  sections are carried by slides and spins at the scalar.

## Open

- The sketch solver: adopt or write (DESIGN Q3).
- The mate-witness mechanism (W8; `ASSEMBLY.md` A1).
