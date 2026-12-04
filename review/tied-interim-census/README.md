# Census door, frozen head 1ebad3427 against main's walk (review probe, never merged)

This branch is the frozen head merged with `embedcorner/tied-interim-measure`'s harness.
Runs: `cargo nextest run --release -p sweep --test all` over the 155 tests of
`measure/tied-interim/tied-tests.txt`, `TMP_GATE=1`. Main's walk is the same binary with
`TMP_NO_TIE=1`. The head's diff from main is the interim alone.

- `cmp.txt`: `cmp.py main.log head.log`, walks matched by (test, order, door, scalar, solid, faces).
  2895 walks, no key mismatch. Walk time 855.9 s on main's walk, 22.7 s at the head.
- `head-refusal-depths.txt`: every refusal at the head, by site and depth.
- `head.fails`: the 4 tests red in this harnessed run. The same 4 are red with `TMP_NO_TIE`.
