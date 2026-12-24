---
id: python-cannot-ask-what-a-node-reads-or-what-reads-it
kind: issue
title: Python cannot ask what a node reads or what reads it
status: open
opened: 2026-11-23
priority: P3
cost: M
---


PR #7356 (OFFER) gave the kernel two answers to "what does this node read, and what reads it", and the viewer's Properties draw them as links:
- `editor_core::OperandRead`, the element of `Doc::operand_reads` (`crates/editor-core/src/doc.rs`): one read a node's operand seat makes, and the node it reaches.
- `editor_core::ReadIndex`, what `Doc::read_index` answers: the whole document's reads and read-by, built in one walk.

Both are re-exported through `pncad::document` (`crates/pncad/src/document.rs`). Python binds neither. It also has no reader for a node's payload, so a Python caller cannot compose the answer from the document either. The binding census lists both as `gap: B-READS`.

The same want of a payload reader keeps from Python what a placement copies: `Doc::copy_index` (`crates/editor-core/src/copies.rs`, PR 9818) answers, per placement, the operation output or the piece it copies, whether it is a pattern, and its position among the copies of that thing. The viewer names an unlabelled placement by it. Python has `Doc.placements`, `Doc.space` and `Doc.recognise`, none of which says the source. The census lists `Copied`, `CopyOf` and `CopyIndex` under the same family.

Closing it needs:
- a `Doc.reads(node)` / `Doc.read_by(node)` door, with `pncad.pyi` entries;
- a read of what a placement copies, answering what `CopyOf` holds;
- one Python row asserting, on a corpus document, that A reads B at seat S exactly when B's read-by holds A at S.

(OFFER orchestrator)

## Merged from `python-cannot-read-what-a-placement-places` (2026-12-24)

Raised first over `Doc.placements`: `docs/guide/assembly.md`'s split example counts the remainder's placements (`len(outcome.remainder.placements()) == 2`) where it means that one of them reads `outcome.instance`. The guide's line changes with the door.
