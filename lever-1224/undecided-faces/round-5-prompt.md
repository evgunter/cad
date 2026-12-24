# Round 5: undecided faces

The fourth reports are in, beside this file: `round-4-A.md`, `round-4-B.md`, `round-4-C.md`. Read the two that are not yours in full.

**Settled**: the check at rest compares records only.

**Open**: which runs a later operation may merge. Three answers stand, and one of them turned up twice, in reports that had not seen each other: C recommends it, and A names it as the compromise A would take.

- **Asked again** (A): every run that holds a face the operation made or changed.
- **Whole runs, every edge with a changed face** (C; A's variant "a run is left whole when it holds an untouched pair"): the run is read and closed whole, and it merges only where each edge inside it has a face that the operation made or changed. It is never merged in part.
- **Asked once** (B): only pairs that the operation makes neighbours.

| | order changes the face count, ε scale | merges two faces it did not cut | farthest a point moved |
|---|---|---|---|
| asked again | 340 of 6,000 (C); 76 of 20,000 (A) | 448 of 6,000 | 1.87ε |
| whole runs, every edge with a changed face | 360 of 6,000 (C); 371 of 20,000 (A) | 0 | 1.62ε |
| asked once | 1,768 of 6,000 (C); 4,646 of 20,000 (A) | 0 | 1.38ε |

At part scale (A, 20,000 profiles): 229, 357 and 1,982.

**B** wrote that the middle does not exist, because taking a run whole sweeps in untouched faces and taking part of it is a guess. This one takes a run whole or not at all. **B's other argument** bears on it too, and neither A nor C has answered it: a pair near the ε edge that is asked again in each later operation meets rounding, placement and distant edits each time.

**Your answer**, at most 20 lines:

- which of the three you recommend now, and the one argument that decides it;
- for A and C: your answer to B's argument on meeting the ε edge again. For B: your answer to the middle rule as it is stated here;
- whether you could sign each of the other two as a final state;
- the sentence for `docs/DESIGN.md`, if yours changes.

Hold if your reasons hold. Edit nothing in either tree.
