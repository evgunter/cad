"""Names the files of a run whose tests were not named, by those of a run
that asked the same: rename.py <named run> <unnamed run>

A file is named only where the whole row of its questions agrees (search,
scalar, cap, steps, ending), and files are taken in the order they were run.
"""
import sys, os, re, difflib, hashlib
def files(d): return sorted((os.path.join(d, f) for f in os.listdir(d)), key=lambda f: int(re.search(r'-(\d+)\.tsv', f)[1]))
def sign(f):
    h, n, seq = hashlib.sha256(), 0, []
    for l in open(f, errors='replace'):
        p = l.split('\t')
        if p[0] == 'Q': h.update('\t'.join(p[4:9]).encode()); n += 1; seq.append(p[1])
    return h.hexdigest(), n, hashlib.sha256(' '.join(seq).encode()).hexdigest()
A, B = files(sys.argv[1]), files(sys.argv[2])
a, b = [sign(f) for f in A], [sign(f) for f in B]
done = asked = seqs = 0
for i, j, n in difflib.SequenceMatcher(None, [x[:2] for x in a], [x[:2] for x in b], autojunk=False).get_matching_blocks():
    for k in range(n):
        head = open(A[i + k]).readline()
        text = open(B[j + k], errors='replace').read().split('\n', 1)
        assert text[0].startswith('T\t')
        open(B[j + k], 'w').write(head + text[1])
        done += 1; asked += a[i + k][1]; seqs += a[i + k][2] == b[j + k][2]
print(f'{done} named of {len(A)} named and {len(B)} unnamed files, {asked} of {sum(x[1] for x in a)} questions; the questions\' own numbers agree in {seqs}; signatures that two files share with questions in them: {len([x for x in a if x[1]]) - len({x[:2] for x in a if x[1]})}')
