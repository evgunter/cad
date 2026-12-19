The plain-box differential of `boxfinish/plain-box-lane`: `Sym<Interval>`
with every symbolic rule off against plain `Interval`, over every
document the `editor-core` suite evaluates or drives over a parameter
box of width. Taken once, at `c7fa0a7c5` (main), before plain `Interval`
over a box of width was retired. **Never compiled into the tree**: the
patch applies to that commit and to nothing on main after the unit.

- `instrument.patch`: two hooks and a comparison module.
  - `eval::evaluate_at_descent`: every top-level evaluation at `Interval`
    over a box with a span of width is run again at `Sym<Interval>` in a
    session at `SymBudget::none()`, `SymRules::none()`,
    `SymRetry::none()`, and every node's result is compared by its
    `Debug` text, with `Sym { value, node }` reduced to its value and
    `ContentKey`, `NamingKey` and the node's `NodeRecord` masked (they
    hash or count the expression by design).
  - `drive::drive_scheduled`: every drive is run again with the
    expression off and at the pair with its rules off, and the two
    `ParamBoxVerdict::serialize` texts (less the `decisions` line) and
    every refusal's `Debug` are compared.
  - `geom_core::sym::question::asked`: answers nothing under a session
    at a zero budget when `PB_QUESTION_OFF` is set (run B only).
  - `PB_DIFF_LOG=<file>` turns the hooks on; each comparison appends one
    line, `EQ`/`DIFF`/`DRIVE-EQ`/`DRIVE-DIFF`, with the test and, for a
    difference, both readings around its first byte.
- `table.txt`: per test file, run A (the `ci` profile, the question as
  shipped) and run B (the whole suite with the slow set,
  `PB_QUESTION_OFF=1`): evaluations equal / different, drives equal /
  different.

Run A: 922 evaluations equal, 280 different, 76 drives equal, none
different. Every difference's first byte is one site, a profile line's
minted director (`profile::seg`'s `axis_or`, which asks the structural
question `Expression::proves_zero` under kernel constants): plain
`Interval` reads the quotient (`[-2.000000002388984e-6,
2.00000000172285e-6]` on the boxed rectangle over ±1e-6), the pair the
closed spelling (`[0, 0]`). Run B: 80,893 evaluations equal, none
different, 342 drives equal, none different.
