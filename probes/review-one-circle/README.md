# Review probe of PR 11116, at 607a7b11bf

Wired into no cargo target. Copy `one_circle.rs` and `rim_rows.rs` to
`crates/sweep/examples/`, then `cargo build -p sweep --example one_circle`.

- `one_circle.rs <family> <seed> <count>`: two bodies about one axis that touch
  along `rho = 1, y = 0`, the lower one's top cut to another height in each of a
  few sectors, the upper one a part turn, so they may also overlap. Six operations
  a pose, against the volume that the two meridians give by quadrature.
  `JOBS`, `SECS`; `LOUD=1` prints refusals whole, `EDGES=1` every edge.
  Families: `wall`, `short`, `cone` (a ball on a cone), `plate` (a plane and a torus).
- `compare.py <main's lines> <head's lines> [x]`: what moved; with `x`, each answer lost.
- `mutants.patch`: switches in the kernel, one on by `MUT=<name>`: `face`,
  `face-sectors`, `last-sectors`, `face-reduce` (an edge's one face alone is asked), `first*`
  (the first glued rim alone), `cone`, `always`, `nopose`, `nocover`, `anyside`,
  `keep`; and `unread`, the one that mends the refusals below.
- `rim_rows.rs`: the author's rows alone in a binary, to run under them.

**Built by main, refused by the head** (`CurvedPierceUnsupported`): `wall` 421, 476,
813, 20741; `plate` 54, 134, 168, 390, 399, 485. All build under `MUT=unread`.
**A kernel fault for a legal input**: `plate` 113, `aUb`.
**Strips thinner than the zero** (`UnpairedLooseEnds`): `wall` 57, 131, 493, 542, 628,
20049, 20502, 20566, 20574; `short` 20112; `plate` 106.

## The fix pass, at 25f21ecd41

- Family `cones`: any cone (lean 0.01 to 30, both ways, solid or a bore) and its sphere,
  walls tall, short or down to the apex, the sphere off by a share of the zero.
- `mutants-of-the-fix-pass.patch`: `unread-answers`, `face-reduce`, `last-reduce`,
  `face-sectors`, `last-sectors`, `agree` (the first answer taken), `nocone`.
- `ClassificationInvariant`, "single-on-edge crossing without a flanking record", in a
  union: `cones` 4, 203, 286, 557, 769. All flush, with a step in band past the rim.
- Every ∖ and ∩ of a ball on a cone refuses `FallbackExtentUnsupported` at best (`cone` 106).
