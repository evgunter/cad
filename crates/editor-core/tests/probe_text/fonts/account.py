# an account apart from the kernel: nonzero fill of each glyph, union of the glyphs
import sys,json
from fontTools.ttLib import TTFont
from fontTools.pens.recordingPen import DecomposingRecordingPen
from shapely import unary_union, LineString, Polygon, Point
from shapely.ops import polygonize
def fill(cs):
    ls=[]
    for c in cs:
        for a,b in zip(c,c[1:]+c[:1]):
            if a!=b: ls.append(LineString([a,b]))
    if not ls: return Polygon()
    keep=[]
    for f in polygonize(unary_union(ls)):
        p=f.representative_point(); x,y=p.x,p.y; w=0
        for c in cs:
            for (x0,y0),(x1,y1) in zip(c,c[1:]+c[:1]):
                if (y0<=y)!=(y1<=y):
                    X=x0+(y-y0)*(x1-x0)/(y1-y0)
                    if X>x: w+=1 if y1>y0 else -1
        if w: keep.append(f)
    return unary_union(keep)
def glyph(font,name):
    gs=font.getGlyphSet(); p=DecomposingRecordingPen(gs); gs[name].draw(p); cs=[]
    for op,a in p.value:
        if op=='moveTo': cs.append([a[0]])
        elif op=='lineTo': cs[-1].append(a[0])
    return fill(cs)
def parts(g): return 0 if g.is_empty else (1 if g.geom_type=='Polygon' else len(g.geoms))
if __name__=='__main__':
    for path,out in ((sys.argv[1],sys.argv[2]),):
        f=TTFont(path); cap=f['OS/2'].sCapHeight; r=[]
        for cp,n in sorted(f.getBestCmap().items()):
            g=glyph(f,n); holes=0 if g.is_empty else sum(len(q.interiors) for q in (g.geoms if g.geom_type!='Polygon' else [g]))
            r.append(f"{cp}\t{g.area/cap/cap!r}\t{parts(g)}\t{holes}\t{f['hmtx'][n][0]/cap!r}")
        open(out,'w').write('\n'.join(r)+'\n')
