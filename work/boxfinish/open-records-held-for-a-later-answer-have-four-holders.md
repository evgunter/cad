---
id: open-records-held-for-a-later-answer-have-four-holders
kind: issue
title: A run's open record, held until a later answer settles it, has four holders
status: open
opened: 2026-12-25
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
