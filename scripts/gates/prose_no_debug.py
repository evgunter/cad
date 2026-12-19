"""Every place a renderer or a binding raise formats with `Debug`.

    prose_no_debug.py

Run from the repository root. Prints one line per site,
`FILE:LINE<TAB>KIND<TAB>WHERE<TAB>WHAT`, then `READ FILES BODIES`, the
files and renderer bodies it read:

- `renderer`: a `{…:?}` placeholder in a string literal, or a
  `Debug::fmt` call, inside a renderer body. A renderer body is the
  body of an `impl … Display for …` or `impl … Say for …`, or of a
  method of an inherent impl whose signature takes `self` and a
  `Formatter` (the `write` `geom_brep::ended_by_write!` wraps, a
  `write_payload`, `topo::shell`'s `AsShelled::write`).
- `raise`: a `typed_err(` call in `crates/pncad-py/src` whose message
  (its third argument, or the initializer of the nearest `let` binding
  it names) holds a `{…:?}` placeholder.

The files read are every `.rs` file under a `src` directory of the
tree, hidden directories and `target` out. The scope is the census's
it replaces (`prose_census.rs`, deleted): test code under `src` is
read too.
"""
import bisect
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import rust_strip

PLACEHOLDER = re.compile(r"\{\{|\}\}|\{([^{}]*)\}")
IMPL = re.compile(r"(?<![A-Za-z0-9_])impl(?=[\s<])")
FN = re.compile(r"(?<![A-Za-z0-9_])fn\s+(\w+)")
DEBUG_FMT = re.compile(r"\bDebug\s*>?\s*::\s*fmt\b")
NOT_NEWLINE = re.compile(r"[^\n]")
TYPED_ERR = re.compile(r"(?<![A-Za-z0-9_])typed_err\s*\(")


def sources():
    out = []
    for d, dirs, files in os.walk("."):
        dirs[:] = sorted(x for x in dirs if x != "target" and not x.startswith("."))
        if "src" not in d.split(os.sep):
            continue
        out.extend(os.path.join(d, f)[2:] for f in sorted(files) if f.endswith(".rs"))
    return out


def close_of(code, at, open_ch="{", close_ch="}"):
    depth = 0
    for i in range(at, len(code)):
        c = code[i]
        if c == open_ch:
            depth += 1
        elif c == close_ch:
            depth -= 1
            if depth == 0:
                return i
    return None


def head_end(code, i):
    """The `{` that opens the impl whose head starts at `i`, skipping
    generic brackets (an arrow's `>` is not one); None at a `;`."""
    depth = 0
    for j in range(i, len(code)):
        c = code[j]
        if c == "<":
            depth += 1
        elif c == ">" and code[j - 1] != "-":
            depth -= 1
        elif c == "{" and depth <= 0:
            return j
        elif c == ";" and depth <= 0:
            return None
    return None


def strip_generics(head):
    out, depth = [], 0
    for j, c in enumerate(head):
        if c == "<":
            depth += 1
        elif c == ">" and (j == 0 or head[j - 1] != "-"):
            depth -= 1
        elif depth <= 0:
            out.append(c)
    return "".join(out)


def renderer_bodies(code):
    """(what, start, end) for each renderer body in `code`, the blanked
    view of a file."""
    out = []
    for m in IMPL.finditer(code):
        open_ = head_end(code, m.end())
        if open_ is None:
            continue
        head = strip_generics(code[m.end():open_])
        close = close_of(code, open_)
        if close is None:
            continue
        parts = re.split(r"\s+for\s+", " " + head.strip() + " ", maxsplit=1)
        if len(parts) == 2:
            trait = parts[0].strip().rsplit("::", 1)[-1]
            if trait in ("Display", "Say"):
                out.append((f"impl {trait} for {parts[1].strip()}", open_ + 1, close))
            continue
        name = head.strip().rsplit("::", 1)[-1]
        for f in FN.finditer(code, open_, close):
            body = code.find("{", f.end(), close)
            if body < 0:
                continue
            signature = code[f.end():body]
            if ";" in signature or "self" not in signature or "Formatter" not in signature:
                continue
            end = close_of(code, body)
            if end is not None:
                out.append((f"{name}::{f.group(1)}", body + 1, end))
    return out


def debug_placeholders(literal):
    for m in PLACEHOLDER.finditer(literal):
        inner = m.group(1)
        if inner is not None and ":" in inner and inner.split(":", 1)[1].rstrip().endswith("?"):
            yield m.group(0)


def top_level_args(code, open_, close):
    args, depth, start = [], 0, open_ + 1
    for i in range(open_ + 1, close):
        c = code[i]
        if c in "([{":
            depth += 1
        elif c in ")]}":
            depth -= 1
        elif c == "," and depth == 0:
            args.append((start, i))
            start = i + 1
    args.append((start, close))
    return args


def let_initializer(code, name, before):
    last = None
    for m in re.finditer(r"\blet\s+(?:mut\s+)?" + re.escape(name) + r"\b[^=;]*=", code[:before]):
        last = m
    if last is None:
        return None
    depth = 0
    for i in range(last.end(), before):
        c = code[i]
        if c in "([{":
            depth += 1
        elif c in ")]}":
            depth -= 1
        elif c == ";" and depth == 0:
            return (last.end(), i)
    return None


def main():
    found, files, bodies = [], 0, 0
    for path in sources():
        files += 1
        with open(path, encoding="utf-8") as fh:
            text = fh.read()
        if not any(w in text for w in ("Display", "Say", "Formatter", "typed_err")):
            continue
        # One lexing pass: the blanked view and the string literals.
        pieces, literals, i = [], [], 0
        for kind, s, e in rust_strip.spans(text):
            pieces.append(text[i:s])
            pieces.append(NOT_NEWLINE.sub(" ", text[s:e]))
            i = e
            if kind == "string":
                literals.append((s, e))
        pieces.append(text[i:])
        code = "".join(pieces)
        starts = [s for s, _ in literals]

        def line(at, text=text):
            return text.count("\n", 0, at) + 1

        def in_span(lo, hi, literals=literals, starts=starts):
            for k in range(bisect.bisect_left(starts, lo), len(literals)):
                s, e = literals[k]
                if s >= hi:
                    break
                if e <= hi:
                    yield s, e

        for what, lo, hi in renderer_bodies(code):
            bodies += 1
            for s, e in in_span(lo, hi):
                for ph in debug_placeholders(text[s:e]):
                    found.append(f"{path}:{line(s)}\trenderer\t{what}\t{ph}")
            for m in DEBUG_FMT.finditer(code, lo, hi):
                found.append(f"{path}:{line(m.start())}\trenderer\t{what}\tDebug::fmt")
        if not path.startswith("crates/pncad-py/src/"):
            continue
        for m in TYPED_ERR.finditer(code):
            open_ = m.end() - 1
            close = close_of(code, open_, "(", ")")
            if close is None:
                continue
            args = top_level_args(code, open_, close)
            if len(args) < 3:
                continue
            spans = [args[2]]
            message = code[args[2][0]:args[2][1]].strip()
            if re.fullmatch(r"\w+", message):
                bound = let_initializer(code, message, m.start())
                if bound:
                    spans.append(bound)
            for lo, hi in spans:
                for s, e in in_span(lo, hi):
                    for ph in debug_placeholders(text[s:e]):
                        found.append(f"{path}:{line(m.start())}\traise\ttyped_err({message})\t{ph}")
    for row in sorted(set(found)):
        print(row)
    print(f"READ {files} {bodies}")


main()
