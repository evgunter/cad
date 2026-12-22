# VIGIL: the log

## 2026-12-22: VIGIL opens

Opened at Ev's request (in chat, 2026-12-22: "split off any open work in
CIW you haven't started yet and that wouldn't conflict with what you're
doing into a new program"). 120 of CIW's 163 live rows moved from
`work/ciw/` by `git mv`, ids and bodies unchanged. CIW keeps the census
redesign, and every row on what it is rewriting: the count tables and
their gates, the recourse rosters and `test_utils::source`, the bracket
bounds, and the Boolean's error type. CIW's closed rows stay with it.

Path citations of the moved rows in `work/` were updated. Five code and
configuration files still cite a moved row under `work/ciw/`, in comments
only, and were left so that this change runs no slow tests: they are listed on
`tracker-paths-in-crate-doc-comments-rot-on-a-program-re-cut`. Older logs
and `docs/doc-ledger/` keep the paths they were written with.
