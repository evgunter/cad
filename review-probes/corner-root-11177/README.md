# Probes for the review of PR 11177

Not for main. Head `6595ff7d1`, main's merge base `66cac614`, and PR 10717's
first parent `5a491af1a`. All at `release`, `opt-level = 2`, without debug
assertions, and without `read-pins-testing`, so the held readings' second
derivation (PR 10503) is off.

`Cargo.toml.in` is the package, `@W@` the path of a worktree of the tree to
probe (`--features old` for `5a491af1a`). `src/main.rs <family> <lo> <hi>`:

- `fuzz`: lofted slabs under a tilted top and an end face; the end, the top or
  both moved. The oracle is the body's volume, corners and crossing counts
  from the wall's own curve, with no Boolean. `cmp.py` compares two trees.
- `loss`: the two-plane move the head refuses and main builds, against the
  Boolean's direct cut.
- `dome`: two planes over a domed wall, each section a closed loop.
- `peak`: an end face just under the top of a hump of the held section.
- `extra 0 0`: a square bore between the old and the moved end plane.
  `extra 1 0`: a mitre's strut under a tilted cap it crosses more than once.
- `hump 0 0`, `strut 0 0`: the kept held edge rises past the moved plane again
  beyond the first root, on a slab and on a mitre's strut.
- `tori`: the two-tori pads row, copied out of sweep's suite.

`door/door.rs` asks `plane_spline_root` directly, on curves with stated roots,
through a door that `faults.py` adds. `faults.py` also plants the faults that
`FAULT=<n>` switches on, and `tests/rows.rs` runs the PR's rows under them.
`results/` holds what each printed.

`rows-f<n>-<eps>.txt` is the PR's rows under fault `n` (0 is none), cut to the
verdicts; `rows12-*` are the four that ran out of time in
`rows-f0-1.37e-12.txt`, each run by itself.

Outward walks, asked for after the report. `rule` is the head with fault 2 (the
return to the old plane never refuses), which stands in for the changed rule:

- `out <lo> <hi>`: direct cuts moved out through a return; `out 0 0` is the
  implementer's pose, `chain-f0`, `chain-f2`, `chain-main` in `results/`.
- `chain`: moved out twice, one trough or more; a slab too short; a bore.
- `troughs`: two troughs or more (`.0` to `.2`), a slab that ends in the
  trough (`.3`). No Boolean in the oracle.
- `twist`: a twisted wall, one plane or two moved, against the direct cut.

## Round 3: head `4ebe003be`, main's merge base `816dc7d28`

Same build settings; the held readings' second derivation is off here too. The
head was run as the tree `faults2.py` makes, with no fault set. `results/round3/`
names the head `h2` and main `m2`.

- `ring`: two flats on a round-rimmed disc, whose common line pierces the torus.
- `thin`: planes nearly parallel (`.1`), or one move a thousandth of the other
  (`.2`), against the direct cut.
- `pair 0 0`: a corner of two planes moved out twice over a dip. `PAIR` is the
  slope, three heights and the far end.
- `depth/`: the walk's depth loop, copied, against dense samples.
- `faults2.py`: the faults of the two-plane walk. 3 and 4 force it outward and
  inward, 5 drops the start check, 6 the check of the landed place, 10 takes the
  nearest root, 14 the last edge's sense, 16 no walk. `rows-mut.txt` and
  `unit-mut.txt` hold the verdicts; faults 3 to 6, 9, 10 and 14 to 16 ran on the
  two-plane rows, and 1, 7, 8, 11 and 12 on the others.
- `persists.py`: does each corner live through the move, by a model of the wall.
- `hump.py`: is an excess over the direct cut one hump kept or one dip spanned.

`@S@` is a scratch directory whose `out/` holds the printed tables.
- `cap/`: a box under a spline cap, sides moved in with the cap held or moved.
  `cap-mut2.txt` is the head, `cap-m2.txt` main, `cap-seed-inside.txt` the head
  with fault 18: the trace's seed runs from the old corner on, not both ways.
- `cap <lo> <hi> 1`: uncut lofts, the end cap and one flat side moved in, against the direct cut (`loft-*.txt`). `*-6eecff7da.txt` are the head with the cap's cure.
