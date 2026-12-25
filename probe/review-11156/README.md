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
- Families added for the fix pass: `wlong` (five to seven wedges, each from a
  corner of its own, then the slab) and `bored` (a bored prism against a ball
  or a cylinder). Seeds used: `wlong 0 2500`, `bored 0 400`, `wedge 5000 7000`,
  `chain 5000 5900`, `grid 5000 5400`, `comb`/`nest 5000 5250`, `bores 5000 5150`.
  - `wlong 1400 1401`, `/sl Union`: refuses by a fate cut's end.
- `new_refusals.py <a.m>...`: what `<a.m>` builds and `<a.h>` refuses.
- `REVIEW_VOL=<tag>` prints volumes; `REVIEW_FULL=<end of tag>` the body with
  the operand faces each face holds; `holdings_share.py` checks those by area.
- Last look, PR 11263 (6c1454f54e) against main 8cbdcbd95a, seeds: `bored 1000
  1600`, `wlong 10000 12500`, `chain 8000 8700`, `wedge 20000 20700`, `seamtube
  0 64`, `pegs 1000 1400` one seed at a time under 1.5 s.
  - `wlong` 11609 and 12181, `/ls Intersect`: a face holds an operand face it
    shares no area with (`REVIEW_FULL=11609/ls`, `holdings_share.py`).
  - `wlong` 11121 and 11804, `/ls Subtract`: refuse `SlitFaceGlued`, `TipUnread`.
