# `tools/` — the instruments, and the reading-boundary rule

Three crates that MEASURE the kernel and are no part of it. Each is its
own cargo root outside the workspace:

| Crate | What it is |
| --- | --- |
| `tess-meter` | the tessellation-budget meter's consumer half: the CSV schema, the counterfactual schedules, the split optimizer |
| `tess-lint` | the gate over that CSV |
| `k-lint` | the gate over the kernel-probe sweep |

`tess-meter` writes what `tess-lint` reads, and **the two share no code
on purpose**: no import and no constant. So when the format changes on
one side, the file fails to *parse*, and is never read into the wrong
columns.

`tess-lint` and `k-lint` share no code either. They share the rule
below. It is here because it is about both, and a rule kept inside one
of its two users drifts.

## The rule

**A gate knows only what came through its *reading boundary*, the one
place in the crate where text becomes readings.** So a check that the
boundary does not make is a check that the gate does not have. The
clauses say where such a check goes, and how it speaks. Each site that
carries one cites it by this path and its id, `CC1` to `CC5`.

The largest class is the *cross-column* check. Each lint has a private
`Admissible` enum, and a table of `(column, Admissible)` pairs which
says what each column may hold. An entry sees one field of one row.
Several of the producer's guarantees relate two fields, and no entry can
hold those.

**`CC1` and `CC5` hold for any reading. `CC2`, `CC3` and `CC4` are about
that table only**, so a check with no table in it does not cite them.

## `CC1` — at the reading boundary, and only there

**Scope: any reading.** A check on what the file says is made in the one
function that turns text into readings: `tess_lint::parse`, and
`k_lint::lint_csv`, which parses and scans in one pass. A smaller
reading that the function calls, as `split_cut` for the provenance line
above the header, is inside the boundary.

This gives the check one site on the path that CI takes. At a consumer
it would hold for that consumer alone, and the next could not see that
it is missing. It gives no type: a hand-built `tess_lint::Row` can hold
a pair that `parse` refuses, and says so itself.

## `CC2` — widen the admission when one column is prior

**Scope: the per-column admissions table.** Where what one column may
hold depends on another that was already read and checked, that other
becomes an argument to `admits`. So the table stays the one home of the
policy and of its message.

k-lint's `Admissible::Margin` is the case. A `NaN` margin is what
`Decide for f64` reports as `invalid`, and is wrong with any other
outcome. So `admits` takes the `outcome`.

Every column's `admits` then sees that argument. That is worth it only
where it is one column, already checked, and one that the other column's
value cannot change.

## `CC3` — check beside the table when neither column is prior

**Scope: the per-column admissions table.** Where two columns are each
fine alone and wrong together, neither is the other's condition, and no
entry can own the check. It is made once, at the boundary, when both are
read and before the row is built. That a whole block is there or absent
is the same thing over a block.

**Several such checks run in the order in which their blocks are read,
and a row that fails two reports the first.** The message names *a*
reading that broke. That is enough, since all it claims is that the file
cannot be read.

No list of the instances is kept here. Each cites this clause where it
stands.

## `CC4` — a producer-side entailment is not a disposition

**Scope: the per-column admissions table.** **Rely on a fact only if it
follows from what this row's own columns were admitted to say.** What
the producer's code makes impossible is checked all the same, because
the boundary cannot see that code. It is in another cargo root, and
whoever changes it there is told nothing.

An example: `Admissible::Extent` admits an edge of the trim box as any
finite number, so no entry can say that the box has a size (`u0 < u1`).
It looks implied: the producer counts no cells in an empty box, and
`span_opt_cells` is at least one. But a row with `u0 = u1 = 0` and
`span_opt_cells = 25` passes every entry. So `parse` checks the box
(`a_degenerate_trim_box_is_harness_breakage`). For the same reason it
checks `patch_cells = nu·nv` and `opt_cells ≤ patch_cells`, which
`tess_meter::columns` states in three lines.

## `CC5` — the voice, and the test for whether a check is owed

**Scope: any reading.** **Every refusal at the boundary speaks in the
harness voice**, `EXIT_HARNESS`, as a renamed column does. The producer
and the consumer disagree about what the file says, so what broke is the
reading and not the geometry. Each lint spells the constant in its own
`main.rs`, since nothing crosses these cargo roots.

**Whether a check is owed is not decided by how many columns it spans.**
`tess_lint`'s module docs state the test, and `tess_lint::Report` points
there. This page spans both roots, so a `k-lint` row that needs that
test cites this clause. At a reading boundary, three things follow:

- **An admission refuses what the producer could not have written, and
  never what the instrument is there to measure.** `cap_bands` counts
  some of `bands`, so a larger one is wrong arithmetic. `grid_cells`
  against `span_opt_cells` looks alike, but it is the ratio that the
  report is *for*, and real rows are on both sides of one.

  **So the equality case is chosen, and never left to habit.**
  `cap_bands == bands` is an ordinary reading, in which every band is
  bound by the cap. A `>=` where `>` belongs would fail the whole
  committed baseline.

- **A relation between ROWS is a join, and the same test decides its
  voice.** `tess_lint::parse` refuses a repeated `(scene, face)` in the
  harness voice, since nobody could make that reading. Rule 4 reports a
  re-key as a FINDING, since what it costs is a comparison that the gate
  claims to have made.

- **A check can be owed where the row cannot support it.** `worst_cert =
  0` is a face whose triangles are exact, and also one that refused
  before it certified anything. *Not yet*: nothing in the fresh sweep's
  rows tells the two apart, since only a full sweep fills the column
  that would (`dev_samples`). That is a finding against the producer
  (`work/budget/tess-lint-zero-certificate-two-meanings.md`), and not a
  reason to call the reading fine.

`tess-lint`'s rule 5 is no refusal at the boundary. The file was read,
and what is missing is a reference that its author supplies. So it is
worded like a harness message and exits `EXIT_FINDINGS`.
