Review probes for PR 11138 at 18d0d02b. Never merges.

- `crates/geom-brep/tests/review_clear_probe.rs`: boxes against members, clearances against sampled distances (`PROBE_SECS`), `probe_dump` (`PROBE_DUMP=<file>`) to diff two trees, the ray lane, and `a_touch_past_the_run_does_not_speak_for_the_run`, red at the head and green at c0b974f2.
- `rv_closed_box`: `a_closed_box_reads_as_its_members.rs` as a target of its own. Red at the head for `CAD_FUZZ_SEED=0xfc44972baf50c57b`, green at c0b974f2.
- `rate.txt`, `rate.sh`: 200 seeds at each of 1e-9 and 1e-6, head against base.
- `mutants.patch`: eight mutants in one build, chosen by `MUTANT=1..8`.
