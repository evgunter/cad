# Finishing a PR that another lane built (2026-12-26, second sitting)

You take over a draft PR whose lane has ended. Read
`briefs/implementer-common.md` first; it holds, but for this:

- **Check out the PR's branch at its head**, and do not start a new one. Read
  the PR's body and comments, the row, and the last two entries by the SCALAR
  orchestrator in `work/scalar/log.md` on main (06:45Z and 07:50Z of 2026-12-26).
- **Merge `origin/main` in first.** It moved by some 920 merges since. Run
  `git fetch --unshallow origin main` before that merge if your clone is
  shallow. A textual conflict is routine, but read what main changed *in the
  functions that the PR touches*, conflict or none: an arm or a caller that main
  added since is owed the PR's rule too. After the merge, compare the names of
  the test functions with both parents', and account for each that is gone.
- **Do not wait to push the merged head**: push once it compiles, and say so to
  the orchestrator, since a reviewer starts from it.
- A PR that makes the kernel refuse more is counted **before** it merges, among
  sound bodies and by a generator of poses. Four PRs of this program were wrong
  there, and the green suites did not show it.
- Split long suites into parts that do not depend on each other and run them
  together, as far as the machine's memory allows; skip none that is listed.
- Update the body to what is true of the final head, and take out the "not run"
  items that have run. State what is still not run.
- Do not merge. Report as `implementer-common.md` says, and send the report by
  `send_message` to the orchestrator's session named in your prompt as well.
