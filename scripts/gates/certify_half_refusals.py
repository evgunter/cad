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

# The scalar a bridge call is made on: a one-letter type parameter, a
# qualified path that ends in `>` (`<T as Real>`, `Sym<T>`), `Real`
# itself, or a scalar by name.
RECEIVER = r'(?:\b[A-Z]|>|\bReal|\bf64|\bInterval|\bProbe|\bDual64|\bDualInterval)'
CALL = re.compile(RECEIVER + r'\s*::\s*certified\b')


def closing(text, at):
    """The index past the bracket that closes the one opening at `at`."""
    depth = 0
    for i in range(at, len(text)):
        c = text[i]
        if c in '([{':
            depth += 1
        elif c in ')]}':
            depth -= 1
            if depth == 0:
                return i + 1
    return None


def read(path, lines):
    """The calls in one file: `(line, why)` for each that does not
    propagate, and the number read."""
    text = '\n'.join(code for _, code in lines)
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
        rest = text[m.end():]
        opened = len(rest) - len(rest.lstrip())
        if not rest.lstrip().startswith('('):
            calls += 1
            hits.append((line_of(m.start()), 'named without being called, so its refusal is whoever calls it'))
            continue
        open_at = m.end() + opened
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
        while True:
            tail = text[end:].lstrip()
            adaptor = re.match(r'\.\s*map_err\s*\(', tail)
            if not adaptor:
                break
            skipped = len(text[end:]) - len(tail)
            close = closing(text, end + skipped + adaptor.end() - 1)
            if close is None:
                break
            end = close
        if not text[end:].lstrip().startswith('?'):
            hits.append((line_of(m.start()), 'does not end in `?`'))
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
