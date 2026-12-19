# Brief: the seat digests PR 9108 moved (BOXFINISH)

Read `docs/prompts/implementer-discipline.md` in full first; it binds this work.

The row is `work/boxfinish/the-seat-digests-of-four-documents-moved-at-9108-and-are-pinned-unjudged.md` (P1, M). Read it in full: it carries the bisect, the four documents and their old and new digests, and what is owed. Cut `boxfinish/seat-digests-9108` from `origin/main`.

**What is owed.** Say what PR 9108 (`boxfinish/bare-fields`, merge `4a190a50144`) changed in each of the four bodies (`die_fillet`, `cut_cylinder`, `boss_union`, `kitchen_sink`) and whether the new body is right.
- The digest is a hash; the judgement is of the body. Lower each document on the merge's first parent (`4a190a50144^1`) and on `4a190a50144`, and diff what the digest hashes (topology, the stored geometry, the stored records and certificates) until you can name every field that moved. Then say why it moved, in terms of 9108's change.
- **The lead, not a judgment:** 9108's body says `recertify` (n2) "now always derives where it used to read the row's record when its support matched". A re-derived record in place of a stored one is the kind of change that moves a body. Confirm or refute that this is the whole cause, per document.
- **Right** means: the body reads what the document asks, at the precision the kernel promises, and the moved field is no worse a record than the one it replaced (a re-derived certificate that is tighter, or as tight, and is earned at the body's own scalar, is right; one that is looser, or that a dual minted where a base read was owed, is not). Where you cannot tell, say what would settle it.
- `cut_cylinder` moved once more at PR 9159 (`work/conic/cut-cylinders-seat-digest-moved-again-at-9159-and-is-pinned-unjudged.md`, CONIC's row). That second move is not yours to judge, but your account of 9108's move has to compose with main's current pin: say what 9108 changed and confirm main's current body still carries it.

**Then.** If every body is right: re-state the constants as judged (they should already be main's values; if any is not, say why), and strike this row's naming from the `Pinned, unjudged` paragraphs in `crates/editor-core/tests/seat4_verb_lowering.rs`, `seat7_sweep_lowering.rs` and `seat8_split_lowering.rs`, replacing it with one sentence each saying what 9108 changed and that it was judged right (cite the row). Leave GERM's 8072 citation and CONIC's 9159 citation as they are. If a body is wrong: stop and report to me before fixing anything, with the field, the cause and the fix you would make; that becomes a ruling.

Close the row in the PR (`status: closed`, `closed:`, `pr:`, and a `## Judged` section with the per-document account). Tier: a single FULL review on Fable 5.2 (a wrong judgement here pins a wrong body as right, and nothing downstream re-asks). The slow digest rows are in the slow set: run them locally at the default ε and say so, since hosted CI may not run them on a diff that edits only their doc comments.

Run `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `scripts/run-gates.sh`, `python3 scripts/work.py lint`, and the editor-core fast set. Push, open the PR with `gh api` REST (title `boxfinish: the seat digests 9108 moved are judged`), wait for hosted CI, and send ONE message to the orchestrator: the head, the CI run and its result, and the per-document verdict. Main's known reds are not yours; name any red you see and whether it reproduces on main. No model names in commits or PR text. Lane-private paths: build target `~/.local/share/cad-work/seat-digests-target`, scratch `~/.local/share/cad-work/seat-digests-scratch/` — never the session scratchpad.

Orchestrator: session_013QoYWYDafoXFXBkoDoWM5w (reply with send_message).
