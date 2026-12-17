---
id: the-pr-gates-python-job-runs-the-teapot-spout-union
kind: issue
title: The PR gate's python job spends about 27 min evaluating the teapot's spout union, which the Rust suite already runs only at the nightly
status: closed
opened: 2026-12-03
priority: P2
cost: E
closed: 2026-12-03
pr: 8115
---


## The finding

Two `TestTeapot` rows in `crates/pncad-py/tests/test_north_star.py`
(`test_the_spout_is_placed_and_the_handle_is_a_tube` and
`test_the_handle_join_builds_and_the_spout_join_builds_or_refuses_typed`)
took 1,106 s and 493 s of the Python suite's ~1,640 s on the PR gate (run
47067059271, job 144118406519). They evaluate the teapot document, spout ∪
vessel join included, and made the `python suite` job 25–51 min long, the
slowest job on 29 of 104 code PR runs. The Rust mirror,
`teapot::wall_probes_run_here::the_spout_union_measures_between_its_operands`,
went into the tour's nightly slow set in `6acef3c2af`; the Python suite had no
slow set. Running the suite across 4 workers (PR 8101) did not help, because
the two rows contend for the cores the kernel's own evaluation already uses.
The kernel cost itself stays QUAD's:
`work/quad/the-python-teapot-rows-spend-1600-s-evaluating-the-spout-union.md`.

## Closing

PR 8115 gives the Python suite a slow set. The two rows carry
`@slow_set` (`unittest.skipUnless(os.environ.get("CAD_PY_SLOW") == "1", ...)`,
the skip reason naming the QUAD row), and nightly.yml's `python suite` step
sets `CAD_PY_SLOW=1`, so they run every night and not on the PR gate.
`run_suite.py` lists every skipped test with its reason, so the gate's log says
which rows it left to the nightly.

Not mirrored from nextest's slow set: a PR that edits `test_north_star.py` does
not run the two rows. Running them on such a PR would need the change filter to
emit a python slow-set flag.
