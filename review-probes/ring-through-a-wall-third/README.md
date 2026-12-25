# Third look at PR 10527, at `96624bd591` against main `61e3382bf6`

These use `lib.py`, `n1.py`, `n4.py` and `s2.py` of
`review-probes/ring-through-a-wall/` on `borders/ring-through-a-wall-review`:
copy them beside those, build the two stages as that README says, and run
`python3 one.py head|base <module> <out.json>`.

- `t1`: five operations on each of 75 pairs (the ring at the cylinder's end,
  touching the wall from inside, two rings, a second operation on the mug),
  with volumes for inclusion-exclusion and names that claim to be whole.
- `t3`: 90 splits, many touching a rim or a corner, head's names against main's.
- `t4`: second operations inside a patch of a cylinder's wall whose pieces met
  round a vertex.
- `t5`: 70 random chains with a split at the end, and a pattern of rings.
