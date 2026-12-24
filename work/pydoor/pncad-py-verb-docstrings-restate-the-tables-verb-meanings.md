---
id: pncad-py-verb-docstrings-restate-the-tables-verb-meanings
kind: issue
title: pncad-py's path-verb docstrings restate each verb's meaning in their own words, beside profile's Verb::meaning
status: open
opened: 2026-12-04
priority: P4
cost: M
---


Found by VNEWS (PR 8203, the path-verb hover). `profile`'s
`transition_table!` (`crates/profile/src/path/program.rs`) now
declares each verb's one-sentence meaning on its row (`means "…"`),
projected as `Verb::meaning()` and as the head of the `Step`
variant's rustdoc; the viewer's hover reads it.

The Python door says the same things again in its own words, in the
`#[pymethods]` docstrings of `crates/pncad-py/src/py/path.rs`: for
example `cusp` ("Depart along the REVERSE of the incoming end
tangent, and DECLARE the reverse-tangent joint…", `PathDirectedPoint`'s
`cusp`, ~:1092) and `tangent_arc_to` ("The unique arc leaving TANGENT
to the bound direction and reaching `target`", ~:1505), and again in
`crates/pncad-py/pncad.pyi` (the `Chain` docstrings, e.g. `line_to`).
Nothing holds the two wordings together, so one can change and the
other not.

Two constraints on a fix:
- The pymethods docstrings are per lattice CLASS and some say
  state-specific things (`fillet` on a leg end vs on a `Directed`
  tip), so a verb-general sentence would replace text rather than
  share it; what can be shared is the general sentence, with the
  state-specific text after it.
- pyo3 reads `#[doc]` attributes, which take literals, not a `const`
  or `Verb::meaning()`. A `macro_rules!` in `profile` that expands a
  verb to its meaning literal could feed both the table's `means` and
  `#[doc = profile::verb_meaning!(Cusp)]` here (check that pyo3's doc
  collection accepts a macro-expanded attribute value). `pncad.pyi` is
  a static file and would need a census instead.

- 2026-12-24, tracker clean-up: P4, from P3: it is prose in two places, and neither copy is said to be wrong.
