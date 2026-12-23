# Football rim probe

For `work/embedgate/the-end-arm-refuses-a-rim-at-once-for-a-face-stuck-at-a-vertex-off-the-rim.md`.
`end-stuck-probe.patch` applies to the gate tip `9053a00a6d` and is not
wired into any target:

- with `PROBE_FB=1`, `injective::departure`'s end branch prints each
  call: the pair's faces and kinds, the end's class and its read,
  whether a face is stuck, the presentations' errors, the cells and the
  walls;
- with `PROBE_FB_FIX=1`, a face counts as stuck at the end only where its
  stuck vertices hold one of the edge's ends (the prototyped fix);
- with `PROBE_FB=1`, the `Cusp` exit prints its pair.

Run with `git apply`, then e.g.
`PROBE_FB=1 cargo nextest run -p sweep --test all --no-capture -E 'test(/the_football_revolves::/)'`,
and `git checkout` the file after.

`stuck-exit-probe.patch` applies to the same tip on top of the first.
With `PROBE_P3=1`, `first_order` prints, before its stuck-together
test, each pair with a face unpresented: the faces and kinds, the shared
cell, both presentations' errors and both stuck loci. On the part-way
lune it shows the caps presented against the sheet, which is
`Structural` at the cusp, so `stuck_together` never fires.
