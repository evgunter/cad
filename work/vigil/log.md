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

## 2026-12-22 — probes are capped, across every branch

From PERF's daily speed job (outside VIGIL's lanes): `probe.yml`'s job takes
one of fifteen shared slots, five for slow-set probes and ten for the rest,
chosen by the run number's last digit, and `queue: max` keeps every waiting
probe. Probes were 46% of the runner-minutes of runs created 20:04Z to
23:08Z and held 14 to 24 of the account's 40 jobs, while a CI job's median
wait for a runner was 34 minutes. The alternative weighed was ten shared
slots, under which quick probes queued behind three-hour ones; the replay is
on the row. No actionlint release up to 1.7.12 knows `queue`, so `ci.yml`'s
workflow lint ignores that one message until one does. The P0
`probe-dispatches-from-two-programs-hold-the-runners-and-pr-gates-queue-forty-minutes`
stays open until the latency alarm reads green. Letter **S**. Tier **single
review, FULL**: a workflow key nobody here has used, and a wrong one cancels
other programs' probes. (PERF orchestrator)
