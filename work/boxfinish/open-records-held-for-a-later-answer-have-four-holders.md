---
id: open-records-held-for-a-later-answer-have-four-holders
kind: issue
title: A run's open record, held until a later answer settles it, has four holders
status: closed
opened: 2026-12-25
closed: 2026-12-26
priority: P1
cost: M
---


**Found by the review of PR 11148.** Four places keep open readings off the log
until a later answer says whether it rests on them, then put them there or let them go
(three as `k_stats::Detached` records, `Unrested` as a `Wanting`). Each has its own type
and its own two ways out:

| holder | what it holds | goes with |
|---|---|---|
| `OpenDistance` (`crates/geom-brep/src/curve_pair.rs`), `stands` and `passed` | distances left open at the band's far edge | a later reading that decides past them |
| `Held::runs` (`crates/geom-core/src/ladder.rs`) | the runs a ladder has read, in rung order | the climb's outcome |
| `Unrested::past` (`crates/geom-brep/src/curve_face/cross.rs`) | what each window of a crossing refusal rests on (`Left`) | a reader that answers past the windows |
| `PathMet::windowed` (`crates/topo/src/region.rs`) | the records of the crossing readings that refused over windows | the path's answer |

They differ in how fine they hold. `Unrested` holds each window's own part, and a
region path the whole reading, since a crossing refusal has put its parts on the record
by the time it leaves `geom-brep` (`Unrested::rests`). So a path that passes over one
window of a reading and rests on another has no way to say so.

**Done when** one holder in `k_stats` serves the four, or the ones that stay apart say
why; and a region path can hold a window's own part.

## Read 2026-12-26 (nothing run)

Are there only four? A search for `Detached` in `crates/*/src` finds three more of the same shape
in `crates/geom-brep`, each with its own two ways out:

- `Walk` (`curve_pair/span.rs`): the walk over a span, `rests` splices it and `done` supersedes it.
- `PlaceRead::record` (`curve_pair.rs`): a parameter's place, held until `pair_both` knows whether
  its outcome rests on it.
- `definite_over_in_band` (`locus.rs`): a plain argument, `axis_log`, superseded where the gap
  reading decides and spliced where it does not.

`Beside::Open` (`curve_pair/pose.rs`) holds an `OpenDistance`, so it is the first holder again.
Next step: a shared holder is measured against these too, or the row says why they stay apart.
`Walk` is the nearest to a plain one: a value, its run, and the two exits.

## Closed 2026-12-26

`k_stats::OpenRuns` is the one holder. Its runs stand (`stands`) or are passed over with
the reason said (`passed`), and stand where neither is said. It serves `OpenDistance`,
`PathMet`, `PlaceRead`, `Walk`, the two runs of `Span::read_steps`, the sides of
`Span::place_root_by`, the sags and the second order of `contact_verify`, and what
`chain_parity`, `spline_trim`, `spline_region` and `pcurves_rings` held in a `Pending` of
their own.

Three are not it:

- **`Held`** (`crates/geom-core/src/ladder.rs`) settles each rung's run by itself, where one
  answer here goes for them all.
- **`Unrested`** (`crates/geom-brep/src/curve_face/cross.rs`) holds no run: a window keeps the
  one escalation that it would leave, a `Wanting`.
- **`axis_log`** (`crates/geom-brep/src/locus.rs`) was one run beside its own answer, and is a
  `Sealed`.

A reading that is tried and settled at once, before the next is asked, is not held for a
later answer and is no part of this: `crates/geom/src/curves/one_foot.rs` and
`crates/geom-brep/src/certify.rs` settle theirs by hand, among others.

Two sites in `curve_pair/walk.rs` read a `PlaceRead` for its place and let its record go
without a word. They now say so (`place_choosing`, ledger row F84).

A region path that holds a window's own part is
`a-region-path-holds-a-crossing-reading-whole-and-not-each-windows-own-part`.
