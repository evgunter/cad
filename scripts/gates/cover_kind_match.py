"""The region an entity occupies, read outside its cover: counted per file.

Read by `cover-kind-match.sh`. Reads `gate_rust_code`'s `path:line:code`
records on stdin (comments and literals already stripped, test code
skipped) and finds, per file, every site of these shapes:

- `arm`: a kind of `geom`'s `Surface` or `Curve3` in PATTERN position (a
  match arm, `if let`/`while let`, `let … else`, or `matches!`) whose
  governed code names the region vocabulary below. A kind is the enum's
  variant however the file names it (the names are RESOLVED, below). A
  match arm governs its body; an `if let` its block; a `let … else` the
  rest of its enclosing block; a `matches!` the rest of its statement (an
  `if` block included). A pattern nested in a struct or tuple pattern
  (`Self::Span { carrier: Curve3::Line(_), .. }`) counts at the outer
  pattern's arm: the counter climbs out of every bracket that is not a
  block until it meets the pattern's `=>`, `=` or its statement's end, so
  no nesting depth is assumed. One arm is one site, however many kinds
  its alternatives name.
- `ball`: a literal torus or sphere ball, read off the code's SUMS
  structurally (`balls`): the code is tokenized and its brackets nested,
  every chain of operands joined by arithmetic is split into its signed
  summands, and a summand that is a bare parenthesized sum is flattened
  into its own (its sign carried), however deep and however rustfmt
  wraps it. The flattened set is a ball if it holds, each with a `+`
  sign, a major and a minor radius (a torus: `R + r`, `offset + R + r`,
  `t.major_radius() + t.minor_radius`, `R.abs() + r`), or a distance and
  a radius (a sphere: `pad + (c − q).norm() + radius`, `(q − c).norm() +
  (R + r)`, `s.radius + c.distance(q.center())`); whatever else it
  holds. A leaf is a whole operand, never a factor of a product (`r ·
  cos v`, a chart metric). A radius is named one, a bare `r` or `rho`, a
  conic's `speed_hi()`, or a name the file binds to one by `let` (read
  uncalled). One sum is one site. Not a ball, by structure: the bound
  `|a² − b²| ≤ |a − b|·(a + b)`, a sum multiplied by a factor that
  subtracts and names every one of its terms (`(R − r)·(R + r)` its
  simplest case); and a sum of the radii's perturbations (operands whose
  first word is `d` or `delta`). Two tori's radii summed
  (`(R1 + r1) + (R2 + r2)`) is a ball sum and counts.
- `whole`: a whole carrier's cover read (`.cover()` with no argument):
  the region of the whole carrier, where a consumed span or face reads
  its own (`Curve3::cover_over`, `topo::edge_cover`, `topo::face_cover`).
- `reader`: a reference to one of `topo`'s cover doors outside its homes,
  by whole token (a call, a turbofish, a path, a method call and a
  point-free use are each one; a `use` naming it is not a read), grouped
  by its file, its enclosing fn and the door (a swap of one door for
  another in one fn is a new reader and a vanished one). A fn name
  declared more than once in a file is qualified by its `impl`'s self
  type (`Type::name`), and one still shared by its order (`name#2`).
  The doors are DERIVED: every free `fn` declared `pub` or `pub(…)` at
  the top level of `topo`'s `cover.rs` and `boxes.rs` (production code),
  less NOT_DOORS, so a new door is a new reader's subject the day it
  lands. A door's own `fn` is not a reference. Readers are not held to
  the base: each is written to `--reader-sites` for `site_markers.py`,
  which finds the `// cover-reader: DIRECTION — ARGUMENT` marker that
  states the direction the site reads looseness in.

NAME RESOLUTION, per file. `Surface`, `Curve3` and `geom::`-qualified
paths to them; every `… as NAME` alias of either; the variants a `use`
brings into scope bare (`use Surface::{Plane, Sphere}`, `use Curve3::*`,
through an alias too); and `Self::` inside an `impl` whose self type is
either (geom's own `impl Curve3`). The variants are read off the enums'
own declarations (VARIANTS_FROM), so a new variant is seen. An alias or
an import counts in the whole file wherever it was declared (a `use`
inside one fn is read file-wide): over-counting, the safe direction.

THE REGION VOCABULARY, read by identifier: an identifier counts if one
of its words (split at `_` and at case changes) is a region word (box
other than `std`'s `Box`, aabb, bbox, ball, reach, extent, support,
hull, cover, covered; and a distance range's: near, nearest, far,
farthest, distance, clear, clearance), or it is one of the carrier
bounds a region is built of (REGION_IDENTS: the speed bounds, the
semi-axes, the control net, the cover's range readings). The enclosing
`fn`'s name counts the same way, and also on the words a pivot, floor
or lever of a region is named by (foot, floor, pivot, lever).

    cover_kind_match.py [--counts-only] [--reader-sites FILE] [--lines FILE]

Prints `COUNT kind n file` for each kind (arm, ball, whole) and file, held to the
base's count by `census_ratchet.py` (the same counter run on the
base's tree, `--counts-only`, which prints those lines alone); then
`TOTAL …`. `--reader-sites FILE` writes each reader as a site record in
`site_markers.py`'s SITES shape: the file, the reference's line, the
door, the ordinal 1, the payload columns FN and DOOR, and the line's
code. `--lines FILE` also prints `LINES kind FILE:LINE FN` for each of
that file's sites.

WHAT IT CANNOT SEE. A kind read through a method rather than a pattern
(`carrier.conic()`, `surface.kind() == …`, a `SurfaceKind`/`CurveKind`
match), so a site that dispatches on `kind()` is not counted. A region
built under a name the vocabulary does not hold (a `size`, a `radius`
returned bare, an `arm` built from a carrier's radii, a point set a lever
is the farthest of). A variant reached through a re-export under another
module's name (`pub use geom::Surface::Plane` elsewhere, then `use
that::Plane`), and an alias declared in another file. Macro bodies are
read as written. A ball whose radius is named none of those, a torus
sum whose operands are not named `major`/`minor`, and a sum built
across statements (`let s = R; s + r`). A
`whole` read of a cover whose receiver is not a carrier (a topo section
circle's `cover()`) is counted all the same, the safe direction.

COUNTS ARE PER FILE TOTALS, so a site deleted and another added in the
same file leaves the count unmoved; the base is the change's own merge
base, so no slack outlives the change that made it.
"""
import bisect
import functools
import gc
import re
import sys


COVER_HOMES = re.compile(r'^crates/(geom/src/cover\.rs|geom/src/cover/|topo/src/cover\.rs)')
READER_HOMES = ('crates/topo/src/boxes.rs', 'crates/topo/src/cover.rs')
# The homes' public free fns that are not region doors, each with why.
NOT_DOORS = {
    # The band's own tolerance a box is padded by: its reader reads the
    # box it pads, and that box's reader is the site.
    'sweep_pad',
    # The same pad as the width a scalar enters it by.
    'sweep_pad_width',
    # An edge's end vertex's point, which the edge's cover hulls: a
    # point of the region, not a bound on it.
    'edge_end_point',
}
# Region doors outside topo's homes whose readers are registered as
# topo's are, each with its home, which is not a reader.
EXTRA_DOORS = {
    # An edge's reach from a point over a carrier's span, geom-brep's
    # reading of the carrier's cover there (topo's own is
    # `piece_reach_bounds`).
    'span_reach_bounds': 'crates/geom-brep/src/extent.rs',
    # A curve's nearest over a window, off the cover the curve keeps:
    # `arc_cover`'s nearest distance for an edge asked from many points.
    'nearest_over': 'crates/geom/src/cover/readings.rs',
}
VARIANTS_FROM = {
    'Surface': 'crates/geom/src/surfaces.rs',
    'Curve3': 'crates/geom/src/curves.rs',
}

IDENT = re.compile(r'[A-Za-z_]\w*')
REGION_WORDS = {'aabb', 'bbox', 'box', 'ball', 'reach', 'extent', 'support', 'hull',
                'cover', 'covered', 'near', 'nearest', 'far', 'farthest', 'distance',
                'clear', 'clearance'}
REGION_IDENTS = {'speed_lo', 'speed_hi', 'speed_range', 'speed_floor', 'speed_upper_bound',
                 'semi_axes', 'distance_range', 'range_along', 'range_about', 'control'}
FN_WORDS = REGION_WORDS | {'foot', 'floor', 'pivot', 'lever'}


def whole_word(name):
    """A regex for `name` that starts a word. The name is found first and
    its start tested after (`fn(?<!\\wfn)` is `\\bfn`), so a search jumps
    from one to the next where a leading `\\b` stops at every character."""
    return name + r'(?<!\w' + name + ')'


FN = re.compile(whole_word('fn') + r'\s+([A-Za-z_]\w*)')
IMPL = re.compile(whole_word('impl') + r'\b')
USE = re.compile(whole_word('use') + r'\b[^;]*;')
WHOLE = re.compile(r'\.cover\(\s*\)')
PUB_FN = re.compile(r'\bpub(?:\s*\([^)]*\))?\s+(?:(?:const|async|unsafe)\s+)*fn\s+([A-Za-z_]\w*)')
# A struct pattern's or literal's `{` follows its type's path, whose last
# segment is capitalized (`Self::Span {`, `geom::Circle {`); every other
# `{` opens a block (`match self {`, `if x {`, `=> {`, `) {`, `|c| {`).
STRUCT_HEAD = re.compile(r'(?:^|[^\w])(?:[A-Za-z_]\w*::)*[A-Z]\w*\s*$')

OPEN, CLOSE = '([{', ')]}'


@functools.lru_cache(maxsize=None)
def words(ident):
    out = []
    for part in ident.split('_'):
        out += [w.lower() for w in re.findall(r'[A-Z]?[a-z0-9]+|[A-Z]+(?![a-z])', part)]
    return out


def region(text):
    for ident in IDENT.findall(text):
        if ident in REGION_IDENTS:
            return True
        if ident == 'Box':
            continue
        if REGION_WORDS.intersection(words(ident)):
            return True
    return False


@functools.lru_cache(maxsize=None)
def scan_events(stops):
    """What `scan_to` looks at: a bracket, or a character a stop starts with."""
    return re.compile('[' + re.escape(OPEN + CLOSE + ''.join(s[0] for s in stops)) + ']')


def scan_to(text, i, stops):
    """From `i`, the first of `stops` at depth 0 — `(index, stop)` — or
    `(index, 'neg')` where a closer leaves the depth `i` started at."""
    depth = 0
    for m in scan_events(tuple(stops)).finditer(text, i):
        i, c = m.start(), m.group()
        if depth == 0:
            for stop in stops:
                if text.startswith(stop, i):
                    if stop == '=' and (text.startswith('==', i) or text.startswith('=>', i)
                                        or text[i - 1] in '!<>=+-*/%&|^'):
                        continue
                    return i, stop
        if c in OPEN:
            depth += 1
        elif c in CLOSE:
            depth -= 1
            if depth < 0:
                return i, 'neg'
    return len(text), 'eof'


def opener_of(text, k):
    """The index of the opener the closer at `text[k]` closes."""
    depth = 0
    for j in range(k - 1, -1, -1):
        c = text[j]
        if c in CLOSE:
            depth += 1
        elif c in OPEN:
            if depth == 0:
                return j
            depth -= 1
    return 0


def statement_start(text, i, exits=0):
    """Where the statement holding `text[i]` starts, passing out of
    `exits` enclosing brackets first (a nested pattern's)."""
    depth = 0
    for j in range(i - 1, -1, -1):
        c = text[j]
        if c in CLOSE:
            if c == '}' and depth == 0 and exits == 0:
                return j + 1
            depth += 1
        elif c in OPEN:
            if depth > 0:
                depth -= 1
            elif exits > 0:
                exits -= 1
            else:
                return j + 1
        elif c in ';,' and depth == 0 and exits == 0:
            return j + 1
    return 0


def is_block(text, opener):
    """Whether the `{` at `opener` opens a block rather than a struct
    pattern or literal."""
    return not STRUCT_HEAD.search(text[statement_start(text, opener):opener])


def block(text, i):
    """The block opening at `text[i] == '{'`."""
    k, _ = scan_to(text, i + 1, [])
    return text[i:k + 1]


def arm_body(text, i):
    while i < len(text) and text[i] in ' \n\t':
        i += 1
    if i < len(text) and text[i] == '{':
        return block(text, i)
    k, _ = scan_to(text, i, [','])
    return text[i:k]


def governed(text, start, end):
    """Where the kind at `text[start:end]` stands in a pattern, its key
    (the place its pattern ends) and the code it governs; else None."""
    pos, exits = end, 0
    while True:
        k, tok = scan_to(text, pos, ['=>', ';', ',', '='])
        if tok == ',':
            k, tok = scan_to(text, k + 1, [])
        if tok != 'neg':
            break
        opener = opener_of(text, k)
        if text[opener] == '(' and text[:opener].rstrip().endswith('matches!'):
            at = statement_start(text, opener)
            k4, _ = scan_to(text, at, [';'])
            return k, text[at:k4]
        if text[opener] == '{' and is_block(text, opener):
            return None
        exits += 1
        pos = k + 1
    if tok == '=>':
        return k, arm_body(text, k + 2)
    if tok != '=':
        return None
    before = text[statement_start(text, start, exits):start]
    if not re.search(r'\blet\b', before):
        return None
    k2, tok2 = scan_to(text, k + 1, ['{', ';'])
    if tok2 == '{' and re.search(r'\b(if|while)\s+let\b', before):
        return k, block(text, k2)
    if tok2 == '{' and re.search(r'\belse\s*$', text[k + 1:k2]):
        k3, _ = scan_to(text, k2, [])
        return k, text[k2:k3]
    return None


def assemble(lines):
    parts, starts, pos = [], [], 0
    for i in range(1, max(lines) + 1):
        starts.append(pos)
        t = lines.get(i, '')
        parts.append(t + '\n')
        pos += len(t) + 1
    return ''.join(parts), starts


def variants_of(files):
    """Each kind enum's variants, read off its declaration."""
    out = {}
    for enum, path in VARIANTS_FROM.items():
        if path not in files:
            continue
        text, _ = assemble(files[path])
        m = re.search(r'\bpub\s+enum\s+' + enum + r'\b[^{]*\{', text)
        if not m:
            continue
        body = block(text, m.end() - 1)[1:-1]
        names, depth = [], 0
        for tok in re.finditer(r'[{}()\[\]]|\b[A-Z]\w*\b', body):
            t = tok.group(0)
            if t in OPEN:
                depth += 1
            elif t in CLOSE:
                depth -= 1
            elif depth == 0:
                names.append(t)
        out[enum] = sorted(set(names))
    return out


def kind_pattern(text, variants):
    """The regex of every spelling of a kind in this file, the spans of
    the `impl` blocks of a kind enum (where `Self::` is one), and the
    `Self::` regex."""
    heads = {enum: {enum} for enum in variants}
    for enum in variants:
        for m in re.finditer(whole_word(enum) + r'\s+as\s+([A-Za-z_]\w*)', text):
            heads[enum].add(m.group(1))
    bare = set()
    for m in USE.finditer(text):
        stmt = m.group(0)
        for enum, names in heads.items():
            for head in names:
                for g in re.finditer(r'\b' + head + r'::(\{[^}]*\}|\*|[A-Z]\w*)', stmt):
                    sel = g.group(1)
                    if sel == '*':
                        bare.update(variants[enum])
                    else:
                        bare.update(v for v in re.findall(r'\b[A-Z]\w*\b', sel)
                                    if v in variants[enum])
    alts = []
    for enum, names in heads.items():
        if not variants[enum]:
            continue
        alts.append('(?:' + '|'.join(map(whole_word, sorted(names))) + ')::(?:'
                    + '|'.join(variants[enum]) + r')\b')
    if bare:
        alts.append(r'(?<![:\w])(?:' + '|'.join(sorted(bare)) + r')\b(?!\s*::)')
    every = sorted({v for vs in variants.values() for v in vs})
    selfs = re.compile(whole_word('Self') + '::(?:' + '|'.join(every) + r')\b') if every else None
    impls = []
    for m in IMPL.finditer(text) if selfs and selfs.search(text) else ():
        k, tok = scan_to(text, m.end(), ['{', ';'])
        if tok != '{':
            continue
        header = text[m.end():k].strip()
        if header.startswith('<'):
            close, depth = 0, 0
            for j, c in enumerate(header):
                depth += {'<': 1, '>': -1}.get(c, 0)
                if depth == 0:
                    close = j
                    break
            header = header[close + 1:]
        self_ty = re.split(r'\bfor\b', header)[-1]
        self_ty = re.split(r'\bwhere\b', self_ty)[0]
        base = re.sub(r'<.*', '', self_ty, flags=re.S).split('::')[-1].strip()
        if any(base in names for names in heads.values()):
            impls.append((k, k + len(block(text, k))))
    return (re.compile('|'.join(alts)) if alts else None), impls, selfs


def fn_spans(text):
    spans = []
    for m in FN.finditer(text):
        k, tok = scan_to(text, m.end(), ['{', ';'])
        if tok == '{':
            spans.append((m.start(), k + len(block(text, k)), m.group(1)))
    return spans




def impl_type(header):
    """The self type an `impl` header names: `impl<T> Tr for X<T>` is `X`."""
    header = re.split(r'\bwhere\b', header)[0]
    while True:
        cut = re.sub(r'<[^<>]*>', '', header)
        if cut == header:
            break
        header = cut
    header = re.split(r'\bfor\b', header)[-1]
    names = re.findall(r'[A-Za-z_]\w*', header)
    return names[-1] if names else '-'


def fn_labels(text):
    """`fn_spans` with each name made unique in its file: a fn declared
    more than once is qualified by its `impl`'s self type (`Type::name`),
    and one still shared by its order among them (`name#2`)."""
    impls = []
    for m in IMPL.finditer(text):
        k, tok = scan_to(text, m.end(), ['{', ';'])
        if tok == '{':
            impls.append((k, k + len(block(text, k)), impl_type(text[m.end():k])))
    spans = fn_spans(text)
    names = [n for _, _, n in spans]
    out, seen = [], {}
    for a, b, n in spans:
        label = n
        if names.count(n) > 1:
            inside = [(x, t) for x, y, t in impls if x <= a < y]
            if inside:
                label = f'{max(inside)[1]}::{n}'
        seen[label] = seen.get(label, 0) + 1
        out.append([a, b, label, seen[label]])
    totals = {}
    for _, _, label, k in out:
        totals[label] = max(totals.get(label, 0), k)
    return [(a, b, label if totals[label] == 1 else f'{label}#{k}') for a, b, label, k in out]


def fn_at(spans, pos):
    best = None
    for a, b, name in spans:
        if a <= pos < b and (best is None or a > best[0]):
            best = (a, name)
    return best[1] if best else '-'


# A ball is read off the SUMS of the code, structurally. The code is
# tokenized and its brackets nested; every chain of operands joined by
# arithmetic operators is split into its signed summands, and a summand
# that is a bare parenthesized sum is flattened into its own summands
# (its sign carried), however deep. The flattened leaves are a ball if
# they hold, each with a `+` sign, a major and a minor radius (a torus)
# or a distance and a radius (a sphere), whatever else the sum holds
# (`offset + R + r`, `pad + |c − q| + r`, `|q − c| + (R + r)`).
TOKEN = re.compile(r'\s*(?:([A-Za-z_]\w*)|(\d[\w.]*)|(::|->|=>|==|!=|<=|>=|&&|\|\||[-+*/%]=|\S))')
OPEN, CLOSE = '([{', ')]}'
ARITH = {'+', '-', '*', '/', '%'}
PREFIX = {'-', '!', '*', '&'}
WRAPPERS = {'abs', 'clone', 'to_owned', 'into'}


def tokens(text, start, end):
    """The tokens of `text[start:end]`, each with its place in `text`."""
    return [(m.group(m.lastindex), m.start(m.lastindex)) for m in TOKEN.finditer(text, start, end)]


DELIMITER = re.compile(r'[()\[\]{};]')


def ball_regions(text, anchors):
    """The stretches of `text` between the `;`, `{` and `}` that stand in
    no group, less those with none of `anchors` (places in `text`). A
    group is a `(…)`, a `[…]` or a macro's `!{…}`, whatever is in it: what
    an operand can hold, so no sum crosses one of those delimiters, and a
    stretch without an anchor holds no ball."""
    out, groups, last = [], [], 0
    grouped = 0
    for m in DELIMITER.finditer(text):
        c, at = m.group(), m.start()
        if c in OPEN:
            group = c != '{' or grouped > 0 or text[last:at].rstrip().endswith('!')
            groups.append(group)
            grouped += group
            if group:
                continue
        elif c in CLOSE:
            if groups and groups.pop():
                grouped -= 1
                continue
        if not grouped:
            if bisect.bisect(anchors, last - 1) != bisect.bisect(anchors, at):
                out.append((last, at))
            last = at + 1
    if bisect.bisect(anchors, last - 1) != len(anchors):
        out.append((last, len(text)))
    return out


def nest(toks):
    """A bracket is one node `(opener, children, pos)`; a token `(tok, pos)`."""
    stack, opens = [[]], []
    for tok, pos in toks:
        if tok in OPEN:
            opens.append((tok, pos))
            stack.append([])
        elif tok in CLOSE and opens:
            o, p = opens.pop()
            kids = stack.pop()
            stack[-1].append((o, kids, p))
        else:
            stack[-1].append((tok, pos))
    while opens:
        o, p = opens.pop()
        kids = stack.pop()
        stack[-1].append((o, kids, p))
    return stack[0]


def tok(seq, j):
    return seq[j][0] if j < len(seq) and len(seq[j]) == 2 else None


def bracket(seq, j, opener):
    return j < len(seq) and len(seq[j]) == 3 and seq[j][0] == opener


def operand(seq, i):
    """`(end, op)` for the operand at `seq[i]`, or None. `op['group']` is
    a bare parenthesized group (no postfix), `op['segs']` the path and
    postfix chain as `(name, called)`, `op['groups']` every bracket in it."""
    j, neg = i, False
    while tok(seq, j) in PREFIX:
        neg ^= tok(seq, j) == '-'
        j += 1
    if tok(seq, j) == 'mut':
        j += 1
    segs, groups, bare = [], [], None
    if bracket(seq, j, '(') or bracket(seq, j, '['):
        bare = seq[j] if seq[j][0] == '(' else None
        groups.append(seq[j])
        j += 1
    elif tok(seq, j) and (IDENT.fullmatch(tok(seq, j)) or tok(seq, j)[0].isdigit()):
        segs.append([tok(seq, j), False])
        j += 1
        while tok(seq, j) == '::' and tok(seq, j + 1) and IDENT.fullmatch(tok(seq, j + 1)):
            segs.append([tok(seq, j + 1), False])
            j += 2
        if tok(seq, j) == '!' and j + 1 < len(seq) and len(seq[j + 1]) == 3:
            groups.append(seq[j + 1])
            segs, j = [], j + 2
    else:
        return None
    start = j
    while j < len(seq):
        if bracket(seq, j, '(') or bracket(seq, j, '['):
            groups.append(seq[j])
            if seq[j][0] == '(' and segs:
                segs[-1][1] = True
            j += 1
        elif tok(seq, j) == '.' and tok(seq, j + 1):
            segs.append([tok(seq, j + 1), False])
            j += 2
        elif tok(seq, j) == '?':
            j += 1
        elif tok(seq, j) == 'as' and tok(seq, j + 1):
            j += 2
        else:
            break
    return j, {'segs': segs, 'groups': groups, 'neg': neg,
               'group': bare if j == start else None}


def chain(seq, i):
    """`(end, summands)` for the arithmetic chain at `seq[i]`: each
    summand `[sign, [factor op, …]]`."""
    got = operand(seq, i)
    if got is None:
        return None
    j, op = got
    summands = [[-1 if op['neg'] else 1, [op]]]
    while tok(seq, j) in ARITH:
        o = tok(seq, j)
        nxt = operand(seq, j + 1)
        if nxt is None:
            break
        j, op = nxt
        if o in '+-':
            summands.append([(1 if o == '+' else -1) * (-1 if op['neg'] else 1), [op]])
        else:
            op['by'] = o
            summands[-1][1].append(op)
    return j, summands


def whole_chain(kids):
    got = chain(kids, 0)
    return got[1] if got and got[0] == len(kids) else None


def leaf_kind(op, bound):
    segs = [s for s in op['segs']]
    while segs and segs[-1][1] and segs[-1][0] in WRAPPERS:
        segs.pop()
    if not segs:
        return None
    name, called = segs[-1]
    if called and name in ('norm', 'distance'):
        return 'distance'
    w = words(name)
    if not w or w[0] in ('d', 'delta'):
        return None
    if 'major' in w:
        return 'major'
    if 'minor' in w:
        return 'minor'
    if 'radius' in w or w in (['r'], ['rho']) or name == 'speed_hi' or (name in bound and not called):
        return 'radius'
    return None


def flatten(summands, sign, leaves, ops, flat):
    for s, factors in summands:
        s *= sign
        if len(factors) == 1 and factors[0]['group'] is not None:
            inner = whole_chain(factors[0]['group'][1])
            if inner is not None:
                flat.add(id(factors[0]['group']))
                flatten(inner, s, leaves, ops, flat)
                continue
        ops.extend(factors)
        leaves.append((s, factors[0] if len(factors) == 1 else None))


def flat_tokens(node):
    if len(node) == 2:
        yield node[0]
    else:
        for k in node[1]:
            yield from flat_tokens(k)


def op_tokens(op):
    out = [n for n, _ in op['segs']]
    for g in op['groups']:
        out.extend(flat_tokens(g))
    return out


def difference_bound(factors):
    """The bound `|a² − b²| ≤ |a − b|·(a + b)`, `(R − r)·(R + r)` its
    simplest case: a product of a bare sum with a factor that subtracts
    and names every one of the sum's terms. The sum is the bound's second
    factor, not a ball. Returns the sums so excluded."""
    out = []
    if any(f.get('by', '*') != '*' for f in factors):
        return out
    for k, f in enumerate(factors):
        inner = whole_chain(f['group'][1]) if f['group'] is not None else None
        if inner is None or any(len(fs) != 1 for _, fs in inner):
            continue
        names = {fs[0]['segs'][-1][0] for _, fs in inner if fs[0]['segs']}
        for m, g in enumerate(factors):
            if m == k:
                continue
            toks = op_tokens(g)
            if '-' in toks and names and names <= set(toks):
                out.append(f['group'][1])
                break
    return out


def walk(seq, bound, out, flat, skip):
    i = 0
    while i < len(seq):
        got = chain(seq, i)
        if got is None:
            if len(seq[i]) == 3:
                walk(seq[i][1], bound, out, flat, skip)
            i += 1
            continue
        j, summands = got
        leaves, ops = [], []
        flatten(summands, 1, leaves, ops, flat)
        kinds = {leaf_kind(op, bound) for s, op in leaves if s > 0 and op is not None}
        if ({'major', 'minor'} <= kinds or {'distance', 'radius'} <= kinds) and id(seq) not in skip:
            node = seq[i]
            out.append(node[2] if len(node) == 3 else node[1])
        for _, factors in summands:
            skip.update(id(g) for g in difference_bound(factors))
        for op in ops:
            for g in op['groups']:
                if id(g) not in flat:
                    walk(g[1], bound, out, flat, skip)
        i = max(j, i + 1)


DISTANCE = re.compile(r'(?:norm|distance)(?![A-Za-z0-9_])')
MINOR = re.compile(r'[Mm][Ii][Nn][Oo][Rr]')


def balls(text):
    """Each ball's position: the start of the sum it is read in."""
    # A ball pairs a `major` leaf with a `minor` one, or a `distance` leaf
    # (a called `norm` or `distance`) with a radius: each holds an anchor,
    # and the walk below, the gate's cost, reads only the stretches with one.
    anchors = [m.start() for m in DISTANCE.finditer(text)]
    if 'major' in text.lower():
        anchors += [m.start() for m in MINOR.finditer(text)]
    if not anchors:
        return []
    bound = set(re.findall(r'\blet\s+(?:mut\s+)?([a-z_]\w*)\s*=[^;=]*?(?:radius|speed_hi)\b[^;]*;', text))
    out = []
    for start, end in ball_regions(text, sorted(anchors)):
        walk(nest(tokens(text, start, end)), bound, out, set(), set())
    return sorted(set(out))


def door_names(files):
    names = set()
    for path in READER_HOMES:
        if path not in files:
            continue
        text, _ = assemble(files[path])
        depth, last = 0, 0
        for m in PUB_FN.finditer(text):
            seg = text[last:m.start()]
            depth += seg.count('{') - seg.count('}')
            last = m.start()
            if depth == 0:
                names.add(m.group(1))
    return sorted((names - NOT_DOORS) | set(EXTRA_DOORS))


def sites(path, lines, variants, doors):
    """`(kind, line, fn)` for each counted site of one file."""
    text, starts = assemble(lines)
    line = lambda pos: bisect.bisect_right(starts, pos)  # noqa: E731
    fns = functools.cache(lambda: fn_spans(text))   # read only where a site asks
    out = []
    if not COVER_HOMES.match(path):
        kinds, impls, selfs = kind_pattern(text, variants)
        hits = list(kinds.finditer(text)) if kinds else []
        if selfs:
            hits += [m for m in selfs.finditer(text) if any(a <= m.start() < b for a, b in impls)]
        seen = set()
        for m in sorted(hits, key=lambda m: m.start()):
            got = governed(text, m.start(), m.end())
            if got is None or got[0] in seen:
                continue
            key, body = got
            fn = fn_at(fns(), m.start())
            if region(body) or FN_WORDS.intersection(words(fn)):
                seen.add(key)
                out.append(('arm', line(m.start()), fn))
        out += [('ball', line(p), fn_at(fns(), p)) for p in balls(text)]
        out += [('whole', line(m.start()), fn_at(fns(), m.start())) for m in WHOLE.finditer(text)]
    if path not in READER_HOMES and doors:
        labels = functools.cache(lambda: fn_labels(text))
        ref = re.compile('(' + '|'.join(doors) + r')\b')
        uses = functools.cache(lambda: [(u.start(), u.end()) for u in USE.finditer(text)])
        decls = {d.start(1) for d in FN.finditer(text)}
        for m in ref.finditer(text):
            if m.start() in decls or re.match(r'\w', text[m.start() - 1:m.start()]):
                continue
            if any(a <= m.start() < b for a, b in uses()):
                continue
            out.append(('reader', line(m.start()), (fn_at(labels(), m.start()), m.group(1))))
    return out


def option(args, name):
    if name in args:
        i = args.index(name)
        value = args[i + 1]
        del args[i:i + 2]
        return value
    return None


def option_flag(args, name):
    if name in args:
        args.remove(name)
        return True
    return False


def main():
    # One pass and an exit: a collection walks every token and frees none.
    gc.disable()
    args = sys.argv[1:]
    counts_only = option_flag(args, '--counts-only')
    reader_sites = option(args, '--reader-sites')
    lines_for = option(args, '--lines')
    files = {}
    for rec in sys.stdin:
        path, ln, code = rec.rstrip('\n').split(':', 2)
        files.setdefault(path, {})[int(ln)] = code
    variants = variants_of(files)
    missing = sorted(set(VARIANTS_FROM) - {e for e, vs in variants.items() if vs})
    if missing:
        print(f'REFUSED no variants read for {", ".join(missing)} from '
              f'{", ".join(VARIANTS_FROM[e] for e in missing)}: the kinds are unknown',
              file=sys.stderr)
        sys.exit(2)
    # A count holds no reader, so a run for the counts alone asks for none.
    doors = [] if counts_only else door_names(files)
    counts, readers = {}, []
    for path in sorted(files):
        for kind, n, fn in sites(path, files[path], variants, doors):
            if kind == 'reader':
                code = ' '.join(files[path].get(n, '').split('\t'))
                readers.append('\t'.join([path, str(n), fn[1], '1', fn[0], fn[1], code]))
                fn = ' '.join(fn)
            else:
                counts[(kind, path)] = counts.get((kind, path), 0) + 1
            if path == lines_for:
                print(f'LINES {kind} {path}:{n} {fn}')
    for (kind, path), n in sorted(counts.items(), key=lambda kv: (kv[0][1], kv[0][0])):
        print(f'COUNT {kind} {n} {path}')
    if counts_only:
        return
    if reader_sites is not None:
        with open(reader_sites, 'w', encoding='utf-8') as fh:
            fh.writelines(r + '\n' for r in readers)
    print(f'TOTAL {sum(counts.values())} sites counted; {len(readers)} reads of {len(doors)} doors')


if __name__ == '__main__':
    main()
