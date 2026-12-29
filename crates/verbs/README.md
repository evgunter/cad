# verbs: the kernel verb vocabulary seat (VERB-SEAT-DESIGN)

`verbs` is where the kernel's operations are named: what each takes,
what it hands back, and which of its numbers end up stored in the body.
It sits above `sweep` and `topo`, whose operations it names, and below
`editor-core`, its only consumer. It is a crate of its own because the
vocabulary spans crates, and hosting it in either operation crate would
make one name the other's. (`profile::Verb`, the sketch program's, is a
different vocabulary.)

Two rules decide everything here:

- **Lowered data may sit beside the arenas; the recipe vocabulary may
  not.** Names at the document's door, arena keys at the body's door,
  one implementation under both. `Expr`, `StableName`, `RecipeNodeId`
  and serde stay in `editor-core` (`tests/layer_guard.rs`,
  `scripts/gates/kernel-serde-free.sh`). No kernel decision reads such
  data: whether two radii are one is a margin's to decide (DESIGN
  `[coincidence]`).
- **A commitment is an exhaustive match, held by whoever owns it.** So a
  verb added to the vocabulary breaks every place that owes it an
  answer, at compile time (DESIGN D3).

## §1. The kernel query seat

**S1 — Queries that need only a body live beside `Body`**, in
`topo::query`. They answer in arena order, and they are exact: they read
a carrier's kind tag and then only keys, so they have no margin, and a
null carrier or a stale key is an honest no. A torn link of a record
that did resolve panics (DESIGN `[failure.taxonomy]` row 4).

The kinds are `Curve3::kind` and `Surface::kind`, defined in `geom`
beside the enums they mirror. The one decided query, an entity's
distance from a plane, lives with the pose type it measures against, in
`editor-core`'s `pose.rs`.

`rim_of`, which returns the whole closed rim an arc belongs to, refuses
where a predicate would say no. It returns a set, and an empty or
partial set is an answer a caller would act on: a rim handed back short
is a fillet that stalls at a seam vertex.

**S2 — `select_where` is a wrapper.** `editor-core` keeps what is about
names (the atoms, their resolution, the tied-name rule, the refusals
that name a candidate) and delegates each test here (SELECT-DESIGN).

**S3 — There is no flush detector**, because a boolean glues every
coincidence its margins decide, and nothing is declared.

**S4 — No operation's door takes a band.** `Tol` witnesses the one
committed tolerance, so the band is a function of it and each door
derives it on entry. A caller could otherwise hand a door a band that
disagrees with the run's.

## §2. One verb vocabulary

**V1 — A verb is declared once, here** (`src/verb.rs`, `src/run.rs`).
`VerbKind` is the closed, payload-free list. The boolean's union,
intersect and subtract are three verbs over one payload, since every
commitment keeps them apart. Each verb owns three things:

- **Its door**, a method of its payload type, so no verb can be handed
  to a door that does not answer it. The payload holds parameters
  (scalars at `T`, entities as keys) and never operands, which the
  door's signature borrows. Two verbs share a door only where operand,
  result and scalar bound all agree. The door dispatches: every check
  and refusal is the operation's own.
- **Its birth record**, handed back whole as the kernel's own type
  beside the body. A verb without one cannot join, because the record is
  what lets the document name what the operation made. A draft makes
  nothing, so its record is the lineage, in which every entity descends
  from its own.
- **Its parameter→field flow** (§3), because only the operation knows
  where its numbers end up.

A payload has no equality, since whether two coordinates are the same is
a band's question. `Shell::run_shell` and `Draft::run_draft` need a
scalar that can certify, and take that as a value (`topo::ShellDoor<T>`,
`topo::DraftDoor<T>`), so code generic over every scalar still compiles
against them and a dual refuses where it has none to pass.

**V2 — Stable tags are commitments of their owners.** The content-key
tag is `editor-core`'s (`verb_content_tag`), the file's spelling is
`Node`'s, and Python's and the viewer's names are theirs; the kernel
says nothing about any of them. A tag is never reused, so a kernel
rename re-keys no file. The tag is optional: a verb the document cannot
author answers `None`, which keeps the censuses total, and a node built
over one is a loud mistake rather than a fallback number, since a wrong
tag is how a memo serves another node's geometry.

**V3 — `editor-core` states the correspondence once per verb**: which
slot feeds which parameter, how a selection becomes keys, which emitter
mints the names. Payloads in `Node` stay typed per verb, because that is
the document's semantics; one uniform slot map would trade a
compile-time check for one at run time. The lowerings are in
`editor-core/src/eval/wire.rs`, and where one serves two verbs the
difference is data (`editor-core/src/verbs/`).

**V4 — Verbs join one at a time, and nothing moves when one does.** The
seat holds the fillet and chamfer, the extrude and revolve, the three
booleans, the split, the shell and the draft. The rest (transform, loft, path
sweep, measure) are called by `editor-core` directly. A move changes no
file format, so each pins its spelling and digests first.

## §3. The parameter→field flow

**P1 — A verb declares which of its scalars reaches which stored field**
(`src/flow.rs`): a fillet's radius is stored in its band's wall, while a
shell's thickness only ever appears as `r − t`, which is neither number,
so it reaches none (VS-Q3: a derivation has no source here). A draft's
angle reaches none either, since what a wall stores is its normal. An
empty list is a statement, not an omission.

The document's content key reads the flow. A slot whose number is stored
has its expression written into the key beside its value, injectively,
each variable by its minted id (VARIABLES-DESIGN VR8), so that whether
the document *proves* two stored radii equal, which the
`unproven-coincidence` lint asks, is not lost to a memo hit on equal
values.
