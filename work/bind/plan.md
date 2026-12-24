# BIND — the plan

the bindings' own housekeeping: the stubs, the tag pins, the censuses and the prose beside them

Opened 2026-09-20 by LIB's priority-seam cut
(`work/README.md`, Track size). Nothing dispatched.

## The slate

The board's load column counts P0, P1 and unbanded rows only (`work/README.md`, Track size), so nothing here adds to it. The board lists every row.

| pri | item | cost | title |
|---|---|---|---|
| P4 | `import-report-answers-a-bare-float-where-the-door-takes-a-length` | E | ImportReport.eps_in answers a bare float while import_step now takes a Length |
| P4 | `payload-rungs-behind-struct-payloads` | M | The payload-rung sweep's uncurated discriminants need one curation pass: carry each beside its carrier, or argue why not |
| P4 | `pncad-py-value-refusals-spell-family-words-as-literals` | E | pncad-py's Value refusals build a sentence with kind_name() on one side and a bare family word as a literal on the other, five times, on the public Python surface |
| P4 | `stub-check-never-compares-signatures` | E | test_stubs.py pins names but not signatures, so the options census's stub-to-door link is unchecked |

## Order

**By cost, and as drive-bys wherever possible.** Every row here but
`payload-rungs-behind-struct-payloads` is class `E`; dispatching them
one PR at a time would cost more than the findings do.

## Review posture

The repo-wide review tiers (`memories/orchestration-model.md`) apply.
The log names each unit's tier and its reason at dispatch.

## LIB's housekeeping rows, moved in 2026-11-03

LIB closed (`docs/doc-ledger/lib-leaves-the-tracker.md`). Its library
doors went to PYDOOR, and the 24 rows that are this track's kind of
work came here by `git mv`, ids and bodies unchanged: tag words that
name two facts or one fact twice, payload rungs and projections that
stop short, the prose census's soundness gaps, stubs and guides that
lag their enums, and Python test rows that pass vacuously or race. All
are P2 to P4, so none adds to the load. Thirteen were unbanded or
priced `D` and were banded and re-priced in the move; each row says so.

## From CENSUS (merged 2026-11-20)

**STATUS: OPEN (2026-09-11).** Opened in the tracker cut of 2026-09-11
(`docs/WORK-TRACKS-2026-09.md` addendum 3).

Branch prefix: **`census/`**. Away-channel tag `(CENSUS orchestrator)`.
A/B ordinal band **CENSUS = 3900–3999**.

### Charter

The repository's answer to "is this list complete?" is an instrument: a
census test or a gate that enumerates the real population and compares.
Where one exists it works. Where one does not, the list is hand-written
and drifts, and where one DOES exist but scans the wrong population, the
drift is invisible *and* certified — which is worse.

Every row here is one of those three shapes. They are one program
because the fix has one shape too: **find the one place the population
is declared, make every other site read it, and leave an instrument that
fails when a spelling is added.** A lane that has done one of these rows
can do the next.

The trap this program must not spring is the standing one in its purest
form — **the fix mints a fresh instance of the defect it closes**, and
naming that in your own PR body does not prevent it: a census added by
hand is a new hand-written list. An
instrument that enumerates by reading source text is a reader, and the
reader needs a guard of its own — which is the lesson GUARD's
`gate-roster-and-probe-census-have-no-reader-guards` is paying for on
the other side of the fence.

### Territory — none, and why

This program claims **no paths**. Its subject crosses every crate by
construction: the class is "a vocabulary with several spellings", and
the spellings are in `editor-core`, `viewer`, `topo`, `profile`,
`geom-core`, `geom-brep`, `sweep` and `pncad-py` at once. Each row draws
its fence in the PR that lands it and announces it to the owners; the
`keep_out` in `program.md` names the seven that are already known.

### The slate

| item | class | what it is | where the work lands |
| --- | --- | --- | --- |
| `S57` | **M** | Five known sites, but widening a crate-scoped guard to a concept needs a new instrument. | `crates/editor-core/src/names/emit_topo.rs`, `crates/sweep/src/blend/{build.rs,battery.rs}`, `crates/topo/src/face_normal.rs`, the anti-re-fork guard in `scripts/gates/*`; unswept `crates/mesh/src/walk.rs`, `crates/step-export/src/` |
| `census-sees-an-inert-attribute-but-not-a-missing-one` | **H** | Arrived from `inert-deny-unknown-fields-on-unit-enums` (2026-09-15); class estimated by that lane, order not yet placed. The census sees the inert attribute and is blind to the missing one. The walk is the easy half; the verdict key is a design call (which `Deserialize` types OWE the attribute) and the one confirmed instance changes what a document accepts. | `crates/test-utils/tests/deny_unknown_fields_census.rs`, `crates/editor-core/src/persist/mod.rs`, and the msolve instance `crates/editor-core/src/mate.rs` |
| `evaluationerror-stub-lists-five-reasons-and-the-door-raises-six` | **M** | From CENSUS-TAG-REACH. `pncad.pyi` hand-lists a vocabulary that now has a machine census (`EvalReason`); the stub says five and the door raises six. It holds the binding's other hand-kept word lists too: `ValidationError`'s undeclared `reason` and its two shapes, the vocabularies restated in `src/py/` doc comments, and `DimensionError.op`'s words. | `crates/pncad-py/pncad.pyi`, `crates/pncad-py/src/errors.rs` |
| `pncad-py-tests-rs-is-six-thousand-lines-and-carries-two-unremeasured-floors` | **M** | From CENSUS-TAG-REACH. **9162 lines** (`git show <sha>:crates/pncad-py/src/tests.rs | wc -l` at `c9c007ef6`; 6317 when filed, 6798 at the merge base, 7805 on `main` at `370bd6f41`) holding the taxonomy pin, three censuses, **four** source recognisers and their guards — three over Rust, one over `pncad.pyi`, the literal-attribution one 658 lines by itself; two magic floors (`>= 60` functions, `>= 500` literals) that nothing re-measures. CENSUS-ERRORS-ARRIVAL grew it 997 lines and CENSUS-ARRIVAL-RESIDUE a further 1357 (1544 added, 187 removed), and the row carries both sides of the split argument now — and records that its first re-measurement was born stale, that the correction then went stale at its own MERGE, and that the "two recognisers" beside the line count was itself a count the row never re-measured. The floors are the row; the split is the file owner's call. | `crates/pncad-py/src/tests.rs` |
| `sixty-one-tag-words-are-minted-by-two-or-more-maps-and-seven-are-read` | **M** | From CENSUS-PY-GETTERS (2026-09-15). `tags.rs` mints 61 words that two or more maps speak — `band` in sixteen, `escalated` in ten. Seven were read and dispositioned; **54 are covered by a scoping rule nobody read them against**. The instrument that holds the population to a roster landed with the unit; the judgement on the remainder did not. | `crates/pncad-py/src/tags.rs`, `crates/pncad-py/src/tests.rs` |
| `payload-attribute-names-are-spelled-twice-and-held-equal-by-nothing` | **M** | From CENSUS-ERRORS-ARRIVAL (2026-09-15); class estimated by that lane, order not yet placed. 67 `("word", field.is_some())` rows across four payload modules no instrument reads, naming 64 Python-visible attribute words; **31 of them are spelled a second time at a raise site under `src/py/`** and nothing holds the two equal. No live mismatch — the defect is that nothing would catch one. | `crates/pncad-py/src/{edit_payload.rs,check_payload.rs,mate_payload.rs,pick_payload.rs}`, `crates/pncad-py/src/py/`, `crates/pncad-py/src/tests.rs` |

### Order

**The `pncad-py` rows run first, as a block**: one crate, one class, and
a fix shape that is proven. The word rides a closed type, the type rides
the class where a class selects the door, and `tags.rs` holds the map
the inventory reads.

1. `evaluationerror-stub-lists-five-reasons-and-the-door-raises-six`
   leads, because it is the row that names a **live, user-visible**
   defect rather than a missing instrument: `pncad.pyi` is short of what
   the doors raise. Check the stub before touching a doc comment that
   restates a vocabulary: a pyo3 doc comment is the property's
   `__doc__`, so where the stub names the attribute and not its words,
   deleting the roster deletes it from `help()`.
2. `sixty-one-tag-words-…`: its instrument ships, and what is missing is
   the READING of the pairs nobody dispositioned, which is the kind of
   debt that stops looking urgent once the instrument is green. The two
   words the ring-contact and census-contact maps share are part of it.
3. `payload-attribute-names-…` is the same shape one file over, a word
   spelled twice and held equal by nothing. Its second spellings are a
   fact with a shelf life: each is a raise site that can move.
4. `pncad-py-tests-rs-…`, with the three lexer operations the mint
   reader hosts. Moving those wants TCOST's and TINT's assent.

**A finding on CIW's slate, NOT CENSUS's to schedule**:
`work/ciw/item-body-takes-a-const-generic-brace-for-an-item-body.md`,
recorded here only so a later reader does not look for it on this one.

`census-sees-an-inert-attribute-but-not-a-missing-one` is **H** and
couples to none of the others: the walk is the easy half, and the
verdict key is a design call about which `Deserialize` types OWE the
attribute, which is a reachability question about the type graph that no
text walk answers.

A later orchestrator may reasonably pull it forward, and the argument
for doing so is recorded rather than taken: its instrument is built, and
the longer it waits the more the one-directional census reads as the
finished answer. What argues against is that its design call wants more
of the tree swept first. Neither dominates today.

`S57` is the seam row: its call sites are landed here and its
anti-re-fork guard is `scripts/gates/*`, so the guard half is **filed on
GUARD**, never landed from here.

### Review posture

**No A/B protocol** (Ev, 2026-09-15). The band stays claimed for
bookkeeping; nothing draws an ordinal from it.

**One style review per unit.** A full correctness review is reserved
for the hardest units — the **H** rows on the slate and nothing else.

Both postures above were settled by Ev in chat on 2026-09-15, which is
why `git log -S` finds nothing older than this plan for either: the
attribution is the record, and the tree carries no earlier one to
check it against.

The scan-set rule this section used to state mechanically — a
correctness arm on every unit that changes what an instrument SCANS —
is **carried by each unit's dispatch brief, written by the
orchestrator** (Ev, 2026-09-15). It is **not** a standing clause in
`docs/prompts/reviewer-style-lane.md`, and **it is not going to be**
(Ev, 2026-09-15, asked directly): *"this doesn't go in
reviewer-style-lane because most implementation work does not refer to
such instruments."* That is a signal-to-noise ruling and it settles the
question — a clause firing on every unit everywhere would tax every
lane in the repo for a case the majority never meet, and a rule that is
skimmed is worse than one that is written per-unit by someone who has
read the diff.

So the obligation reaches a reviewer only because the orchestrator
writes it into that unit's brief, and a unit dispatched without it is
dispatched without the rule. **The trigger is therefore stated here
rather than left to per-unit judgement**: a unit carries the obligation
if it lands, changes, removes or relies on a census, gate, inventory or
source-text reader — **including one the unit itself creates**, which
is the case the first four units all fell under and the one easiest to
miss, because the instrument does not exist yet when the spec is
written.

The hazard it is drawn against is real and is not a function of how
hard the unit was: a census that stops seeing a population fails
silently, reports agreement over the set it can still read, and no test
goes red. So the brief for any unit touching a census, gate, inventory
or reader **names silent omission as a thing to hunt for by name**:
what does the instrument no longer read after this diff, and what would
it report if the population it exists to watch went missing entirely?
That question is cheap for a style lane to carry and expensive to
discover later, which is the whole argument for putting it in the brief
rather than buying a second lane for it.

Units that get that added obligation today: every **H** row, which gets
the full review as well.

### How the class column is read

`E` / `M` / `H` is a **dispatch estimate**, made on 2026-09-11 by reading
each row against the tree, and it is the axis this program's order runs
on. It is not a verdict on the finding and it is not in any header: no
field carries it, `work.py` does not parse it, and this table is the only
place it lives. A lane that finds the estimate wrong says so in its PR
and this table is corrected in the same PR.

- **E** — the fix is written in the row or obvious from it: one or a few
  files, no design question, no ruling, small diff.
- **M** — multi-file, or a small design call (where a shared home lives,
  what a door looks like), or a census or instrument to build first.
- **H** — cross-cutting, numeric or algorithmic, gated on a ruling, or
  spanning several programs' territory.

The cut that opened this program is `docs/WORK-TRACKS-2026-09.md`
addendum 3; it is a survey, and this plan supersedes it as the charter.
