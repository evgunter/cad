import itertools,glob,collections
from lib import ask
import uharfbuzz as hb
P="-=<>!|&:.*/~+#_^?w%$@;{}[]()\\"
def run(f,texts):
    c=collections.Counter()
    face=hb.Face(hb.Blob.from_file_path(f));font=hb.Font(face)
    ans=ask([(f,t) for t in texts],900)
    for t,a in zip(texts,ans):
        if 'err' in a:
            c[a['err'].split(' ')[0].split('(')[0]]+=1
            if 'Leaves' in a['err'] or 'Outline' in a['err']: print(f.split('/')[-1],repr(t),a['err'])
        else: c['ok']+=1
    print(f.split('/')[-1],c)
pairs=[''.join(p) for n in (2,3) for p in itertools.product("-=<>!|&:.*/~+#w",repeat=n)]
known="<!-- --> <--> <==> <=> <-> ==> --> <-- <== === !== =/= //// /// ||> <|> <|| |||> :: ::: := =:= .. ... ..< ..= ?. ?? ?: ## ### #### #{ #[ #( #_ #_( #: #! #= ^= ~- ~@ $> <$> <* <*> *** */ /* /** <~~ ~~> <~> ~~ |- -| |= ||= |] [| {| |} &&& && && %% ++ +++ ;; www </ </> /> _|_ __ <- -< >- >>- >>= <<= =<< -<< >=> >-> <=< <-< <-| <=| |=> |->  ===> <=== -----> <----- =====>".split()
for f in ['/usr/share/fonts/truetype/jetbrains-mono/JetBrainsMono-Regular.ttf','/usr/share/fonts/truetype/jetbrains-mono/JetBrainsMono-Thin.ttf','/usr/share/fonts/truetype/jetbrains-mono/JetBrainsMono-ExtraBold.ttf']:
    run(f,known+pairs[:225]+pairs[225::4])
run('/usr/share/fonts/opentype/inter/Inter-Regular.otf',known+pairs[:225])
