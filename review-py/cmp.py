import re,sys
for f in sys.argv[1:]:
    t=open(f).read()
    L,R=[re.findall(r'\("(\w+)", (?:(\d+), )?(\d+)\)',re.search(rf'^ *{s}: (.*)$',t,re.M).group(1)) for s in('left','right')]
    print(f,'moved:',sorted(set((a[0],a[1],a[2]) for a in L)-set(R)), 'path_sweeps equal:', [x for x in L if x[0]=='path_sweeps']==[x for x in R if x[0]=='path_sweeps'])
