# EMBEDCHART — the endpoint census's injective.rs line (implementer brief)

Unit row: `work/embedchart/the-endpoint-census-reads-injectives-count-moved-to-259-and-103.md`
(P1, cost E). Read it first.

- **Branch**: `embedchart/endpoint-census`, from main `f194ee372aff14cc6b7af44b0c6909b93ea07fba`.
- **Review tier: single.** Bookkeeping over reads that already ship, with
  a soundness argument per read.

Read `briefs/trace-then-fix-common.md` (same branch) first; it binds.

## What to do

`geom-core` `certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`
(`crates/geom-core/tests/certified_endpoint_census.rs`, slow set) pins
`crates/topo/src/injective.rs` at main's count with a "Pinned red" note
(~line 794–860) citing this row. Since it was pinned, PRs 8236, 8266 and
8275 have moved the file again.

1. Count on main's tip. Then list every endpoint read in `injective.rs`
   that the census counts, diffed against the stale list in the note.
2. Disposition each new read in one of two ways:
   - it asks `is_certified()` by name;
   - it is safe at its site, with a one-line reason.

   The reasons follow the file's existing remainder-note classes: a read
   decided within the band; a read of a stored vertex the edge
   certificate pins; a chart-local read whose rounding the ε concessions
   name. If a read is neither, do not paper over it. File a row with the
   site and say why, and leave it counted as not dispositioned.
3. Replace the "Pinned red" note with the dispositioned list and the true
   counts, and drop the pin, so the census is green on its own and red on
   the next unexplained move.
4. Prefer a code change only where a read should have asked
   `is_certified()` and that is a one-line change; anything larger is a
   row.

The census is a slow-set test in `geom-core`: run it with
`--run-ignored` or the slow profile, as its doc says.

## Done

The common brief's "What must hold" and "Report". The census is green
with no pin, every read is dispositioned or filed, and the counts before
and after are given. Note in `work/embedchart/log.md`: no, the

