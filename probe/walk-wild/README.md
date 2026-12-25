# Never merge: PR 11002 with every polish ending at a random place

The tree is PR 11002 (`b8c389a48f`) merged with PR 11050 (`1a55cbb18e`), quickly resolved. For 11002 alone, take
`zz_wild` from the end of `answered_rows.rs` to that head. `WILD_N` is the draws a family; 150 gives 12,864 readings.

    WILD_N=150 cargo test -p geom-brep --lib -- --ignored --nocapture --exact curve_pair::answered_rows::zz_wild

`WILD <family> <pose> <turned> <w> WRONG` is an answer that lost a meeting; `WILDSUM` counts. Merged, two are left:
`Twice` 88 false 8 and `Twice` 383 false 6 (the generator's seed is 7 in the code). In both the stray pair is the
line's start against the spline's stop, a gap of millimetres, whose one-sided window proves a basin.
