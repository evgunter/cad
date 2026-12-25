#!/usr/bin/env python3
"""The reader of `certify-half-refusals-propagate.sh`.

`gate_rust_code --skip-cfg-test`'s `path:line:text` records on stdin
(production code, comments and literals blanked), in file order. Prints
`HIT path:line: why` for every call of the bridge that does not end in
`?`, then `TOTAL n`, n the calls it read. What it reads as a call, and
what it cannot see, is the gate's header.
"""
import re
import sys

# The scalar a bridge call is made on: a one-letter type parameter,
# `Self` (a trait's default method), a qualified path that ends in `>`
# (`<T as Real>`, `Sym<T>`), `Real` itself, or a scalar by name.
RECEIVER = r'(?:\b[A-Z]|\bSelf|>|\bReal|\bf64|\bInterval|\bProbe|\bDual64|\bDualInterval)'
CALL = re.compile(RECEIVER + r'\s*::\s*certified\b')
# A closure's header where an expression starts: `|| …`, `|x| …`,
# `move || …`. A pattern's `A | B | C` and a logical `a || b` do not
# start an expression, so they are not read as one.
CLOSURE = re.compile(r'(?:^|[(=,{;\[]|\bmove|\breturn)\s*(?:move\s*)?\|[^|]*\|')
OPEN, CLOSE = '([{', ')]}'


def closing(text, at):
    """The index past the bracket that closes the one opening at `at`."""
    depth = 0
    for i in range(at, len(text)):
        c = text[i]
        if c in OPEN:
            depth += 1
        elif c in CLOSE:
            depth -= 1
            if depth == 0:
                return i + 1
    return None


def past_turbofish(text, at):
    """The index past a `::<…>` that starts at `at` (whitespace
    allowed), or `at` where there is none."""
    m = re.match(r'\s*::\s*<', text[at:])
    if not m:
        return at
    depth = 0
    for i in range(at + m.end() - 1, len(text)):
        if text[i] == '<':
            depth += 1
        elif text[i] == '>' and text[i - 1] != '-':
            depth -= 1
            if depth == 0:
                return i + 1
    return at


def in_closure(text, pos):
    """Whether the text at `pos` is inside a closure's body: at each
    bracket level that encloses it, the statement it sits in starts a
    closure before it."""
    opens = []
    for i in range(pos):
        c = text[i]
        if c in OPEN:
            opens.append(i)
        elif c in CLOSE and opens:
            opens.pop()
    # The statement at each level: from the level's open bracket (or its
    # last `;`) to where the next level in opens (or the call starts).
    ends = [*opens[1:], pos]
    for start, end in zip(opens, ends, strict=True):
        seg = text[start:end]
        cut = seg.rfind(';')
        if cut >= 0:
            seg = seg[cut:]
        if CLOSURE.search(seg):
            return True
    return False


def block_bodied(arg):
    """Whether `map_err`'s argument is a closure whose body is a block."""
    m = re.match(r'\s*(?:move\s*)?\|[^|]*\|\s*(?:->[^{]*)?', arg)
    return bool(m) and arg[m.end():].lstrip().startswith('{')


def read(path, lines):
    """The calls in one file: `(line, why)` for each that does not
    propagate, and the number read."""
    text = '\n'.join(code for _, code in lines)
    if 'certified' not in text:     # the method CALL names
        return [], 0
    starts, at = [], 0
    for _, code in lines:
        starts.append(at)
        at += len(code) + 1

    def line_of(pos):
        lo = 0
        for i, start in enumerate(starts):
            if start <= pos:
                lo = i
        return lines[lo][0]

    hits, calls = [], 0
    for m in CALL.finditer(text):
        named = past_turbofish(text, m.end())
        rest = text[named:]
        opened = len(rest) - len(rest.lstrip())
        if not rest.lstrip().startswith('('):
            calls += 1
            hits.append((line_of(m.start()), 'named without being called, so its refusal is whoever calls it'))
            continue
        open_at = named + opened
        end = closing(text, open_at)
        if end is None:
            calls += 1
            hits.append((line_of(m.start()), 'its argument list does not close'))
            continue
        # A lane's constructor shares the name and takes nothing.
        if not text[open_at + 1:end - 1].strip():
            continue
        calls += 1
        # The refusal may be re-worded on its way out, and nothing else.
        worded_by_block = False
        while True:
            tail = text[end:].lstrip()
            adaptor = re.match(r'\.\s*map_err\s*\(', tail)
            if not adaptor:
                break
            skipped = len(text[end:]) - len(tail)
            arg_at = end + skipped + adaptor.end() - 1
            close = closing(text, arg_at)
            if close is None:
                break
            worded_by_block = worded_by_block or block_bodied(text[arg_at + 1:close - 1])
            end = close
        if not text[end:].lstrip().startswith('?'):
            hits.append((line_of(m.start()), 'does not end in `?`'))
        elif worded_by_block:
            hits.append((line_of(m.start()), 'its `map_err` closure is a block, which runs statements only on a refusal'))
        elif in_closure(text, m.start()):
            hits.append((line_of(m.start()), 'its `?` is inside a closure, so the refusal is the closure\'s result and whoever called it may branch on it'))
    return hits, calls


def main():
    files, order = {}, []
    for rec in sys.stdin:
        parts = rec.rstrip('\n').split(':', 2)
        if len(parts) != 3 or not parts[1].isdigit():
            print(f'MALFORMED {rec.rstrip()}')
            continue
        path, ln, code = parts
        if path not in files:
            files[path] = []
            order.append(path)
        files[path].append((int(ln), code))
    total = 0
    for path in order:
        hits, calls = read(path, files[path])
        total += calls
        for ln, why in hits:
            print(f'HIT {path}:{ln}: {why}')
    print(f'TOTAL {total}')


main()
