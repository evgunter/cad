Probes of PR 11794 at 93dcecb74a. Never merged.

- `toggle.patch`: on the head, `topo::PROBE_MODE` picks the doubt: 0 the head's, 1 main's middles,
  2 `Open` as in band, 3 in band as `Open`, 4 near and far swapped, 5 the flat test dropped.
- `hunt.rs`, `doc.rs`: the two bins of a crate of its own (`harness.Cargo.toml.txt`) over that tree.
  `hunt one 0 3.102e-9 8.985e-9 1` is the box that keeps a cut its nominal moves, with nothing open.
  `doc 0 32 through and` is the same as a document; `doc 0 32 -0.5 union` the wide box.
- `rows.rs`: runs place.rs's unit rows, and two probes in `toggle.patch`, off the library.
  `PLACE_MODE=<0..5>` picks the doubt, `CAD_TOLERANCE_EPS` the epsilon. Mode 5 passes every row.
  Build it as a topo-only crate: it needs no editor-core.
- Mode 6: every divided corner is cut anew. `anew.rs <seed> <seconds>` holds it against the head over
  poses on a tenth's grid. `members.rs`: which members of a box read as the nominal. `off.rs`: boxes off centre.
