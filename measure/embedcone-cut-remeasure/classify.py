import re, sys, collections

log = sys.argv[1]
test = '?'
last = None  # (refusal r string, class)
census = collections.Counter()
census_by_test = collections.Counter()
suite = collections.Counter()
suite_by_test = collections.Counter()
census_all_vertex = 0


def klass(line):
    if 'shared: Vertex' not in line.split('::')[0]:
        return 'not-vertex'
    note = line
    both = 'BOTHSTUCK' in note
    if 'both:cone:no-curve' in note and both:
        return 'cone-wall two arcs (focalsection, unread)'
    if 'both:cyl:two-conics' in note and both:
        return 'cylinder-wall two arcs (one_conic false)'
    if both:
        m = re.search(r'x=FaceKey\([^)]*\):(\w+):.*? y=FaceKey\([^)]*\):(\w+):', note)
        kinds = m.groups() if m else ('?', '?')
        return 'other both-stuck %s/%s' % kinds
    return 'other'


for line in open(log, errors='replace'):
    m = re.match(r'test (\S+) \.\.\.', line)
    if m:
        test = m.group(1)
    if line.startswith('TMPREFUSE'):
        if last is not None:
            suite[last[1]] += 1
            suite_by_test[(test, last[1])] += 1
        r = re.search(r'r=(Uncertified \{[^}]*\})', line)
        last = (r.group(1) if r else '', klass(line))
    elif line.startswith('TMPGATE'):
        t = re.search(r'test=(\S+)', line).group(1)
        if 'shared: Vertex' in line and 'Refused(Uncertified' in line:
            census_all_vertex += 1
            v = re.search(r'verdict=Refused\((Uncertified \{[^}]*\})', line).group(1)
            if last is not None and last[0] == v:
                census[(last[1], "Interval" if " Interval " in line else "f64")] += 1
                census_by_test[(t, last[1])] += 1
            else:
                census['UNATTRIBUTED'] += 1
                census_by_test[(t, 'UNATTRIBUTED')] += 1
            last = None
        elif 'Refused' in line and last is not None:
            last = None
    elif line.startswith('TMPROW') or line.startswith('TMPEND'):
        pass
if last is not None:
    suite[last[1]] += 1
    suite_by_test[(test, last[1])] += 1

print('census vertex refusals', census_all_vertex)
for k, v in census.most_common():
    print('  census', v, k)
for (t, k), v in sorted(census_by_test.items()):
    print('    ', v, t, '|', k)
print('suite (door asks in tests, not the census door)')
for k, v in suite.most_common():
    print('  suite', v, k)
for (t, k), v in sorted(suite_by_test.items()):
    if 'not-vertex' not in k:
        print('    ', v, t, '|', k)
