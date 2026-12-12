# The unit: the gather reads the records of what it gathers

You are the IMPLEMENTER of
`work/boxfinish/a-documents-registrations-do-not-reach-its-products-gather.md`
(P1, cost M; review tier: single FULL review). Read the row first; it
is the specification. Then `docs/ERROR-DESIGN.md` E12 (a registration
is read by the node that made it and the nodes it feeds), the
geom-core README's "Asking a scalar's expression", and the doc
comments of `geom_core::sym::reads`, `geom_core::sym::apart` and
`NodeRecord` (its `over`). `apart`'s own doc names this row: the
sentence goes when the unit lands.

**Base.** Cut `boxfinish/gather-records` from
`origin/boxfinish/gather-carries` (PR 7723, the gather-carries unit, in
its last fix pass: the handedness guard). That lane keeps working on
its branch; merge it in when I tell you it moved, never rebase. Your
PR goes against `main` once PR 7723 has landed; until then push the
branch and open no PR.

Binding, by path: `docs/prompts/implementer-discipline.md` (in full),
`CLAUDE.md`. Foreground rule, both halves: never arm waiters or
background chains for your own builds or tests, and launch any job that
would outlive a 600 s foreground call `setsid`-detached to a log,
record its PID and poll it in the foreground; never end a turn with a
job running, and a hosted CI wait is the same case. Your own
`CARGO_TARGET_DIR` outside the checkout
(`/home/user/gather-records-target`), `CARGO_INCREMENTAL=0`, scratch
under `/home/user/gather-records-scratch/`. No Co-Authored-By trailer,
no model names anywhere. Push after every coherent commit.

## What the final state has to be

- The gather (`product::gather_sources`, `crates/editor-core/src/product.rs`)
  reads, in its own scope, the record of every value it gathers, in
  source order, through `geom_core::sym::reads`: the same door a node's
  reads go through (`eval::read_records`), not a second spelling of it.
- Each `Source` has the record of the value it came from at all three
  doors: a door's census over its pieces (`census_of`), a pick
  (`gather_pick`), and the plain read (`product_recorded`'s last arm).
  Today only the last holds a `NodeValue`; the first two build their
  sources from `eval::Pieces`, which carries no record.
- A piece that entered through an instance (`Piece::through`) has a
  record too. Say what it is: the instance node's, the part's run's
  (`parts_sym`), or both, and why that is what E12's "the nodes it
  feeds" means there.
- `Product::sym`'s record names what it read (`NodeRecord::over`), so
  a reader of the product receives what the gather's decisions stood
  on.
- A refused gather keeps its record (the row's "Also"): `ProductError`
  or its carrier has a place for it, and a replay's receipt is not
  short by what the refused gather decided. If this is more than a
  small change, stop at the opening note and say so; it then gets its
  own row, filed by you, and is not silently dropped.

## An opening note first (under 30 lines), then carry on

1. **Where the record rides**, with what each option makes true:
   on `Piece`, on `Carry`, or elsewhere. State it as what a piece IS
   (one sentence per field you add), not as where a field fits. A
   placement's copy and an instance hold their source's pieces under a
   motion: say whether the record is the source value's unchanged, and
   why a motion does not change what was registered.
2. **Order.** `sym::reads` says the order is part of the answer. Name
   the gather's order (source order: say what fixes it, and that it is
   the same in every replay) and what happens when two sources come
   from one value.
3. **Keys and stores.** Does anything keyed or persisted change when
   the gather reads records (`eval/store.rs` counts a record's `over`
   in its keys)? If a product's store key or a persisted document
   moves, say which and why that is right.
4. **The measurement the row says was never taken**: over the
   editor-core suites and the tour at the symbolic scalar, how many of
   the gather's decisions change (decided where undecided, or the
   other way) once it reads its sources' records, by door. Zero is an
   answer; then say which document you will build as the witness.
5. Your plan in five lines.

## Rows the unit owes (name the mutant each is red under)

- A product whose sources register reads them: `Product::sym`'s record
  reads a non-zero count, at each of the three doors (a door's census,
  a pick, the plain read), and through an instance.
- **A witness that a decision turns**: a document where a gather's
  decision at the symbolic scalar is decided only because a source's
  registration reached it. A count alone cannot fail for the right
  reason. If no such document can be built, say why in the note: that
  is a finding about whether the row's premise holds.
- Order: the same document replayed twice hands the same records in
  the same order; and a row that goes red if the order follows
  anything but the sources' (a map's iteration, an address).
- A refused gather's record is on the receipt.
- Nothing at `f64` or plain `Interval` moves: no session, no record
  (`read_records` returns early there; yours does the same through the
  same door).

Run, and say what ran: editor-core's fast set, the slow tests your
diff names, the tour's symbolic drives if a decision moved, the 1e-12
and 1e-6 rows of the touched crates, `demos/tour` and `demos/wild`
clippy if a public signature changed. Sweep (§5): every caller of
`sym::apart` and every constructor of `Pieces`/`Piece`/`Source`, with
what the pattern could not match. Run
`python3 scripts/work.py territory --base origin/main` and name any
coupled program in the report. What you find outside the unit is filed
(§6).

## Report

The opening note; then ONE report when the branch is whole: head sha,
the change in five lines, item 4's counts re-taken on the final head,
rows and mutants, the sentences made true or deleted (quoted), what
ran and what did not, deviations, rows filed. First line of every
message: your estimate of the time left.
