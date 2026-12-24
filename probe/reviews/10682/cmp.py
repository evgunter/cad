import glob,re,collections,sys
def load(d):
    o={}
    for f in glob.glob(d+'/*.txt'):
        for l in open(f):
            i=l.find('@')
            if i>=0:
                w=l[i+1:].split(None,2)
                k=w[0]+(w[1] if len(w)>1 and w[1] in('+1','-1') else ''); o[k]=' '.join(w[2:]) if k!=w[0] else ' '.join(w[1:])
    return o
a,b=load(sys.argv[1]),load(sys.argv[2]); common=sorted(set(a)&set(b))
v=lambda s:s.split()[0] if s else '?'
c=collections.Counter()
for k in common: c[(re.match('[a-z]+',k)[0],'head '+v(a[k]),'main '+v(b[k]),'same' if a[k]==b[k] else 'differs')]+=1
for k,n in sorted(c.items()): print(n,*k)
print('compared',len(common),'head-only',len(set(a)-set(b)),'main-only',len(set(b)-set(a)))
print('--- not RIGHT-same')
for k in common:
    if a[k]!=b[k]: print(k,'| H',a[k][:75],'| M',b[k][:75])
