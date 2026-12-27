# Probes of the review of a cone held at a circle, step 1

Kept as they were run, against the head `62aa88ccd5f` and main `465e6dda5c2`.

- `examples/`: programs for `crates/step-import/examples/`. `cone_corpus.rs` is
  the corpus driver: one line for each case. It reads `frustum_head.txt`.
  `cone_probe.rs` writes 4,000 cones' answers, and `scripts/oracle.py` checks
  them at 300 bits (it needs `mpmath`). `negzero_main.rs` is `negzero.rs` in
  main's spelling. `poles.rs`, `cone_probe.rs` and `negzero.rs` need the head.
- `trees/`: what each checkout had changed. `held.patch` is the build that holds
  revolved cones at a circle (`HOLD` in `scripts/runt.sh`). `mut.patch` is the
  mutants (`MUT` in `scripts/muts.sh`). `head.patch` and `main.patch` add a tally
  of every margin, which the corpus driver calls. `head.patch` also has a trial
  edit of `above_apex`, which is not the reviewed code: leave it out to compare
  the head itself.
- `scripts/`: how they were built, run and compared. They expect the checkouts
  `cad` (the head), `main`, `held` and `mut` under
  `~/.local/share/cad-work/review-cone-held`, and `scratch/` and `logs/` beside
  them. `fixtures.txt` lists the STEP files read, and its `~` has to be expanded.
