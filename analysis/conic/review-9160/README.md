# Reviewer probes for PR 9160 (`conic/far-touch`)

Not part of the suite. Apply the patch to head 6ee4535ffb, run, then discard.

- `probes-at-6ee4535ffb.patch`: the `REVIEW_MUT=nodoor` bypass in
  `curve_pair::read_within_rounding_reach`, the `review_in_box` row
  (`far_graze_rows.rs`), and the point dump `review_probe_dump_points`
  (`geom/src/curves/conic/door_rows.rs`).
- `oracle_per_coordinate.py`: 60-digit oracle (needs `mpmath`) over a dump,
  each coordinate against its lever.
- `sweep_row_head_then_main.sh`: the loft row on the head, then on main.

The first review's files at c9142e7332 (the `min` and `half` mutants, the
whole-conic oracle) were lost with the container and are not here.

    REVIEW_MUT=nodoor cargo nextest run -p geom-brep review_in_box --no-capture
    REVIEW_N=5000 REVIEW_DUMP=/tmp/dump.txt cargo nextest run -p geom review_probe_dump_points
    python3 oracle_per_coordinate.py /tmp/dump.txt
