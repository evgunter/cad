# The mutants and probes of PR 10816's review

`mutants-and-probes.patch` applies to `ec8845c2e` and is not built by the
workspace. It adds:

- **mutants of the face reading**, switched on by number in `ZZ_MUT`
  (`face_reading::zz_mut`): 4 reads no joined run at all, 13 leaves out a
  place not decided apart from the root, 12 the same at either end of the
  run, 3 takes out `leaves_at_the_end`, 5 and 6 change which place is
  answered, 9 and 10 take out the plane line lane's arm and its re-reading
  of the same face, 11 the arm for an edge with both ends on a wall;
- **`zz_body_plane`** (`planar_lane_rows.rs`): 240 operations on a prism
  whose edge ends on a brick's face plane, held to clipped-polygon volumes;
- **`zz_fuzz`, `zz_gap`, `zz_circ`, `zz_scalars`, `zz_slow3`**
  (`reduce.rs`): lines, circles and cubics over a brick's edge and a cap's rim.

The two batteries run under a mutant as their README says, with `ZZ_MUT` set.

The row `a_joined_run_over_the_faces_edge_reads_alike_at_every_scalar`
(`reduce.rs`, `end_rule_rows`) is **red on `ec8845c2e`** at ε 1e-6, 1e-9 and
1.37e-12: at `Interval` a cubic whose edge meeting is past its crossing
refuses as `BesideTrim(Member)`, where `f64`, `Dual64` and main at every
scalar read no interior.
