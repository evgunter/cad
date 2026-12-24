# BUDGET merges into INSTR — 2026-12-23

The track budget counts only the dispatchable P0, P1 and unbanded rows
(`work/README.md`, Track size). BUDGET (the tessellation budget
instrument: what tess-lint reads, what it compares, and what its figures
are worth) was cut out of INSTR on 2026-09-20 and holds fifteen P3 and P4
rows, so no sitting would take it up on its own. INSTR's `paths` already
hold everything BUDGET claimed.

Its fifteen live rows moved to `work/instr/` by `git mv`, ids and bodies
unchanged, except that the five priced `D` are priced M with
`design: true`. Its order is folded into `work/instr/plan.md` as
`## From BUDGET`. Its plan set no `## Exit criteria`, so it closes
without an exit walk. Its band 9700-9799 closes with it.

Recover the program, plan and log files and the closed rows at
`bee7a05b6e1a2c0af9662fca1d9fbf975b7fb45b`:

    git show bee7a05b6e1a2c0af9662fca1d9fbf975b7fb45b:work/budget/<FILE>
