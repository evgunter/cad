# PR 11623: models, wall-clock and tokens

Frozen head 1a681731f85c5ecf16a71d4dd9d7af17ac9a19a1. The reports are filed
verbatim as `R1.md` and `R2.md`.

| Agent | Model served (the `model` field of the messages in its transcript) | Working wall-clock | Tokens | Tool uses |
|---|---|---|---|---|
| Implementation | claude-opus-5-6 (247) | 8 h 00 min 42 s (28,841,735 ms) | 570,236 | 146 |
| R1 | claude-opus-5-6 (223) | 3 h 04 min 53 s: 1 h 22 min 43 s, then 1 h 42 min 10 s (6,130,021 ms) | 383,946 (see below) | 163 |
| R2 | claude-fable-5-2 (296) | 2 h 21 min 32 s: 1 h 11 min 23 s, then 1 h 10 min 09 s (4,209,033 ms) | 419,967 (see below) | 172 |

- **Interruption.** Both reviews were dispatched at 17:13:59Z on 2026-12-26
  and ran concurrently. A usage limit stopped R2 at 18:25:22Z and R1 at
  18:36:42Z. Both were resumed on 2027-01-02 at about 16:27Z, each with its
  own context, on the same head and the same brief. The week between is not
  in the figures above. Each transcript also has one synthetic message,
  which is the harness's error at the cut.
- **Tokens.** The harness reported usage only at the end of the second part.
  Whether that figure includes the first part was not established, so it is
  not comparable with the implementation's or with another PR's.
- **Tool uses** of the two reviews are counted from the transcripts, both
  parts together. The harness's own figures for the second part alone are
  71 (R1) and 49 (R2).
- Wall-clock includes waits for the machine's one build slot, which were not
  measured apart. Another lane was working on the machine beside them.
- Both reviewers got the same prompt and a byte-identical copy of `brief.md`,
  apart from the lane letter and the directory names.
- Glimpses that the reviewers disclosed are in their reports.
