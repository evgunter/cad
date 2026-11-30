import os,json,sys
known=('notched_rod','the_ring_and_the_interval_block')
for l in open(os.path.expanduser('~/.local/share/cad-work/verdict-read/mutants6.log')):
    if not (l.startswith('M') or l.startswith('none')): continue
    i=l.index('{'); d=json.loads(l[i:])
    if 'all' not in d: print(l[:i].strip(),'|',d); continue
    f=[x.split('::')[-1] for x in d['all'][0] if not any(k in x for k in known)]
    built=d['all'][1][0] if d['all'][1] else '?'
    e=[x.split('::')[-1] for x in d.get('editor',[[]])[0]]
    print(l[:i].strip(),'|',built,'|',len(f)+len(e),'|',', '.join(f+e))
