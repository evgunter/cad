import re,collections
T='/root/.local/share/cad-work/boxfinish-m4/tr22/'
arms=['today','form','affine','affinv','fixed']; W=['0.05','0.1','0.25','0.45']
D={}; stops=collections.defaultdict(dict)
for a in arms:
    key=None
    for l in open(T+'c-%s.tab'%a):
        l=l.rstrip('\n')
        if l.startswith('-- '): key=l[3:]; continue
        if key and "'sym'" in key and (l.startswith('  aim') or l.startswith('  reader')):
            name=l[2:24].strip(); cells=[c.strip() for c in l[24:].split(' | ')]
            D.setdefault((key,name),{})[a]=cells
bad=0
print('%-22s %-18s | %s'%('body','aim',' | '.join('%-22s'%a for a in arms)))
for (key,name),v in D.items():
    row=[]
    for a in arms:
        cells=v.get(a,[])
        if any('IN!!' in c for c in cells): bad+=1
        out=[w for w,c in zip(W,cells) if c=='OUT']
        widest=out[-1] if out else '-'
        gaps=[w for w,c in zip(W,cells) if c!='OUT' and out and float(w)<float(out[-1])]
        nxt=next((c for w,c in zip(W,cells) if c!='OUT'),'')
        row.append(('%s%s %s'%(widest,'(gap %s)'%','.join(gaps) if gaps else '',re.sub(r'\[.*','',nxt)[:14])).ljust(22))
    print('%-22s %-18s | %s'%(key[2:key.index("'",2)],name,' | '.join(row)))
print('readings of In over a box, any arm:',bad)
for a in arms:
    n=tot=0
    for f in ('topo','slab'):
        for l in open(T+'c-%s-%s.out'%(a,f),errors='replace'):
            if l.startswith('M14 ') and ' member ' in l:
                tot+=1
                if 'Side(In)' in l or 'Ok(Side(Out))' not in l: n+=1
    print(a,'members read',tot,'not Out',n)
