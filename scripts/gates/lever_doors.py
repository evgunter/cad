"""The lever doors that take a caller's number or point, counted per file and door.

Read by `lever-doors.sh`. Reads `gate_rust_code --skip-cfg-test
--statements`' `path:line:statement` records on stdin (production code,
one record per statement, so a call split over lines is one text) and
counts every REFERENCE to a held door outside that door's home: a call,
a fn pointer and a `use` of a free fn each spell the name once.

    lever_doors.py [--counts-only] [--lines PATH]

Each statement is NORMALISED before it is matched: the space about `::`
goes, a turbofish on one of the three types goes (`ExtentBall::<f64>::`),
and a qualified path to one is read as the type (`<ExtentBall<f64>>::`).

Prints, then `TOTAL n` (`--counts-only`: the COUNT lines alone, for the
base's tree):

    COUNT door n path             the references to one door in one file,
                                  held to the base's by `census_ratchet.py`
    ALIAS path:line               one of the three types, or a held free
                                  fn, renamed or aliased, which would take
                                  a door's references out of the count
    IMPL path:line                an impl block of one of the three types
                                  outside its home, whose `Self::door(…)`
                                  the count cannot see
    SITE path:line door           each counted reference in `--lines PATH`
                                  (`ALL` for every file)
"""
import re
import sys

CURVATURE_HOME = 'crates/geom-brep/src/curvature_arm.rs'
EXTENT_HOME = 'crates/geom-brep/src/extent.rs'
PARTING_HOME = 'crates/geom-brep/src/parting.rs'
LEVER_HOME = 'crates/geom-core/src/predicate.rs'

# door -> the one file that may reference it uncounted.
DOORS = {
    'curvature_radius': CURVATURE_HOME,
    'within_curvature': CURVATURE_HOME,
    'within_bend': PARTING_HOME,
    'ExtentBall::point': EXTENT_HOME,
    'ExtentBall::of_box': EXTENT_HOME,
    'ExtentBall::box_diagonal': EXTENT_HOME,
    'points_lever_from': EXTENT_HOME,
    'points_diameter': EXTENT_HOME,
    'of_cover_within': EXTENT_HOME,
    'Reach::of_face': EXTENT_HOME,
    'Reach::Measured': EXTENT_HOME,
    'Reach::Face': EXTENT_HOME,
    'lever_from_point_and_plane': EXTENT_HOME,
    'of_crossing_cylinders': EXTENT_HOME,
    'generator_lever': EXTENT_HOME,
    'hinge_lever': EXTENT_HOME,
    'turn_lever': EXTENT_HOME,
}
FREE = [d for d in DOORS if '::' not in d]
TYPE_NAMES = ('Lever', 'ExtentBall', 'Reach')
TYPES = '(?:' + '|'.join(TYPE_NAMES) + ')'
GENERICS = r'<(?:[^<>]|<[^<>]*>)*>'
word = re.compile(r'(?<![\w:])(?:\w+::)*(' + '|'.join(map(re.escape, DOORS)) + r')\b')
# A door's own declaration is not a reference to it.
declared = re.compile(r'\bfn\s+(\w+)')
turbofish = re.compile(r'\b(' + TYPES + r')::' + GENERICS + '::')
qualified = re.compile(r'<\s*(?:\w+::)*(' + TYPES + r')\s*(?:' + GENERICS + r')?\s*>::')
alias = re.compile(
    r'\b(?:' + TYPES + '|' + '|'.join(FREE) + r')\s+as\s+\w'
    r'|\btype\s+\w+[^=;]*=\s*(?:\w+::)*' + TYPES + r'\b'
)
# An impl block's header is a statement of its own, and starts it.
impl = re.compile(r'^\s*(?:unsafe\s+)?impl\b[^{;(]*\b' + TYPES + r'\s*<')
trait_impl = re.compile(r'^\s*(?:unsafe\s+)?impl\b[^{;(]*\bfor\s+(?:\w+::)*(?:Lever|ExtentBall)\s*<')


# What every reference, impl and alias below spells, the type a held door
# is on or the door itself: a line with none of these is none of them.
SPELLED = re.compile('|'.join({*TYPE_NAMES, *(door.split('::')[0] for door in DOORS)}))


def normalised(code):
    code = re.sub(r'\s*::\s*', '::', code)
    return qualified.sub(r'\1::', turbofish.sub(r'\1::', code))


def option(name):
    return sys.argv[sys.argv.index(name) + 1] if name in sys.argv else None


out = []
counts_only = '--counts-only' in sys.argv
lines_for = option('--lines')
counts = {}
for rec in sys.stdin:
    path, ln, code = rec.rstrip('\n').split(':', 2)
    if not SPELLED.search(code):
        continue
    code = normalised(code)
    own = set(declared.findall(code))
    for m in word.finditer(code):
        door = m.group(1)
        if DOORS[door] == path or door.split('::')[-1] in own:
            continue
        counts[(door, path)] = counts.get((door, path), 0) + 1
        if lines_for in (path, 'ALL'):
            out.append(f'SITE {path}:{ln} {door}')
    if path.startswith('crates/geom-core/src/') and path != LEVER_HOME:
        if impl.search(code) and 'Lever' in code:
            out.append(f'IMPL {path}:{ln}')
    if path.startswith('crates/geom-brep/src/') and path != EXTENT_HOME:
        if impl.search(code) and re.search(r'\b(ExtentBall|Reach)\s*<', code):
            out.append(f'IMPL {path}:{ln}')
    if path not in (EXTENT_HOME, LEVER_HOME):
        if trait_impl.search(code):
            out.append(f'IMPL {path}:{ln}')
        if alias.search(code):
            out.append(f'ALIAS {path}:{ln}')

out += [f'COUNT {door} {n} {path}' for (door, path), n in sorted(counts.items(), key=lambda kv: (kv[0][1], kv[0][0]))]
if counts_only:
    out = [line for line in out if line.startswith('COUNT ')]
print('\n'.join([*out, f'TOTAL {sum(counts.values())}']))
