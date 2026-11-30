import sys,glob,collections
reads=collections.Counter(); tests=collections.defaultdict(set); moved=collections.defaultdict(collections.Counter); lev=collections.Counter()
for f in glob.glob(sys.argv[1]+'/*.log'):
    for l in open(f):
        p=l.rstrip('\n').split('\t')
        if len(p)<7: continue
        site,sc,test,old,new,ov,nv=p
        k=(site,sc); reads[k]+=1; tests[k].add(test)
        if site!='import_root':
            try:
                o,n=float(old),float(new); lev[(site,sc,'new<old' if n<o else 'new>old' if n>o else 'equal')]+=1
            except: lev[(site,sc,'interval')]+=1
        else: lev[(site,sc,old)]+=1
        if ov!=nv: moved[(site,sc,ov+'->'+nv)][test]+=1
for k in sorted(reads): print('READS',k,reads[k],'tests',len(tests[k]))
for k in sorted(lev): print('LEVER',k,lev[k])
for k in sorted(moved): print('MOVED',k,sum(moved[k].values()),dict(moved[k]))
