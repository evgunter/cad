# Scratch: the rest ask wired onto `embed/rest-beside-a-spline`, with a trace

Never to be merged. It is 2f7bf6562a (PR 10176 before its last, tracker-only
commit) with `embed/rest-ask-wired` at daffa18c0b merged in and a trace added.
Conflicts were taken from the first side, so only the library is meant to
build: `topo`'s test code here was not compiled.

## Run it on one body

    cd demos/mini
    cargo build --profile ci-tour --example rest_trace
    READS=1 $CARGO_TARGET_DIR/ci-tour/examples/rest_trace spring 2> spring.txt

Bodies: `spring`, `cutaway_spring`, `lily_leaf_a`, `twisted_loft` and the
other skinned bodies whose name holds `twisted`. Several names may be given.
Without `CARGO_TARGET_DIR` the binary is under `demos/mini/target`.
`demos/mini` is a cut of `demos/tour` with only the scenes these need.

It prints on stderr. With `READS` set, each reading is a line:

- `NAMED part ...` or `NAMED rest ...`: the edge or vertex, its face, the
  face it is read beside, that face's kind, and the time;
- `READ ...`: the same reading's time, curve kind and answer;
- `VERDICT <body> off <switches>`: the whole ask's time and verdict.

## Switches

Environment variables, read in `clearance/part_distance.rs`; any value counts:

- `HULL_OFF`: no hull reading (`off_cell`);
- `BEND_OFF`: no bend cut (`bend_in_the_way`);
- `ALONG_OFF`: no reading along the cell's normal beside a spline face.

`HULL_OFF` and `BEND_OFF` together are PR 10051 alone. The example sets the
switches itself and overrides yours: it asks each body twice, first with all
on (`off none`), then with those two off (`off 10051`). For another
combination, edit the list in `demos/mini/examples/rest_trace.rs`.
