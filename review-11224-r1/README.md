Review probes for PR 11224 at 004f7ce526 against main 590ae90d2c. Not for main.

- `probe_main.rs`: random pairs of ball, rod, cone, torus, barrel, round and twisted lofts through the four operations, volumes at 1024ε, 64ε and 4ε, and a ray-exit reference. `TOUCH=gap` puts the pair in near-tangent contact, `CONES=1` is the cone pair of `a_cone_with_a_ball_or_a_cone_in_every_order`, `FAR=m`, `PAIR=i,j`. It is its own crate without sweep's `read-pins-testing`, so held readings are not derived again. `REFK=512` is needed for a cone's apex: the reference in the `e9` files loses a sliver there.
- `cmp.py`, `cmpall.sh <tag>`: head against main. `cones_ref.py`: the cone pair's A∩B by slices.
- `mutants.patch`, `mutrun.sh`, `mutants.log`: planted faults, chosen by `R1M`.
- `g2.gdb`: time stamps of `refine_by_certificate`'s rounds.
