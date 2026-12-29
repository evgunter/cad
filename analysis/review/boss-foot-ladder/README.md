# The ladder of PR 12165

34 drawn outlines, 45 sizes from 0.02 to 1.4, as a plate, a pocket's mouth
and floor and a boss's foot, in place and in one turned pose, both verbs. Not
for main: a copy for the review.

    cargo run --bin ladder -- 0 > a.txt     # the outlines of even index
    cargo run --bin ladder -- 1 > b.txt     # and of odd
    NAME=clip cargo run --bin ladder -- 0   # only the outlines whose name holds it

A line is `outline|kind|turned|verb|size|answer`. The answer is `built`,
`PANIC` or the first 90 characters of the refusal. A half takes about an hour.

`before.txt.gz` is main of 2026-12-26 without the change, over 32 of the
outlines, and `after.txt.gz` the change on the same day, over all 34.
`compare.py`, run here, prints the requests in both, how many built, and each
that was lost. A build is not checked for volume by the ladder.
