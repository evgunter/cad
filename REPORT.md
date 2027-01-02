# Review of PR 12429, a document holds texts and fonts

Head `a2a9973ce6989f2ba6a9ba6f4f363398f4a57a2c`, unit `79a31848b9d...a2a9973ce69`.
Line numbers are of that head. Probes: `crates/editor-core/tests/rv12429_probes.rs`,
`crates/pncad/tests/rv_text.rs`, `rv_old.rs`, and one unit row in `coincide/edit.rs`, on this branch.

## Verdict: APPROVE-WITH-FIXES

One MAJOR, with a small fix. The saved shape holds up, and an old build refuses it whole. M2 (the letter
`B`) is worth fixing before the merge as well, since a document keeps the font that it was made with.

## MAJOR

**M1. A font without its bytes reaches a document, and a save of it overwrites the good file in a store.**
`crates/editor-core/src/text.rs:350` (`Deserialize for Font`), `persist/mod.rs:648` (`save`),
`persist/version.rs:29` (`Version::of`), `crates/pncad/src/workspace.rs:632` (`write_version`). DEMONSTRATED.

- `Font` is public and its `Deserialize` is a public impl, so `serde_json::from_str::<Font>` gives the right
  hash over an empty file. `VarDef` and `Var`, also public, give the same.
- `VarDecl::Font(hollow)` goes through `apply`. The document equals the whole one and has the same pin, since
  two files are equal when their hashes are.
- `save` answers `Ok`, with text that `load` then refuses ("the bytes of the file ... are not the ones that it
  is named by"). The save and load doors are meant to share one validator, and no check at the save door asks
  this. The body's "A save that ... holds bytes that are not the ones their name says" refuses is false of `save`.
- `Workspace::create` of such a document found the store's good `files/<hash>` different from its own empty
  bytes, and wrote the empty ones over it. An older version that names the font, and that no head is any
  more, then refused to resolve: a part pinned at it is lost to whoever pins it. The next save of a document
  that holds the real font heals the file, where there is one.
- Who meets it: a Rust caller of this API-first kernel who stores a `Font`, a `Var` or a `VarDef` with serde.
  No path in Python or the viewer was found: an edit spells its font whole, and `Doc` has no `Deserialize`.
- The comment "Nothing else reads one from its spelling" (`text.rs:348`) is the rule, and nothing enforces it.

## MINOR

**M2. The capital `B` of the shipped font has a square bitten out of its lower left corner.**
`crates/text-outlines/fonts/make.py:38`. DEMONSTRATED: its outline runs (105,0), (105,45), (60,45), 45 by 45
units, half a stroke. The first stroke starts at `45,45`, the second ends there, and both have flat ends. `D`
closes its stroke with `o` and has the corner. `check` cannot see it, and the test asks only that a letter draws
straight sides. I looked at a drawing of every other character and saw no other fault.

**M3. A cut that holds a text does not hold its characters' ids, and the guard that exists for this was answered
without doing it.** `crates/editor-core/src/coincide/edit.rs:167-184`. DEMONSTRATED: `to_edit` of a document with
the text "AB" has a mint log of the variable alone. The `match` says "a kind of id added compiles only once it is
said here that it is among those"; `Minted::Char(_)` was added to it, and `held` gathers only nodes, their mints
and variables. The unit test beside it lists six kinds of the seven, so it stays green. Nothing reads a text in a
cut yet, and a collision needs an equal digest, so the harm today is a false statement. Part 2 does not touch this
file, and there a cut will hold texts.

**M4. Rules with no test that can fail.** DEMONSTRATED, each a mutant that survived every test which writes a
text or a font:

| mutant | what goes unpinned |
|---|---|
| `load_repeat_across_texts` (`check.rs:881`) | one id in two texts of a document refuses at a load |
| `mint_var_out`, `mint_chars_out`, `mint_ids_out` (`mint.rs:599`) | what the new ids are drawn from, so ids of two branches of history |
| `char_tag_is_struts` (`mint.rs:441`) | the tag of a character's id, which is saved for ever |
| `carry_text_empty`, `carry_font_straight` (`refactor.rs:3364`) | an inline keeps the string and the font: the text could be lost silently |
| `not_structural` (`edit.rs:8162`) | an edit of a text or a font is structural |
| `def_to_decl_text` (`var.rs:1058`) | the declaration read back from a text |
| `fresh_unreadable_kind` (`edit.rs:1091`) | the kind in the new refusal |
| `version_skips_checks` (`version.rs:96`) | a stored version goes through the validator |
| `history_bad_file_is_nowhere` (`history.rs:315`) | a history state with a bad font refuses by name |

The inline does carry both today (probed). Two font tests are also weaker than they look: `assert_eq!(loaded, doc)`
compares fonts by hash, so `version_skips_fill` passes `a_version_loads_with_its_files_and_refuses_without_one`
with a hollow font. Only the store's row in `pncad` kills it, since that one reads the bytes.

**M5. The body says that an older program "reads a document with neither kind as it always did". Not one whose
text was deleted.** The mint log keeps `{"char": ...}` after the text is gone (DEMONSTRATED), and main's build
refuses on that word (``unknown variant `char` ``, seen on a file that holds a text). It refuses whole and by name,
so this is the sentence and not the behaviour.

## NOTE

- **N1. A public tag in Python changed without a word in the body (SILENT).** A source in a fresh table refused as
  `source_read` / `fresh`; it is now `fresh_unreadable` (`crates/pncad-py/src/tags.rs:699`).
- **N2. The mint log grows with every letter ever written**, and each version and history state carries it. 200
  letters rewritten 50 times make canonical bytes of 341 kB; 200 letters typed one at a time, 22 kB. It is the
  chain's design, and a text is the first thing that mints in bulk.
- **N3. `files_named` is a second reading of the wire by hand** (`version.rs:103-135`), beside `Doc::files` and
  `fill`. A file that is not a font has to be added to all three. Forgetting `files_named` makes stored versions
  refuse as `FileMissing`, which is loud.
- **N4. `FileMissing` and `FileUnnamed` end on no recourse**, where their neighbours do (`persist/mod.rs:611`), and
  Python gives the hash only inside the message (`persist_payload.rs:187`).
- **N5. Nothing holds `straight.ttf` to `make.py`.** They agree today. An edit of either alone would pass.
- **N6. The gate has not run on this head.** "gate ok" is green and every job under it was skipped, since the PR is
  a draft. That green is no evidence.
- **N7. Python's `Doc.vars` says "the document's free variables"**, and DESIGN now calls a text and a font free.
  They are not in it.
- **N8. Two viewer tests fail on main as well**, at the merge base `79a31848b9d`, with the same messages:
  `range_reading::stop_keeps_the_proof_and_the_notch_builds_differently_past_undecided_ground`
  (`crates/viewer/tests/range_reading.rs:298`) and `rows_in_lists::a_bolt_comes_with_what_it_stands_on`
  (`crates/viewer/tests/rows_in_lists.rs:1230`). They failed on every run here. I did not look for the cause, or
  at whether main's hosted run has them.

## The claims

1. **Same bytes, pin and answer: held**, but for M1. File, store on disk and in memory, history, a part taken from
   another store, and an inline each kept the bytes. Split was not exercised with a text. One machine only.
2. **No font without its bytes: BROKEN** (M1).
3. **Old files, and old programs: held.** Main's build and this one spell four documents to the same file hash and
   pin. Main's build refuses a new file with a text, one with a font, and a stored version with a font, each typed.
   In the same store it still resolves the versions that have none. See M5 for the sentence.
4. **Wrong files and stores refuse typed: held.** Missing, unnamed, wrong bytes, twice, capitals (in the table and in
   the document), bad base64 and `null` refuse. An empty font file is accepted and comes back, and an empty table
   loads. In a store, a file gone, emptied or changed refuses the version and names the file, and the next save
   that writes a version naming it heals it. Four threads writing at once left one good file. No crash was
   injected: the order is file, then version, by the log of writes and a killed mutant. "Nothing is written over"
   is broken by M1.
5. **Identity: held.** "aab" to "ab" keeps the first and the last. A rewrite, or a text emptied and retyped, mints
   anew. Combining accents and joined emoji have one id for each code point, so an added accent leaves the letter's
   own. An inlined text gets new ids, and part 2 maps them. A `char` is a workable unit, since a glyph can be named
   by several; part 2 does that.
6. **Cost: held.** Debug build, 1 MB font: an edit is 1.40 MB of JSON and a file 1.40 MB. A store is 2.46 MB after
   one save and 2.80 MB after fifty edits with history. Save 77 ms, load 139 ms, pin 0.3 ms, undo 21 ms, an edit
   with its history write 4 ms.
7. **Every pass over variables: held but for M3.** Rename, delete, unname, formula reads and inlining answer
   sensibly. The viewer lists scalars only. By inspection, I found no wildcard that gives a wrong answer.
8. **`Version` against `load_canonical`: held.** The same checks in the same order, with the files put in first.
9. **The font: BROKEN at `B`** (M2). The script gives the committed file byte for byte with the versions that it
   names. 101 characters are mapped, as claimed. The font's own licence field says MIT OR Apache-2.0.
10. **Structure for what follows: held, by inspection.** A font from another document, a cut-down font and a second
    reader all add to what is saved and take nothing out. N3 is the cost for a file that is not a font. Part 2
    changes nothing of part 1's saved shape.
11. **The tests can fail: in part.** 26 mutants: 11 killed by the unit's tests, `version_skips_fill` only in `pncad`,
    `base64_lenient` by its unit test, 12 survived (M4), and 1 changes nothing (`kept_end_first`).
12. **Body, docs, stub: mostly.** False: the save refusal (M1), the older program (M5), the comment in `to_edit`
    (M3). Unsaid: N1.

## Deviations

- Disclosed: a document holds a font whole. It has a row, parked on the letter of curves.
- Silent: N1.

## Scores

- Idiom and structure: **4**. It reuses the mint, the strict maps and the store's order of writing; M1 is an
  invariant held by a comment where a private type would do.
- Test quality: **3**. Load refusals and the store's order are pinned well. M4 is long, and it includes what is
  saved for ever.
- Honesty of docs and comments: **4**. The body says what was not run. Three sentences are false.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 in part: I read whole functions, and not each whole file.

The two that matter most are marked with a star.

- * **Q7, Q2. "Hollow" is a state of `Font` and has no type** (`text.rs:347-363`). `Spelled` already exists as a
  private type, and a load could read into it. Today the empty file is a placeholder that looks like a value, and
  equality hides it. Sure.
- * **Q1. Three hand-written lists of who holds a file** (`Doc::files`, `fill`, `files_named`). `files_named`
  mirrors the serde shape of `Var` and `VarDef` by field name. One test ties them, for fonts alone. Sure.
- **Q2. A `match` whose arms are all `{}` as a guard** (`coincide/edit.rs:176`). It is answered by typing the new
  name, which is what happened. The class is any "said here" list; the six-kind array in its test is another. Sure.
- **Q1. A reader's hash is spelled as a `FileHash`** (`text.rs:332`, `:369`), so a bad reader refuses with "a file's
  name is 64 digits". `ContentPin`, `FileHash` and `ReaderId` are three types for one 32-byte hash. Likely.
- **Q3. Equality by hash weakens every `assert_eq!` on a document with a font.** See M4; I would look at any later
  test that compares documents after a load. Sure.
- **Q4. `VarDef`'s doc still says** a definition is free, defined or an output (`var.rs:270-279`), and that `VarDecl` is
  the twin "of the first two". It was stale before, and two more arms make it more so. Likely.
- **Q5. `VarDecl`'s Python repr prints `VarDecl.text(...)` and `VarDecl.font(...)`**, which Python does not have yet.
  Nothing reaches it until part 3. Unsure that it matters.
- **Q6. The sizes in `make.py` and the committed file have no register** (N5). Likely.
- **Q7. `TextDecl::kept` looks each stated id up in a list** (`text.rs:105`), so its time grows with the square of the
  text. It matters only for very long texts. Unsure.

## What I ran

- Viewer: 2144 tests run, 2142 passed, 2 failed, 9 skipped. Both failures are main's (N8).
- The unit's 13 `editor-core` tests, all passing.
- `cargo fmt --check`: clean but for my own probe lines. `work.py lint`: 0 problems.
- Python suite: 1232 tests, OK, 4 skipped as slow.
- `editor-core` unit tests: 634 passed of 635 with ten mutants in at once; the one failure is `base64_lenient`'s.
  No clean run of them was made.
- `pncad`'s `all`: 107 passed, with the mutant `version_skips_checks` in.
- 26 mutants, and 16 probes here and on main's build.

Not run: `editor-core`'s `all` suite, the slow set, the other two tolerances, clippy, the doc gate, a wasm build, a
second machine.

Started 2027-01-02 07:49 UTC, reported 09:06 UTC. About 4 minutes went to the build slot, all of it my own jobs
queued behind each other.
