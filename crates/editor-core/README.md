# editor-core

`editor-core` is the headless document layer, between the kernel's
operation crates (`profile`, `sweep`, `topo`) and any client. A document
is a value, so every client is a consumer of the same few doors.

- **The document** (`Doc<P>`, `src/doc.rs`) is the recipe (the DAG of
  `Node`s, DESIGN D8), its variables, the tolerance ε, witness data,
  appearance and metadata.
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

This page holds the witness mechanism (W1–W9), the union over copies,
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
| Witness W1–W9 | `src/witness.rs` (`WitnessDatum`, `BranchCertification`, `WitnessBifurcation`); `src/edit.rs` (`ReWitness`, `ReWitnessBulk`); `src/doc.rs` (`Doc::witness`); `src/eval/mod.rs` (`NodeErrorKind::WitnessBifurcation`, `content_key`); `src/resolve/mod.rs` (`Diagnosis::WitnessBifurcation`) |
| Group boolean | `src/eval/wire.rs` (`images_apart`, `fold_members`); `src/eval/counters.rs` (`judgements`); `crates/topo/src/separation.rs` (`Separation::apart`); `crates/topo/src/boolean/nary.rs` (`Apart`, `nary_boolean_apart`) |
| Profile lift PP1–PP6 | `src/eval/wire.rs` (`prepare_profile`, `lane_profile`, `section_value`); `src/eval/mod.rs` (`ProfileLane`, `content_key`); `src/eval/anchor.rs` (`derive_naming`); `src/program.rs` (resolution at `T`); `crates/profile/src/structure.rs`; `crates/profile/src/path/program.rs` (`replay_recording`, `replay_guided`); `crates/profile/src/validate.rs` (`validate_recording`, `validate_guided`); consumers `src/drive.rs`, `src/stackup.rs` |

## The witness mechanism (W1–W9)

A constrained sketch has a discrete set of solutions, and the *witness*
is the stored datum saying which one the user meant. Selection is
`solution(constraints, params, witness)`, pure in those three. Following
a branch along the path of edits is banned, because the result would
then depend on how the document was reached.

*Not yet built:* the sketch solver
(`work/doctail/a-sketch-has-no-constraint-solver.md`). What exists is
the document's side of this contract: the datum, its doors and its
refusal types. No evaluation constructs `WitnessBifurcation`, and no
predicate is named `solver_branch_margin`.

**W1 — The witness is the committed solved assignment**: every solved
coordinate, at the last committed sketch edit, with the parameters it
solved under. Chirality, tangency side and arc orientation are derived
from it, never stored beside it. To the document it is opaque bytes
(`WitnessDatum`), kept per node, bit-exact, and accepted only on a node
that bears a sketch.

**W2 — Selection is certification, not search.** Newton iteration from
the witness proposes a candidate. A Krawczyk or Hansen–Sengupta
containment, `K(X) ⊆ int X` on a box holding both, decides: it proves at
once that the box holds exactly one root and that the Jacobian is
regular throughout. So there is no notion of "nearest". The margin is a
named trilean, and a small one escalates rather than selecting. The box
is inflated a bounded number of times, then the call refuses. The
interval lane runs the same containment and never solves.

**W3 — The refusal is `WitnessBifurcation`**, with a kind
(`FoldProximity`, the regularity margin is in the sliver band;
`AmbiguousBasin`, the box holds several roots; `ResidualFailure`, the
committed assignment is not a solution to ε), the margin against its
band, the entities and constraints implicated, and the parameters then
and now. It is the second layer of the diagnosis (DESIGN
`[open.sketch-solver]`): never worded as over- or under-constrained,
which is the first layer's, and never as "did not converge".

**W4 — Only a commit writes the witness.** It changes at a committed
sketch edit and at the recorded `DocEdit::ReWitness`. A rebuild under
new parameters never writes it back, which would be following a branch
through the document.

- `ReWitnessBulk` adopts many at once, and is legitimate exactly when
  the W2 certificate proves each old witness and its new solution share
  one region, since then no outcome changes. *Not yet:* `apply` checks
  only its shape (`work/doctail/a-sketch-has-no-constraint-solver.md`).
- A drag is a path the user supplies, so it may author the proposal.
  Crossing the wall where the margin vanishes is recorded as their
  explicit intent.

**W5 — It is an ordinary node.** The sketch's value is the certified
assignment, a bifurcation poisons only descendants, and the witness is
an input to the content key.

**W6 — What is certified when.** At commit, that residuals are within ε.
At the solve and in the interval lane, the containment. A residual that
may be zero is squared by `powi(2)`, never `x·x`, which an interval
bounds loosely.

**W7 — The contract is certification, not the iterator.** An engine
inside `build` must be bit-identical across builds and platforms: libm
transcendentals, no iteration order from a hash or a pointer, a stated
termination. One that is not is a proposer of seeds outside `build`,
with a small deterministic Newton polish inside. W2 is what makes the
answer right either way.

**W8 — Mates take the same contract.** A mate node can store points of
∏SE(3) in the same opaque datum. The box is then in a chart that is a
deterministic function of the witness. *Not yet designed:* the mechanism
(`work/msolve/mates-that-need-a-numerical-solve-refuse.md`). `src/mate/`
places instances by a constructive fold with no witness.

**W9 — The structural layer is a function of the constraint graph**
alone, exact and free of floats. It may key a cache and never reads a
coordinate. *Not yet built*
(`work/doctail/a-sketch-has-no-constraint-solver.md`).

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

An instance's copy carries its part's names as the part spells them, in
the part's ids, and an operation over the copy carries them inside its
own. Every document's mint chain starts empty, so a part and a host whose
first edits are equal mint equal ids, and a spelling alone does not say
whose it is. **Every door that reads a name's node, read or step as the
document's own first asks whose the name is where it is read**, and asks
it again of each name inside that one (`ReadIn::whose` in `src/doc.rs`):

- What is read there says, where it reaches either the node or an
  instance (`Doc::spelled_at`).
- Where that does not say, an id that the document minted is its own, live
  or deleted, and any other is a part's.

So a part's name stays a part's once its copy is deleted, or once the read
has moved off it: it is stranded, what reads it refuses and says so, and
the document still saves. The price is at the load door. A file whose name
holds an id that nothing minted is loaded as one whose part is gone, and
the name is stranded in the same way. A door that writes a name is
stricter, and takes a part's only where an instance's copy brings it in
(`ReadIn::brings_in`).

A read re-pointed from the host's body to a copy leaves one thing open:
whether the part has something by the same name. No document says that of
another, so the edit's notice says it depends on the part
(`Took::IntoPart`).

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
  seed rides to them. An arc section refuses at `Interval`
  (`SplineError::CarrierWeightNotAPoint`), because an arc's weight is no
  point there and the nominal may not stand for the box.
- **The sketch plane is exact**: a profile's placed coordinates are its
  own with `z = 0` (DESIGN `[variables.kinds]`), and a loft's later
  sections are carried by slides and spins at the scalar.

## Open

- The sketch solver: adopt or write (DESIGN Q3).
- The mate-witness mechanism (W8; `ASSEMBLY.md` A1).
