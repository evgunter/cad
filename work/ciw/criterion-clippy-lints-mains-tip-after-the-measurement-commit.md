---
id: criterion-clippy-lints-mains-tip-after-the-measurement-commit
kind: issue
title: The nightly criterion job lints benches at main's tip, not at the commit it ran, once its measurement is committed
status: closed
opened: 2026-12-25
priority: P4
cost: C
closed: 2027-01-02
---


In `.github/workflows/nightly.yml`'s `criterion` job the step "commit measurement to the
benchmark history (main only)" (.github/workflows/nightly.yml:1299) runs `git fetch --depth=1 origin
main` and `git reset --hard origin/main` in the job's checkout. The step after
it, "clippy (benches — its own cargo root)" (.github/workflows/nightly.yml:1328), then lints that
tree.

So on a scheduled run, when main has moved since the nightly started, the
clippy verdict is about a later commit than the run's sha: a red can belong to
a merge the nightly does not contain, and a break at the run's own sha can read
green because main already fixed it. A dispatch at an explicit ref skips the
commit step and is not affected.

`rebuild-latency` resets the same way, but the commit is its last step, so
nothing there is misread.

The fix: put the clippy step before the commit step.

## Closed (2027-01-02, VIGIL)

The clippy step now goes back to the commit that was run before it lints. It stays
after the commit step, so a job that runs out of time has still committed its
measurement, as the nightly of that day did.
