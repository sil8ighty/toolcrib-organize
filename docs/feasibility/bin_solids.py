import sys,time,os,collections,math
FC=sys.argv[1]; OUT=sys.argv[2]
sys.path[:0]=[FC]
import FreeCAD,Part
V=FreeCAD.Vector
def T(label,f):
    t=time.perf_counter(); r=f(); print(f"{label:46s}{(time.perf_counter()-t)*1000:9.1f} ms"); return r
def rr(w,d,r,z,cx=0,cy=0):
    # rounded-rectangle wire, true arcs
    x0,x1,y0,y1=cx-w/2,cx+w/2,cy-d/2,cy+d/2; k=r*(1-math.sqrt(.5)); e=[]
    def L(a,b): e.append(Part.LineSegment(V(*a,z),V(*b,z)).toShape())
    def A(a,m,b): e.append(Part.Arc(V(*a,z),V(*m,z),V(*b,z)).toShape())
    L((x0+r,y0),(x1-r,y0)); A((x1-r,y0),(x1-k,y0+k),(x1,y0+r)); L((x1,y0+r),(x1,y1-r)); A((x1,y1-r),(x1-k,y1-k),(x1-r,y1))
    L((x1-r,y1),(x0+r,y1)); A((x0+r,y1),(x0+k,y1-k),(x0,y1-r)); L((x0,y1-r),(x0,y0+r)); A((x0,y0+r),(x0+k,y0+k),(x0+r,y0))
    return Part.Wire(e)
def prism(w,d,r,z,h,cx=0,cy=0): return Part.Face(rr(w,d,r,z,cx,cy)).extrude(V(0,0,h))
def loft(a,b): return Part.makeLoft([a,b],True,True)
def foot(cx,cy,mag=True):
    # 0.8 chamfer / 1.8 straight / 2.15 chamfer, 41.5 top, r 3.75
    a=loft(rr(35.6,35.6,.8,0,cx,cy),rr(37.2,37.2,1.6,.8,cx,cy)); b=prism(37.2,37.2,1.6,.8,1.8,cx,cy); c=loft(rr(37.2,37.2,1.6,2.6,cx,cy),rr(41.5,41.5,3.75,4.75,cx,cy))
    s=a.fuse([b,c]).removeSplitter()
    if mag:
        s=s.cut([Part.makeCylinder(3.25,2.4,V(cx+i*13,cy+j*13,0)) for i in(-1,1) for j in(-1,1)])
    return s
def build(nx,ny,u,cx_,cy_,scoop=True):
    W,D=nx*42-.5,ny*42-.5; H=u*7
    ctr=[((i-(nx-1)/2)*42,(j-(ny-1)/2)*42) for i in range(nx) for j in range(ny)]
    f0=foot(0,0); feet=[]
    for c in ctr:
        f=f0.copy(); f.translate(V(c[0],c[1],0)); feet.append(f)
    body=prism(W,D,3.75,4.75,H-4.75+4.4)
    # stacking lip: inverse profile
    lip=loft(rr(W-2*2.6,D-2*2.6,1.15,H),rr(W-2*1.9,D-2*1.9,1.85,H+.7)).fuse([prism(W-2*1.9,D-2*1.9,1.85,H+.7,1.8),loft(rr(W-2*1.9,D-2*1.9,1.85,H+2.5),rr(W-.0001,D-.0001,3.75,H+4.4))])
    t=1.2; iw=(W-2*t-(cx_-1)*t)/cx_; idp=(D-2*t-(cy_-1)*t)/cy_; tools=[]
    for i in range(cx_):
        for j in range(cy_):
            x=-W/2+t+iw/2+i*(iw+t); y=-D/2+t+idp/2+j*(idp+t)
            p=prism(iw,idp,2.5,7,H-7+.01,x,y)
            be=[e for e in p.Edges if all(abs(v.Z-7)<1e-6 for v in e.Vertexes) and abs(e.BoundBox.ZMax-7)<1e-3]
            tools.append(p.makeFillet(2.0,be))
    return feet,body,lip,tools
def assemble(feet,body,lip,tools):
    s=body.fuse(feet); s=s.cut([lip]+tools); return s.removeSplitter()
def report(s,name):
    c=collections.Counter(type(f.Surface).__name__ for f in s.Faces)
    print(f"  valid={s.isValid()} solids={len(s.Solids)} closed={all(x.isClosed() for x in s.Shells)} faces={len(s.Faces)} vol={s.Volume/1000:.2f} cm3 {dict(c)}")
    p=os.path.join(OUT,name+'.step'); T('  STEP write',lambda:s.exportStep(p)); r=T('  STEP read back',lambda:Part.read(p))
    print(f"  size={os.path.getsize(p)/1024:.0f} KB  reread valid={r.isValid()} solids={len(r.Solids)} dVol={abs(r.Volume-s.Volume)/s.Volume:.1e}")
    v,t=T('  tessellate 0.05 mm',lambda:s.tessellate(.05))
    ed=collections.Counter()
    for a in t:
        for i in range(3): ed[tuple(sorted((a[i],a[(i+1)%3])))]+=1
    print(f"  tris={len(t)} non-manifold/open edges={sum(1 for n in ed.values() if n!=2)}")
print('OCCT',Part.OCC_VERSION)
for a in [(1,1,3,1,1),(2,1,6,2,1),(3,2,6,3,2),(5,4,6,5,4)]:
    print('bin %dx%dx%d compartments %dx%d'%a); q=T('  sub-solids',lambda:build(*a)); s=T('  booleans + clean',lambda:assemble(*q)); report(s,'bin_%d%d%d'%a[:3])
def plate(nx,ny):
    b=Part.makeBox(nx*42,ny*42,4.65,V(-21,-21,0))
    cell=loft(rr(42-2*2.85,42-2*2.85,1.15,0),rr(42-2*2.15,42-2*2.15,1.85,.7)).fuse([prism(37.7,37.7,1.85,.7,1.8),loft(rr(37.7,37.7,1.85,2.5),rr(41.9999,41.9999,4,4.65))]).removeSplitter()
    cs=[]
    for i in range(nx):
        for j in range(ny): c=cell.copy(); c.translate(V(i*42,j*42,0)); cs.append(c)
    return b.cut(cs)
print('baseplate 6x6'); report(T('  cut 36 cells',lambda:plate(6,6)),'plate66')
