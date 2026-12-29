# Random feet, mouths, tops and floors: review draws (PR 12165)

Copy this directory to `analysis/review/` of a checkout of `62170a0d65a8`,
apply `switch.patch` there, and from this directory:

    COUNT=60 cargo run                 # random scenes from FROM on (SLIT=1: a slit's tip at a band's corner)
    cargo run ladder > lad0.txt        # every tenth request of the author's ladder, with volumes
    cargo run plain                    # round-ended slots, upright: HALF is the bulge of an end

Each request runs with the PR's readings off (`main` in the output) and on
(`here`). A scene says by an own reading in the plane whether the blend meets
what bounds the face, and each body is held to its volume, to
`validate_geometric` and `validate_pseudomanifold`, and at random points to the
side of the solid. `NEW=1` to `7` plants a fault in the new side, `FAULT` in both;
`SAY=1` prints the clear requests that both sides refuse; `CAD_TOLERANCE_EPS` sets
the tolerance.

`ladcmp.py` compares `lad?.txt` with the unpacked `before.txt.gz` and
`after.txt.gz` of `band/round-rim-corner`, as `lad_before.txt` and `lad_after.txt`.

`band_round_turn.rs` is the PR's own test helper, with three items made public.
