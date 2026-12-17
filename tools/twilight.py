"""Vesper Bell / 暮钟塔. Rebuild the 640 x 400 title plate with Python + Pillow.
Layers are painted back to front, always at 1:1. Coordinates are in game pixels.
"""
from pathlib import Path
from math import sin, cos, pi, hypot
from random import Random
import sys

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / '.work/sky'))
from PIL import Image, ImageDraw, ImageFilter

W,H = 640,400
im = Image.new('RGB',(W,H))
d = ImageDraw.Draw(im)
rng = Random(81024)
R,choose,U = rng.randint,rng.choice,rng.uniform


def rgb(c):
    return bytes.fromhex(c) if isinstance(c,str) else c


def mix(a,b,f):
    return tuple(round(v+(w-v)*f) for v,w in zip(rgb(a),rgb(b)))


def grad(stops,y):
    for (a,c),(b,e) in zip(stops,stops[1:]):
        if a<=y<=b: return mix(c,e,(y-a)/(b-a))
    return tuple(rgb(stops[-1][1]))


def color(c): return '#'+c if isinstance(c,str) else c

def dot(x,y,c): d.point((x,y),color(c))

def box(x,y,X,Y,c): d.rectangle((x,y,X,Y),color(c))

def line(c,*pts): d.line(pts,color(c))

def poly(c,*pts): d.polygon(pts,color(c))

def disk(x,y,r,c): d.ellipse((x-r,y-r,x+r,y+r),color(c))


def glow(x,y,rad,c,strength):
    for j in range(max(0,y-rad),min(H,y+rad+1)):
        for i in range(max(0,x-rad),min(W,x+rad+1)):
            a = 1-hypot(i-x,j-y)/rad
            if a>0: dot(i,j,mix(im.getpixel((i,j)),c,strength*a*a))


def sky():
    stops = [(0,'0d1637'),(60,'20295a'),(122,'46437c'),(181,'96588d'),
             (219,'dc788a'),(250,'ffbf77'),(285,'ffda9b'),(400,'735087')]
    for y in range(H):
        line(grad(stops,y),0,y,W,y)
    glow(351,253,219,'ffdb8e',.52)
    for _ in range(300):
        x,y=R(0,639),R(0,177)
        dot(x,y,mix(im.getpixel((x,y)),'fff1db',U(.16,.74)*(1-y/240)))
    # Pearl moon; slightly broken maria follow the lower limb.
    x,y,r=517,116,79
    glow(x,y,213,'ffbcaf',.78)
    glow(x,y,142,'ffeac8',.98)
    disk(x,y,r+1,'ffdbab')
    disk(x,y,r,'fff9d8')
    for _ in range(36):
        a=U(.02,3.85); l=U(.55,.92)*r
        cx,cy=int(x+cos(a)*l),int(y+sin(a)*l)
        for _ in range(14):
            u,v=cx+R(-9,9),cy+R(-6,6)
            s=R(1,6)
            if hypot(u-x,v-y)+s < r-2:
                disk(u,v,s,choose(['fff2cb','fff4cf','fff7d5']))
    glow(512,84,85,'ffffec',.91)


def cloud(x,y,w,h,base,rim):
    # A bank of flattened overlapping cumulus with a sunlit lower edge.
    heights=[0]*w
    for _ in range(w//6):
        center=R(0,w-1); scale=U(.25,1)*sin(pi*center/w)**.7
        a,b=round(scale*h),round(scale*h*1.65)+2
        for j in range(max(0,center-b),min(w,center+b+1)):
            heights[j]=max(heights[j],round(a*(1-((j-center)/b)**2)**.5))
    for i,z in enumerate(heights):
        if z<1: continue
        u=x+i; v=y+int(1.1*sin(i/11)+.5*sin(i/4))
        line(base,u,v-z,u,v)
        if (i//11)%4!=2: dot(u,v,rim)
    for _ in range(w//8):
        i=R(0,w-1); v=y+R(-2,4)
        line(choose([base,rim]),x+i,v,x+i+R(3,24),v)


def clouds():
    for args in [(88,126,216,24,'504579','95587e'),(273,115,95,5,'54497d','805780'),
                 (542,156,150,13,'b67596','eda3a5'),(570,143,79,5,'d28d9d','ffcfb8'),
                 (114,191,249,29,'784f82','da7895'),(286,202,138,10,'a6608d','ffc09d'),
                 (527,213,194,25,'9d5984','f9a188'),(20,232,312,26,'a15b83','ff9986'),
                 (261,245,130,6,'ee8881','ffd18c'),(551,247,112,9,'e48386','ffc686')]:
        cloud(*args)
    for _ in range(64):
        x,y=R(200,638),R(178,268)
        c=mix(im.getpixel((x,y)),'ffc78c',U(.17,.52))
        line(c,x,y,x+R(3,34),y)


def pine(x,y,h,c,lit=None):
    line(c,x,y-h,x,y)
    for i in range(2,h,2 if h>23 else 1):
        v=y-h+i
        for sign in [-1,1]:
            w=int(sign*U(.085,.21)*i)
            poly(c,x,v-i//7,x+w,v+abs(w)//2,x+w//3,v+abs(w)//3,x,v+2)
            if lit and R(0,8)==0 and sign==-1:
                line(lit,x+w,v+abs(w)//2,x+w*3//4,v+abs(w)//3)


def ridge(points,amp):
    result=[]
    for (x,y),(X,Y) in zip(points,points[1:]):
        for u in range(x,X):
            j=amp*(sin(u*.14)+.45*sin(.56*u)+.19*sin(1.29*u))
            result.append(round(y+(Y-y)*(u-x)/(X-x)+j+U(-1,1)))
    return result


def landscape():
    mountain=[[(0,205),(155,224),(215,213),(291,258),(323,239),(359,264),(407,235),(535,274),(617,220),(640,238)],
              [(0,201),(166,247),(208,235),(278,272),(306,253),(356,284),(477,241),(534,268),(605,247),(640,222)],
              [(0,222),(120,270),(225,256),(319,306),(441,278),(541,305),(640,259)]]
    for k,pts in enumerate(mountain):
        c=['ae6385','704f81','454071'][k]; lit=['e58a88','a1648a','865584'][k]
        profile=ridge(pts,4-k)
        for x,y in enumerate(profile):
            line(c,x,y,x,H)
            if k==2: pine(x,y+2,R(2,10),c)
        for x,y in enumerate(profile):
            if x<632 and profile[x+6]>y+3:
                line(lit,x,y,x+R(0,4),y+R(0,6))
        for y in range(242,356):
            if y>263+k*18:
                strip=im.crop((0,y,W,y+1))
                im.paste(Image.blend(strip,Image.new('RGB',strip.size,'#ffac88'),min(.63,(y-263-k*18)*.012)),(0,y))
    # Layered village with crooked roofs and windows.
    for i,base in enumerate([304,318,337,361,384]):
        c=['79517a','583f6d','3c335e','29284b','1a203c'][i]
        roof=['634b79','483762','312c57','201f42','171931'][i]
        for x in range(6,665,4+i*2):
            y=round(base+sin(x/24+i)*5+R(-5,6)-abs(x-392)*.105)
            w=R(2+i,5+2*i); h=R(3,8+i*2)
            box(x-w,y,x+w,y+38,c)
            poly(roof,x-w-1,y,x,y-h,x+w+1,y)
            if R(1,11)==1:
                box(x-1,y-14,x+1,y,c); line(roof,x,y-22,x,y-14)
            for u in range(x-w+1,x+w,3):
                for v in range(y+2,y+13,4):
                    if R(0,3)==0: line(choose(['ffb169','ffe19e','dd7963']),u,v,u,v+i//3)
            if R(0,3)==0: pine(x,y+12,R(8,19+4*i),roof)
    # Leave the menu side quiet even without the engine's extra overlay.
    for i in range(145):
        x=R(185,330) if i%3 else R(571,636)
        y=R(291,339)-abs(x-392)//12
        glow(x,y,7,'ff973b',.46)
        line(choose(['ffd388','fff4a8','ff973c']),x,y,x+R(0,1),y)
    rng.seed(18455)
    for x in range(365):
        a=min(1,(364-x)/169)
        a=a*a*(3-2*a)
        for y in range(H):
            dot(x,y,mix(im.getpixel((x,y)),'0b1431',a*(.50+min(1,y/245)*.32)))


INK='10132c'; NIGHT='181b38'; STONE='29264a'; SLATE='41416c'; EDGE='74729c'
BRASS='a56a51'; GOLD='f4b866'; LIGHT='fff1ae'


def wall(l,t,r,b):
    box(l,t,r,b,INK)
    box(l+1,t,r-1,b,STONE)
    side=max(2,(r-l)//5)
    box(l+1,t,l+side,t+(b-t),NIGHT)
    box(r-side,t,r-1,b,'343158')
    for y in range(t,b-3,4):
        for x in range(l+1+R(0,4),r-4,6):
            if R(0,3)==0:
                c=choose([NIGHT,'34305a','232344','453354'])
                box(x,y,x+R(2,4),y+R(0,2),c)
    line('90607b',l,t,l,b); line('b58180',r,t,r,b)


def band(x,y,w):
    box(x-w,y,x+w,y+3,INK)
    line(SLATE,x-w,y+1,x+w,y+1)
    line('946582',x-w,y,x+w,y)
    line(GOLD,x+w-w//3,y,x+w,y)
    for u in range(x-w+2,x+w-1,5):
        line(NIGHT,u,y+2,u,y+5); dot(u,y+1,BRASS)


def arch(x,y,w,h,c):
    poly(c,x-w,y,x-w,y-h+w+1,x-w//2,y-h+2,x,y-h,
         x+w//2,y-h+2,x+w,y-h+w+1,x+w,y)


def window(x,y,w,h,lit=True):
    arch(x,y,w+2,h+4,SLATE)
    arch(x,y,w+1,h+2,INK)
    arch(x,y,w,h,'93464b' if lit else NIGHT)
    if lit:
        arch(x,y-1,w-1,h-3,GOLD)
        for j in range(w-1):
            line(choose([LIGHT,'ffcc79']),x-j,y-3,x-j,y-h+w+3)
        line('e18258',x-w+1,y-1,x+w-1,y-1)
    if w>=3:
        line(INK,x,y,x,y-h+5)
        line(INK,x-w,y-h+7,x+w,y-h+7)
        disk(x,y-h+4,2,INK); disk(x,y-h+4,1,LIGHT if lit else SLATE)
        if h>=24: line(NIGHT,x-w,y-8,x+w,y-8)
    line('665077',x-w-2,y+1,x+w+2,y+1)


def spire(x,top,y,w):
    # Each facet has its own light value and rows of interrupted tile courses.
    fin=min(12,max(5,w//2+1)); t=top+fin
    for j in range(t,y+1):
        a=(j-t)/(y-t)
        q=round((.60*a+.4*a**4)*w)
        line(INK,x-q,j,x+q,j)
        if q>=2:
            line('202147',x-q+1,j,x+q-1,j)
            line('393762',x+q//3,j,x+q-1,j)
            line('121833',x-q+1,j,x-q//3,j)
            if (y-j)%4==0 and q>4:
                for u in range(x-q+2,x+q-1,4):
                    line(choose([NIGHT,SLATE]),u,j,u+2,j)
            dot(x-q//3,j,'50517a'); dot(x+q//3,j,'7e6a88')
        dot(x+q,j,'c4887d' if j%7 else LIGHT)
        if q>3: dot(x-q,j,'785277')
    line(INK,x,top,x,t+2)
    disk(x,t-1,2 if w>12 else 1,INK)
    dot(x+1,t-2,GOLD); dot(x,top,LIGHT)
    if w>=12:
        line(INK,x-3,top+5,x+3,top+5); dot(x+3,top+5,GOLD)
    band(x,y,w+1)


def turret(x,top,y,w,b,levels):
    wall(x-w,y,x+w,b)
    for v,lit in levels:
        if w>=12:
            for dx in [-6,0,6]: window(x+dx,v,2,18,lit and dx!=-6)
        else: window(x,v,2,14,lit)
        band(x,v+3,w+1)
    spire(x,top,y,w+3)


def clock(x,y,r):
    def polar(i,rad):
        angle=i*pi/30
        return round(x+sin(angle)*rad),round(y-cos(angle)*rad)
    for size,c in [(r+5,INK),(r+4,'624257'),(r+3,GOLD),(r+2,NIGHT),(r,BRASS),
                   (r-1,'ffaf50'),(r-3,'ffe18d'),(r-7,'fff0ad')]:
        disk(x,y,size,c)
    for i in range(60):
        if i%5==0:
            u,v=polar(i,r+2); disk(u,v,1,GOLD)
            line('603344',*polar(i,r-3),*polar(i,r-7))
            line('874333',*polar(i+1,r-3),*polar(i+1,r-6))
        else: dot(*polar(i,r-3),BRASS)
    for i in range(0,60,5):
        line('f7bd69',*polar(i,r-9),*polar(i+5,r-9))
        line('ffd784',*polar(i,r-9),*polar(i+15,r-9))
    for i,length in [(50,r-12),(8,r-5)]:
        poly('45253a',*polar(i-3,8),*polar(i,length),*polar(i+3,8),*polar(i,-5))
        line('472039',*polar(i,-7),*polar(i,length))
    disk(x,y,3,'703446'); disk(x,y,1,GOLD)


def cathedral():
    # Back parapets, flying buttresses and a pair of smaller needle towers.
    turret(365,166,222,11,339,[(247,True),(280,False)])
    turret(546,137,211,14,343,[(237,True),(273,False)])
    turret(570,202,252,9,354,[(278,True)])
    for x,k in [(366,1),(546,-1)]:
        for v in [225,256]:
            poly(NIGHT,x,v+27,x+k*62,v-14,x+k*62,v+13,x+k*39,v+13,x+k*20,v+22,x,v+52)
            line('bc7980',x,v+27,x+k*62,v-14)
    wall(416,115,490,351)
    for x in [419,486]:
        wall(x-4,113,x+4,346)
        for y in [132,188,257,306]: band(x,y,6)
    for x in range(428,481,10):
        window(x,257,3,37,x not in (438,478))
        window(x,303,3,31,x in (438,458))
    for v in [118,200,206,261,307]: band(453,v,39)
    # Lantern and steep, tiered roof.
    spire(453,50,117,40)
    wall(444,59,462,80)
    for x in (448,453,458): window(x,76,1,13,x!=448)
    band(453,78,11)
    spire(453,8,58,13)
    for x in (430,476):
        window(x,114,2,12,True)
        spire(x,85,101,6)
    for r,c in [(35,INK),(33,SLATE),(31,NIGHT)]:
        poly(c,453-r,151,453,144-r,453+r,151)
    line('bc8383',417,149,453,108,489,149)
    line(GOLD,453,109,477,136)
    spire(453,87,111,5)
    for x in (423,483):
        for v in [136,193]:
            disk(x,v,3,INK); disk(x,v,1,BRASS)
    clock(453,163,29)
    turret(411,86,150,10,339,[(175,True),(214,False),(250,True)])
    turret(498,102,166,10,332,[(191,True),(233,False),(264,True)])
    # A chapel projects from the front of the nave.
    wall(365,285,537,352)
    for x in range(378,536,11): window(x,323,3,25,R(0,4)<2)
    poly(NIGHT,357,288,409,244,492,244,544,288)
    for j in range(247,289,4):
        line('302d57',410-(j-246),j,491+(j-246),j)
    band(450,287,90)
    turret(388,145,226,15,348,[(255,True),(288,False),(322,True)])
    turret(523,161,244,14,348,[(272,True),(308,True)])
    wall(420,278,486,361)
    poly(STONE,420,280,453,230,486,280)
    for dx,c in [(0,INK),(3,SLATE),(5,INK),(7,'a4666e')]:
        line(c,415+dx,283,453,223+dx,491-dx,283)
    spire(453,212,232,4)
    for rad,c in [(14,INK),(12,BRASS),(11,NIGHT)]: disk(453,271,rad,c)
    for i in range(8):
        a=pi*i/4
        u,v=453+round(cos(a)*7),271+round(sin(a)*7)
        disk(u,v,2,GOLD); dot(u,v,LIGHT)
    disk(453,271,3,'e37b4f'); disk(453,271,1,LIGHT)
    for x in (421,485): turret(x,238,278,5,341,[(304,False)])
    for x in (431,475): window(x,329,3,31,True)
    for w,c in [(14,INK),(12,SLATE),(10,INK),(8,'743a4e'),(6,'f68a4a'),(4,LIGHT)]:
        arch(453,340,w,36+w,c)
    line(INK,453,313,453,338)
    for x in [348,558]: turret(x,240,287,10,363,[(311,True)])



def ivy(x,y,length,lean=0):
    for branch in range(3):
        phase=U(0,5); u,v=x,y
        for j in range(R(length//2,length)):
            xx=round(x+lean*j/length+sin(j*.18+phase)*3+branch*2)
            yy=y+j
            line(INK,u,v,xx,yy)
            u,v=xx,yy
            if R(0,4)<=2:
                sign=choose([-1,1]); size=R(1,3)
                tx=xx+sign*size; ty=yy+size
                poly('112237',xx,yy,tx,yy,tx,ty+1,xx,ty-1)
                c=choose(['275059','296369','203949','35505a','2e4448'])
                line(c,xx,yy,tx,ty)
                if R(0,5)==0: dot(tx,yy,choose(['efac58','cf7046','99a072']))


def garden():
    for args in [(398,228,51,-3),(374,258,40),(417,177,44,9),(485,190,33,-7),
                 (493,237,46,-4),(534,246,59,-4),(512,275,24,2),(548,289,40),
                 (361,263,49),(417,280,41),(476,273,27,6),(384,287,42,-8),
                 (431,208,21),(489,119,28,-3),(509,306,26)]:
        ivy(*args)
    # Promontory with a fan of terraces below the chapel door.
    poly(INK,293,400,317,363,345,326,395,336,422,329,504,331,548,325,586,345,615,400)
    for _ in range(260):
        x=R(325,575); y=R(341,402); w=R(3,20); h=R(2,21)
        c=choose(['141932','171f38','242343','0e1329','0b1226'])
        poly(c,x,y,x+w,y-2,x+w-3,y+h,x-4,y+h+5)
        line('34304b',x,y,x+w,y-2)
    for j in range(19):
        y=335+j*2+j*j//10; w=10+j*2
        box(453-w,y,453+w,y+3+j//7,INK)
        line('53506a',453-w,y,453+w,y)
        line('332c51',453-w,y+1,453+w,y+1)
        t=max(1,9-j//2)
        line(mix('ffba69','53506a',j/19),453-t,y,453+t,y)
        for x in (451-w,455+w):
            box(x-1,y-3,x+1,y+3,NIGHT)
            line('816076',x-1,y-3,x+1,y-3)
    for x,y in [(434,344),(472,344),(419,373),(487,373)]:
        box(x-2,y-14,x+2,y,INK)
        box(x-1,y-13,x+1,y-8,GOLD)
        line(LIGHT,x,y-12,x,y-9)
        poly(INK,x-3,y-14,x,y-18,x+3,y-14)
        glow(x,y-11,15,'ff9637',.46)
    # Staggered trees define a V of negative space below the entrance.
    for base,h,c in [(353,46,'202748'),(373,73,'101930'),(404,76,'0b1125')]:
        for x in range(-5,651,6):
            u=abs(x-453)
            if u<30+(base-350)*.43: continue
            height=round(U(.4,1)*h*min(1,u/114))
            if 180<x<340 or 570<x<624: height//=3
            pine(x,base+R(-7,15),height,c)
    for x,y,h in [(2,391,199),(31,401,154),(52,412,117),(124,410,86),(187,417,60),
                  (303,410,56),(333,391,85),(373,401,88),(389,415,69),(553,408,102),
                  (606,404,83),(633,396,171),(649,412,203)]:
        pine(x,y,h,'090f22','252948')
    for _ in range(170):
        x=R(315,588); y=R(339,399)
        if abs(453-x)>(y-330)*.5+24:
            for _ in range(8):
                u,v=x+R(-6,6),y+R(-3,3)
                line(choose(['15243a','182841','161b37','25354a']),u,v,u+1,v-1)
    for x in range(W):
        line('090e20',x,399,x,round(394+sin(x*.034)*7-abs(x-450)*.034+U(-2,2)))


def light():
    # Bloom only on the luminous paint; the nearest-neighbor silhouettes stay crisp.
    mask=im.getchannel('R').point(lambda q:max(0,(q-175)*3))
    hold=im.copy()
    for radius,opacity in [(4,.31),(12,.22)]:
        light=mask.filter(ImageFilter.GaussianBlur(radius)).point(lambda q:q*opacity)
        im.paste('#ffae68',(0,0,W,H),light)
    for x,y,r in [(453,163,55),(453,324,33),(453,272,23),(389,247,23),
                  (526,263,18),(545,225,17),(453,69,14),(365,242,13),(498,189,13)]:
        glow(x,y,r,'ff9f44',.165 if y!=163 else .064)
    im.paste(hold,(0,0,W,H),hold.getchannel('G').point(lambda q:max(0,min(255,(q-155)*3))))
    # Restore the moon's near-white centre after the warm bloom.
    glow(536,94,52,'fffde6',.72)


def main():
    sky(); clouds(); landscape(); cathedral(); garden(); light()
    im.save(ROOT/'assets/twilight.png')


if __name__=='__main__':
    main()
