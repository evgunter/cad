# Probes of the review of PR 11914 (never merged)

- `hunt.rs`: drawn cuts by tools whose solids touch or overlap, each held tool face
  checked against points placed in the result's face and in the tool's. Families:
  `chain ring laps cells step lapround round saddle nearbox` and more.
  `hunt <family> <first seed> <count> [v]`; `hunt price <boxes>` is the CPU of one cut.
- `docs.rs`: the towers document with the seat near a wall (`near`), over a box of
  places (`box <seat> <half>`), what it refuses with (`say a|l`), and prisms in every
  order (`rand <seed> <count>`).
- `mutants.patch`: the mutants, chosen by `RV_MUT`; `kernel_rows.rs`, `doc_rows.rs` are the
  PR's own rows ported to run on them.
- `Cargo.toml.head` and `.base`: the crates, by path to worktrees of the frozen head
  and of its merge base.
- `out/`: what the runs printed. A `WRONG` of `nearbox` is a strip just past the band
  that the grid missed.
