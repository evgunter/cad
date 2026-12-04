# Brief: rewrite one PR's review findings in a neutral, uniform style

You are given, in one directory:
- `A.md` and `B.md`: two independent code reviews of the same pull request (a Rust CAD kernel), at the same commit.
- `blind-coding.md`: a correspondence coding of those two reviews. Its findings table (or tables: some codings split bilateral, A-only and B-only defects into separate tables) has one row per UNDERLYING DEFECT, each with an id (a number, or an id such as `BI-3`, `UA-2`), saying which report raised it and at what label.

Your job is to produce, for every underlying-defect row of the coding's findings table(s), ONE neutral description of that underlying defect, written so that a later reader can judge how serious it is **from the facts alone**, with no hint of how serious either reviewer thought it was or of who raised it.

## Output

Write a JSON file `neutral.json` in the same directory:

```json
{
  "context": "4-8 sentences: what the PR changes and what it claims, stated neutrally, from the two reports. No findings here.",
  "items": [
    {
      "row": "1",          // the coding's own id for the row, as a string
      "title": "8-14 word neutral title",
      "where": "files / functions / tests involved (short)",
      "what": "2-4 sentences: what is wrong or missing, concretely",
      "evidence": "1-2 sentences: what was shown and how (a probe, a mutant, a test run on base and head, a log, a grep, or reading the code). Keep numbers.",
      "consequence": "1-2 sentences: what it affects and how, in plain terms (a user-visible result, a refused valid body, a misleading doc, a missing test, code form). State scope (how many cases, which inputs) when the reports give it."
    }
  ]
}
```

One item per underlying-defect row of the coding, in the coding's order, every row included (also rows coded as style, unlabelled, off-unit or "in passing"). Validate the file parses (`python3 -c "import json;json.load(open('neutral.json'))"`).

## Rules — these matter more than anything else

1. **No severity signal.** Never write MAJOR, MINOR, NOTE, style, blocker, nit, critical, serious, minor, small, trivial, important, "must", "should be fixed before merge", "not blocking", "worth a row", or a reviewer's verdict or recommendation. Drop confidence words (sure / likely / unsure) — if a claim is uncertain in the reports, say what is and is not established as a fact ("the cause was not traced").
2. **No attribution.** Never say which report raised it, whether one or both did, or that reviewers agreed or disagreed. Where both raised it, merge their facts into one description. Where they disagree on a fact, state both readings neutrally ("one measurement found X; another reading of the code suggests Y").
3. **Uniform register.** Plain declarative sentences, about 60–120 words per item in total, no intensifiers ("badly", "seriously", "simply", "just"), no rhetoric, no exclamation. Keep every concrete number, file name and measured count that bears on how much it matters. Do not add facts that are not in the reports.
4. **Do not judge.** You are not rating; do not reorder, merge or drop rows, and do not decide whether a finding is right.

## Second output: the key (kept separate from the neutral text)

Also write `key_items.json` in the same directory: a list with one object per item of `neutral.json`, same order and same `row`:

```json
[{"row": "1", "raised_by": "A" | "B" | "both", "label_A": "MAJOR|MINOR|NOTE|STYLE|UNLABELLED|null", "label_B": "...", "coding": "the coding column, first 60 chars"}]
```

`raised_by` is from the coding (BILATERAL = both; UNILATERAL-A = A). `label_X` is the severity that report gave it (MAJOR, MINOR, NOTE, STYLE for style items; UNLABELLED if the report raised it without a severity, e.g. as a claim check; null if the report did not raise it). Where a report raised it at two labels, give the higher. Nothing of this goes into `neutral.json`. If the coding has a class or aggregate row that only groups other rows (its instances are separate rows), still write it but add `"group_only": true`.

Your final message: the number of items written, and any row you found hard to neutralise (one line each, no severity words).
