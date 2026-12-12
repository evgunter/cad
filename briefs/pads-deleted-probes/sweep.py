import re,sys,glob,os
# production lines only: strip #[cfg(test)] mod blocks heuristically (from "#[cfg(test)]" + "mod" to EOF if at file tail), skip *_rows.rs, tests dirs
pats = {
 'rel_factor': re.compile(r'1\.0\s*[+-]\s*\d+(\.\d+)?e-\d+|1\.0\s*[+-]\s*\d+(\.\d+)?\s*\*\s*(f64::EPSILON|geom_core::UNIT_ROUNDOFF|UNIT_ROUNDOFF)'),
 'next_updown': re.compile(r'\.next_(up|down)\(\)'),
 'tiny_literal': re.compile(r'(?<![\w.])\d+(\.\d+)?e-(9|1\d|2\d|3\d)\b'),
 'pow2_tiny': re.compile(r'powi\(\s*-\s*(3\d|4\d|5\d|6\d)\s*\)'),
 'max_floor': re.compile(r'\.max\(\s*(f64::MIN_POSITIVE|\d+(\.\d+)?e-\d+)'),
 'ulp_word': re.compile(r'\b(ULP|ulps?|HAIR|PAD|SLACK|FUZZ|TINY)\b\s*[:=]'),
}
roots = sys.argv[1:]
for root in roots:
    for path in sorted(glob.glob(root+'/**/*.rs', recursive=True)):
        if '/tests/' in path or path.endswith('_rows.rs') or '_fuzz' in path or '/rows' in path or 'oracle' in path or 'probes' in path: continue
        lines = open(path).read().split('\n')
        intest = False
        for i,l in enumerate(lines,1):
            if re.match(r'\s*#\[cfg\(test\)\]', l): intest = True  # heuristic: test module at tail
            if intest: continue
            code = l.split('//')[0]
            for name,p in pats.items():
                if p.search(code):
                    print(f'{name}\t{path}:{i}\t{code.strip()[:150]}')
