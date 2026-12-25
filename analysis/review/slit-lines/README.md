# Probes of the review of PR 11175

Built on `zz_probe.rs` of `borders/lost-regions-by-extent-review` (shapes from a text
file, every tool order, one line a face), as a test target of `editor-core`.

- `faults.patch`, against `d44029c877`: `RFAULT=100` is main's reading in the same
  binary, so one build gives both sides. `RFAULT=1..4` are planted faults: the idle
  line's row on the other operand, no idle row for operand B, an idle row that borders
  nothing, and no body kept for idle lines.
- `genslit.py <seed> <n> <out> <M|F> [max]`: plates (whole, L, C, holed) with grooves
  whose tips lie in the top, and slots, with p's top pieces and walls by N2's text from
  the plan alone (`.want`). `F` does the same to a pocket's floor. Its walls do not merge
  where two lie in one plane, which `cmpslit.py` then calls wrong; its mode `U` is no
  oracle, since a wedge that rests on a top does not part it.
- `genrest.py <seed> <n> <out> <R|I>`: tools resting on the top, and intersects. Order
  against order only.
- `run.sh <name> [eps] [cap]`, `cmpslit.py <want|-> <main> <head>`, `diffs.py`, and
  `names.py` for edge and vertex names (run with `ALLNAMES=1`).
- `shapes/hand.txt`: corners, slits along and into slots, crossings, holes, nested ops.
  `b1.txt`: floors of pockets and steps. `t.txt`, `t2.txt`: the reduced refusals.
