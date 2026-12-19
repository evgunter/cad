# Draw: oneround-sine-claim

- Date: 2026-12-18 (bytes drawn at 23:59:35Z, before dispatch).
- Protocol: `e4f7f90fbdb` (`docs/DESIGN-FORK-PROTOCOL.md`).
- Bytes (`/dev/urandom`, in order): 37, 99.
- The first byte, 37, is below 86: three designers.
- The second byte, 99, is not 255; 99 mod 3 = 0, so **Fable is A, and the two Opus designers are B and C**.
- Program: ONEROUND. The question is §5 Q2 of `scoping/definite-sign-2026-12-18.md` (`oneround/dsu-rescope` @ 9eaf9633ce): a quantity decided before a division, against the definite-sign claims. It gates the offset half of U5 and U6 (the spline lanes).
- Statement: `problem.md`, identical for all three but for the letter.
- Models as dispatched, each its own cloud session at main `ce93c607bac` (`create_session`, 2026-12-19 00:00Z):
  - A = `claude-fable-5-2`, `session_01EdpJs4RjJXyKZ8RxhirQwF`;
  - B = `claude-opus-5-5`, `session_01EdpJs6xotVmkCtJouy5Yk5`;
  - C = `claude-opus-5-5`, `session_01EdpJs8U7YSjKk5ktMKZzmq`.
- Round 1, B delivered (message queued 00:07:07Z on 2026-12-19) (`round-1/B.md`, verbatim). A and C pending.
- Round 1, C delivered (message queued 00:10:02Z) (`round-1/C.md`, verbatim). A pending.
