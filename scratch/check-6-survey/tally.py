import sys,glob,re,collections
S='/tmp/claude-0/s/401282159767/scratchpad/survey/'
crates=sys.argv[1:]
faces=collections.defaultdict(set); tests=collections.defaultdict(set); ex=collections.defaultdict(collections.Counter)
kinds=collections.defaultdict(set)
for c in crates:
    for f in glob.glob(S+c+'/*.tsv'):
        for l in open(f,errors='replace'):
            p=l.rstrip('\n').split('\t')
            if len(p)<7: continue
            test,sc,kind,edges,key,cause,verdict=p[0],p[1],p[2],p[3],p[4],p[5],'\t'.join(p[6:])
            sound='SOUND' if verdict=='SOUND' else 'refused'
            sc='Interval' if 'Interval' in sc and 'Dual' not in sc and 'Sym' not in sc else ('f64' if sc=='f64' else 'other')
            kinds[(kind,sound)].add((key,))
            if cause.startswith('read'): continue
            cause=re.sub(r'-?\d+\.\d+(e-?\d+)?|\d+e-?\d+','#',cause)
            k=(kind,sound,cause[:210])
            faces[k].add(key); tests[k].add((c,test)); ex[k][(edges,sc)]+=1
print('analytic faces seen (distinct):',{f'{a}/{b}':len(v) for (a,b),v in sorted(kinds.items())})
for k in sorted(faces,key=lambda k:(k[1]!='SOUND',k[0],-len(faces[k]))):
    if k[1]!='SOUND' and '--all' not in sys.argv: pass
    print(f'{k[1]:8}{k[0]:9} faces {len(faces[k]):5} tests {len(tests[k]):4} | {k[2]} | {ex[k].most_common(3)} | {sorted(tests[k])[:2]}')
