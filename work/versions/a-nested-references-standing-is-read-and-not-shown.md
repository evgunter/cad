---
id: a-nested-references-standing-is-read-and-not-shown
kind: issue
title: A nested assembly's own references have their heads read and their standing shown nowhere
status: open
opened: 2026-12-03
priority: P3
cost: M
parent: the-store-keeps-every-version-and-history-undoes-without-destroying
---


Found by `the-accept-offer-and-the-part-chooser-read-one-read-of-the-heads`.

## What happens

The session's read of its folder (`viewer::parts::StoreRead::taken`,
`crates/viewer/src/parts.rs`) reads the head of every document the open
document references, and through each head, every document that one
references in turn. Only the open document's own references have a
standing anywhere a person sees it: an instance row of the feature tree
(`TreeRow::standing`, filled in `DocSession::tree_rows`) and its accept
(`recourse::standing_offers`). A nested assembly's own instance has no
row of its own in the outer tree, so a part two levels down that has a
newer head is read and said nowhere.

Two further edges of the same read:

- A nested assembly's references are read off its HEAD, since the store
  holds one version per id today. Once the store keeps versions (AQ1),
  the references to read are those of the version the outer document
  pins, which may differ from the head's.
- Accepting a nested part's newer version is an edit of the nested
  assembly's document, not the open one, so no door of this session
  could take it; a read-only standing is all there is to show.

## What would close it

Somewhere a person sees what the open document draws through its
instances (an instance's Properties, or the carried lines under its row)
says which of the parts it pulls in are behind their heads, read-only;
or a ruling that the outer document says nothing of it, with the
transitive part of the read dropped as cost with no reader.
