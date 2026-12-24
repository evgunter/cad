# Probes of the review of PR 10807

- `import_table.txt`: tree, ε, solid, its far corners in ε and what import
  says. Made by `one_faceted_solid_by_name` in
  `crates/step-import/tests/a_faceted_cone_imports.rs`, one run for each
  solid, named by `ITEM`.
- `body_probes.rs`: the native bodies tried, one line each, for comparing
  trees. It compiles as a test target of `sweep` where
  `topo::test_support_meeting` is made `pub`. `rsquare` holds the native
  body that meets the refusal; `vnative`, `uplaned`, `sroof` and `wfrustum`
  the ones that do not reach it.
