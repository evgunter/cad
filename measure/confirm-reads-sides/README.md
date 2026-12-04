# confirm-reads-sides: measurement (never merged)

Head measured: `embedcorner/confirm-reads-sides` at `0a36987332` merged here
(`ac2a38e893`), with `TMP_GATE` (ported from `2e4b624c`) and a `TMPSIDES`
print in `census::confirm_only` for every side finding the gate's confirm
makes.

- **Census door's 90-test set** (`census.sh`, `TMP_GATE=1`, dev, sweep `all`):
  90 passed, 0 failed (3883 s). `TMPGATE` lines 3171: 2897 Embedded, 97
  Crosses, 177 Refused. **`TMPSIDES` lines: 0** — the gate's new side
  reading refused nothing in the set, so every gate in it ran as before
  the change, and the before side equals this one by construction.
- **Tour walk** (`demos/tour`, `embed_walk`, release, eps 1e-9):
  `WALK TOTAL 82 of 85 hold`; `TMPSIDES` lines on stderr: 0. Its verdict
  column matches `embedcorner/closed-curve-vertex-alone-measure`'s
  `p2-walk.txt` line for line.
