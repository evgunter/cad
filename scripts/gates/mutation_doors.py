"""Every public mutation door into a `topo::Body`, read from `topo/src`.

Read by `mutation-doors.sh`. The walk `topo::source_walk::mutation_doors`
made in Rust, made here over `rust_strip.blank`'s view (every comment,
string and char literal written as spaces, offsets kept):

    mutation_doors.py ROOT

A door is a `fn` with a body whose parameter list takes `&mut self` or
`&mut Body`, and which is public: a bare `pub` precedes its `fn` across
any run of `const` / `async` / `unsafe` / `extern`, or it is
`pub(crate)`, named as one of the construction tier's methods
(`topo/src/construction.rs`'s every `fn`), and declared in an inherent
`impl … Body<…>`. A `fn` declared inside another's body outside any
`impl` block there (fn-local) is no door, `pub` or not. A door's text
is its own body, every item declared inside it blanked and every `use`
declaration in it blanked.

Prints one door a line, tab-separated: the file, the line of its `fn`
token, its name, then the names it reaches (`NAME` for each needle of
`NEEDLES` its own body names as a whole token, not as a module path),
then `debug_assert` where its body holds one. Then `TOTAL n`.

WHAT IT CANNOT SEE, as the Rust walk could not: delegation (a call one
hop down reads as not made), a door outside `topo/src`, module
visibility (every `pub` counts, which over-counts), `cfg` (text is
read), aliasing, and a local or field spelled like a needle (read as the
call). A named `fn` head it recognises and cannot read is a refusal
(exit 3), never a skip: a dropped item is a door nothing classifies.
"""
import glob
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import rust_strip  # noqa: E402

NEEDLES = [
    "mint_pcurves", "mint_pcurves_of", "assert_euler_postcondition",
    "begin_surgery", "enter_surgery", "sweep_and_close", "close_gated",
    "leave_surgery_and_sweep", "close_already_checked", "leave_surgery",
    "validate_closed", "validate_geometric", "validate",
]


def identish(c):
    return c.isalnum() or c == "_"


def is_token(s, i, n):
    return (i == 0 or not identish(s[i - 1])) and (i + n >= len(s) or not identish(s[i + n]))


def tokens(s, needle):
    open_ended = not identish(needle[-1])
    at = s.find(needle)
    while at != -1:
        if (at == 0 or not identish(s[at - 1])) and (open_ended or at + len(needle) >= len(s) or not identish(s[at + len(needle)])):
            yield at
        at = s.find(needle, at + 1)


def balanced_end(s, open_):
    depth = 0
    for i in range(open_, len(s)):
        c = s[i]
        if c in "([{":
            depth += 1
        elif c in ")]}":
            depth -= 1
            if depth < 0:
                return None
            if depth == 0:
                return i
    return None


def item_body(s, frm):
    """('body', start, end) with both braces, ('decl', i), or ('open',)."""
    paren = bracket = 0
    for i in range(frm, len(s)):
        c = s[i]
        if c == "(":
            paren += 1
        elif c == ")":
            paren = max(paren - 1, 0)
        elif c == "[":
            bracket += 1
        elif c == "]":
            bracket = max(bracket - 1, 0)
        elif c == ";" and paren == 0 and bracket == 0:
            return ("decl", i)
        elif c == "{" and paren == 0 and bracket == 0:
            end = balanced_end(s, i)
            return ("body", i, end + 1) if end is not None else ("open",)
    return ("open",)


def ident_after(s, frm):
    m = re.compile(r"\s*([A-Za-z0-9_]+)").match(s, frm)
    return (m.group(1), m.end()) if m else None


def param_list_start(s, frm):
    i, angle = frm, 0
    while i < len(s):
        c = s[i]
        if c == "-" and s[i + 1:i + 2] == ">":
            i += 1
        elif c == "<":
            angle += 1
        elif c == ">" and angle > 0:
            angle -= 1
        elif c == "(" and angle == 0:
            return i
        elif angle == 0 and not c.isspace():
            return None
        i += 1
    return None


class Refused(Exception):
    pass


def fns(code, path):
    out = []
    at = 0
    while True:
        kw = code.find("fn", at)
        if kw == -1:
            break
        at = kw + 2
        if not is_token(code, kw, 2):
            continue
        got = ident_after(code, at)
        if not got:
            continue
        name, after = got
        open_ = param_list_start(code, after)
        close = balanced_end(code, open_) if open_ is not None else None
        body = item_body(code, close) if close is not None else ("open",)
        if body[0] == "body":
            start, end = body[1], body[2]
            at = start + 1
            line_start = code.rfind("\n", 0, kw) + 1
            out.append({"name": name, "lead": code[line_start:kw], "params": code[open_:close],
                        "start": start, "end": end, "kw": kw})
        elif item_body(code, at)[0] == "decl":
            continue
        else:
            line = code.count("\n", 0, kw) + 1
            raise Refused(f"{path}:{line}: a named fn the item scan could not read: {code[kw:kw + 80]!r}")
    for i, item in enumerate(out):
        own = list(code[item["start"]:item["end"] - 1])
        for inner in out[i + 1:]:
            if inner["kw"] >= item["end"]:
                break
            head = max(code.rfind(";", 0, inner["kw"]), code.rfind("{", 0, inner["kw"]), code.rfind("}", 0, inner["kw"])) + 1
            for k in range(head - item["start"], inner["end"] - item["start"]):
                if 0 <= k < len(own) and own[k] != "\n":
                    own[k] = " "
        item["own"] = "".join(own)
        hosted = any(h["start"] <= item["kw"] < h["end"] for h in out[:i])
        item["fn_local"] = hosted and not directly_in_an_impl(code, item["kw"], out[:i])
    return out


def directly_in_an_impl(code, kw, before):
    depth = 0
    open_ = None
    for i in range(kw - 1, -1, -1):
        c = code[i]
        if c == "}":
            depth += 1
        elif c == "{":
            if depth == 0:
                open_ = i
                break
            depth -= 1
    if open_ is None or any(b["start"] == open_ for b in before):
        return False
    head = max(code.rfind(";", 0, open_), code.rfind("{", 0, open_), code.rfind("}", 0, open_)) + 1
    return any(is_token(code, head + m.start(), 4) for m in re.finditer("impl", code[head:open_]))


def public_qualifiers_precede(code, kw):
    end = kw
    while True:
        while end > 0 and code[end - 1].isspace():
            end -= 1
        start = end
        while start > 0 and identish(code[start - 1]):
            start -= 1
        word = code[start:end]
        if word == "pub":
            return True
        if word in ("const", "async", "unsafe", "extern") and start < end:
            end = start
            continue
        return False


def enclosing_impl(code, at):
    best = None
    frm = 0
    while True:
        start = code.find("impl", frm)
        if start == -1 or start > at:
            break
        frm = start + 4
        line = code.rfind("\n", 0, start) + 1
        if code[line:start].strip() or (start + 4 < len(code) and identish(code[start + 4])):
            continue
        open_ = code.find("{", start)
        if open_ == -1:
            continue
        close = balanced_end(code, open_)
        if open_ < at and close is not None and at < close:
            best = code[start:open_]
    return best


def uses_blanked(s):
    out = list(s)
    for at in tokens(s, "use"):
        if s[:at].endswith("r#") or s[at + 3:].lstrip().startswith("<"):
            continue
        semi = s.find(";", at)
        end = len(s) if semi == -1 else semi + 1
        for k in range(at, end):
            if out[k] != "\n":
                out[k] = " "
    return "".join(out)


def names(code, name):
    for at in tokens(code, name):
        rest = code[at + len(name):].lstrip()
        if not rest.startswith("::") or rest[2:].lstrip().startswith("<"):
            return True
    return False


def doors(root):
    src = os.path.join(root, "crates/topo/src")
    files = sorted(glob.glob(os.path.join(src, "**/*.rs"), recursive=True))
    if len(files) <= 20 or not any(f.endswith("/lib.rs") for f in files):
        raise Refused(f"the walk of {src} found {len(files)} file(s) and no lib.rs: it is not reading topo/src")
    cons = [f for f in files if os.path.basename(f) == "construction.rs"]
    if not cons:
        raise Refused("topo/src/construction.rs is not there")
    tier = {f["name"] for f in fns(rust_strip.blank(open(cons[0], encoding="utf-8").read()), cons[0])}
    if len(tier) <= 40:
        raise Refused(f"the construction tier read only {len(tier)} door(s): the module's shape changed")
    out = []
    for path in files:
        code = rust_strip.blank(open(path, encoding="utf-8").read())
        for item in fns(code, path):
            public = public_qualifiers_precede(code, item["kw"])
            head = enclosing_impl(code, item["kw"]) if "pub(crate)" in item["lead"] and item["name"] in tier else None
            sealed = head is not None and "Body<" in head and " for " not in head
            if item["fn_local"] or not (public or sealed):
                continue
            if "&mut self" not in item["params"] and "&mut Body" not in item["params"]:
                continue
            own = uses_blanked(item["own"])
            reached = [n for n in NEEDLES if names(own, n)]
            if "debug_assert" in own:
                reached.append("debug_assert")
            rel = os.path.relpath(path, root)
            out.append((rel, code.count("\n", 0, item["kw"]) + 1, item["name"], reached))
    return out


if __name__ == "__main__":
    try:
        found = doors(sys.argv[1])
    except Refused as e:
        print(f"REFUSED {e}")
        sys.exit(3)
    for rel, line, name, reached in found:
        print("\t".join([rel, str(line), name, " ".join(reached)]))
    print(f"TOTAL {len(found)}")
