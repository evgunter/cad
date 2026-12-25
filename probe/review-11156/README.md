# Review of PR 11156: probes (never merged)

- `crates/sweep/examples/review_join_order.rs`: `<family> <from> <to> [orders]`
  prints one line per Boolean. To run it on main, replace the body of `arm`
  (main has no `join_segments_in_order`) and `diff` the two outputs
  (`compare.sh`, `classify.py`).
  - `seamtube 0 64`: 39 operations build another body than on main.
  - `wedge 95 96`, `wedge 1252 1253`: a subtract main builds refuses.
  - `row 0 100`: the row's own document refuses on main and builds here.
  - `seamtube 0 16 12`: one operation's drawn orders give two bodies.
- `crates/sweep/examples/review_rows.rs`: the PR's three rows, linked alone
  (`cargo test -p sweep --example review_rows`).
- `REVIEW_M=<switch>[,<switch>]`, read at run time by the patched sources:
  `audit`, `nearest` (main's order), `lastpair`, `noheld`, `nokeep`,
  `chordonly`, `aimlast`, `anytie`, `hookdead`.
- `crates/sweep/examples/review_tube_box.rs <0|1|2>`: the square tube and the
  ball over a box of its height, width or bore, against four members. Slow at
  a height of 0.3: stop it by a timeout.
- `directions.py <a.m>...`: refusals and shared records, both ways, of `<a.m>` (main) against `<a.h>`.
