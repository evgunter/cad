---
id: step-import-tier-gate-reads-an-interpretation-eps-below-the-floor
kind: issue
title: step-import's tier_gate reads an interpretation eps_in of 1e-12, below the admission floor: should import hold eps_in to the floor?
status: open
opened: 2026-12-19
---


Filed by ONEROUND's admission-floor unit (PR 9580) at its fix pass 1,
in its sweep for rows keyed to 1e-12.

`crates/step-import/tests/tier_gate.rs:130` sweeps the corpus files at
an `eps_in` override of `1e-12` (`EPS_IN_ROWS`). That value is the
file's interpretation tolerance (`ε_in`, the ε a STEP file declares for
its own data), not the run's ε, so the PR left it as it is: the run
still runs at an admitted ε. It is below the new admission floor's
least ε (1.37e-12 at K 10), though main's least ε (2.0e-13) admitted it.

## The question

Should import hold `ε_in` to the floor, refusing a file that declares
an interpretation tolerance no run can read (or reading it at the least
ε and saying so), or is `ε_in` a property of the file that the run's
floor does not bound? If the former, the `1e-12` row becomes the least
ε's row; if the latter, the row stays and the README's admission rule
says that ε_in is outside it.
