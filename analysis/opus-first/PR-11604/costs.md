# PR 11604: models, wall-clock and tokens

Frozen head 8c93809e700fbd530b667f77905db65b44d22c30. The reports are filed
verbatim as `R1.md` and `R2.md`.

| Agent | Model served (the `model` field of every message in its transcript that has one) | Wall-clock | Tokens | Tool uses |
|---|---|---|---|---|
| Implementation | claude-opus-5-6 (270) | 6 h 02 min 00 s (21,720,477 ms) | 631,989 | 160 |
| R1 | claude-opus-5-6 (203) | 2 h 55 min 42 s (10,541,676 ms) | 562,896 | 130 |
| R2 | claude-opus-5-6 (177) | 2 h 00 min 47 s (7,246,938 ms) | 543,961 | 111 |

- The figures are the harness's, per agent. Wall-clock is dispatch to report
  and includes waits for the machine's one build slot, which were not
  measured apart. The two reviews ran concurrently, beside another
  implementer lane until about 16:15Z.
- Both reviewers got the same prompt and a byte-identical copy of `brief.md`,
  apart from the lane letter and the directory names. The prompt added to the
  brief only the directories, the build slot, "no commits, post nothing",
  where to put the report, and the clean-up. No relaxation was asked for or
  given.
- Glimpses that the reviewers disclosed are in their reports.
