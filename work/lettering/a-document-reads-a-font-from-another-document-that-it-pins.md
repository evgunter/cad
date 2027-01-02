---
id: a-document-reads-a-font-from-another-document-that-it-pins
kind: unit
title: A document reads a font from another document that it pins, and some such documents ship with the program
status: parked
opened: 2026-12-24
priority: P1
cost: M
parent: a-word-cannot-be-engraved-or-embossed
blocked_on: [a-sketch-holds-text-in-a-font-that-the-document-carries]
---

`docs/DESIGN.md` `[variables.elsewhere]`, for its first kind, a font. A
variable is defined as a read of a named, free value of another document,
by its variable id and under the pin that an instance already uses. ε is
not compared, since reading decides nothing. The door states the kind and
does not need the source in hand; a mismatch found later is that
definition's typed error.

The program ships some documents, found by hash like any other, and keeps
every version that it has shipped. A thread table is the second kind and
is built with threads.

Plain lengths and angles are left out until it is settled what two parts
that read one *toleranced* length have in common.

**Review: single, full; letter M.**
