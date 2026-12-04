# Census door, frozen head 1ebad3427 against main's walk (review probe, never merged)

This branch is the frozen head merged with `embedcorner/tied-interim-measure`'s harness.
Runs: `cargo nextest run --release -p sweep --test all` over the 155 tests of
`measure/tied-interim/tied-tests.txt`, `TMP_GATE=1`. Main's walk is the same binary with
`TMP_NO_TIE=1`. The head's diff from main is the interim alone.

- `cmp.txt`: `cmp.py main.log head.log`, walks matched by (test, order, door, scalar, solid, faces).
  2895 walks, no key mismatch. Walk time 855.9 s on main's walk, 22.7 s at the head.
- `head-refusal-depths.txt`: every refusal at the head, by site and depth.
- `head.fails`: the 4 tests red in this harnessed run. The same 4 are red with `TMP_NO_TIE`.

## Mutants and the 8142 merge (dev profile, opt-level 1 as CI)

- `mut.py` builds the mutants `before`, `nonear`, `first`, `straight` on a clean frozen-head tree;
  `mut2.py` builds `drop` (`mut.py drop` did not compile).
- `merged-8142-reds.txt`: the frozen head merged with PR 8142 at `04fefe7f45`. Conflicts were
  resolved by keeping both `Facts` fields (`tied` and 8142's `ties`) and taking 8142's side of
  the docs and the kiss row. Run filter
  `test(/kiss|cusp|lune|crescent|knife|valley|a_plane_tangent_to_a_hole|tied_vertex|slit_tip/)`:
  160 run, 4 red.
- `8142-alone.txt`: the same 4 rows on 8142's head alone. 3 pass there; `pi_seam…` is red
  on 8142 alone too.
