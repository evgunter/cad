# Line and arc probes

`prototype.patch` is a throwaway diff on the gate tip `9053a00a6d`, for
`work/embedgate/the-shared-vertex-departure-has-no-plane-through-a-line-and-an-arc.md`
and
`work/embedgate/tier-three-primes-link-cannot-read-a-line-and-an-arc-meeting-inside-one-planar-face.md`.
It is wired into nothing and is no evidence that a reading is sound. Each
part is off unless its variable is set:

- `LA_PROTO`: the plane through a line and an arc's tangent at a vertex
  shared alone, the arc read at order two along itself (`la_proto`);
  `LA_NOBEND` skips its check of the bend's side, `LA_NOPARTS` its test
  that the rate parts at the band.
- `LA_HORN`: a face held inside two edges read as two corners, in the
  tangent link.
- `LA_TAN`: a tangent meeting of two edges granted as a tie.
- `LA_LOG`: how each face is presented, and each stage of the link.

Run `git apply probes/line-and-arc/prototype.patch`, then
`LA_PROTO=1 cargo test -p topo --lib record_ties::line_and_arc -- --ignored`
(the drum's valid bodies' rows then fail, on `Embedded`), then `git checkout` the
four source files. For the bridge, `LA_TAN=1 LA_LOG=1` with `sweep`'s
`face_face_touch::a_bridges_floor`.

`gate-chain.patch` is the same with three more, for the chain behind the
`face_face_touch` tests: `LA_PASS` skips tier 3′'s tie refusals,
`LA_PAIRS` asks each face pair alone on a small budget and prints its
answer, and `LA_STOP` then ignores the question's own answer. Run with all
of them and `LA_TAN=1`. Apply one patch or the other, not both.

`touch-line-rim.patch` applies alone. It lifts a touch line by hand as a rim
of both faces and asks that one pair: `LA_TOUCH=1` ties the line, `LA_END=1`
classes it an end, `LA_ONEUSE=1` gives it one use a face, `LA_LOG=1` prints
each cell's presentations. Run with
`cargo test -p topo --lib la_touch_line -- --nocapture`.
