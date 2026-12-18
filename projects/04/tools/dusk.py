"""Evening run. The left valley is under the shadow of a viaduct."""
from random import Random
from pixels import *

rand=Random(47)
r=rand.randint
navy,indigo,slate,rose,salmon,amber,cream='161932 29274c 474470 ac5370 fb8265 ffad68 fff3c9'.split()


def sky():
    stops=[(0,'202051'),(57,'514283'),(103,'a1518e'),(148,'eb7290'),(189,'ffa577'),(224,'ffdc91')]
    for (y,c),(u,d) in zip(stops,stops[1:]):
        for j in range(y,u): rect(mix(c,d,((j-y)//3*3)/(u-y)),0,j,639,j)
    for _ in range(185):
        x,y=r(0,639),r(0,126)
        star(rand.choice([P,W,B]),x,y,3 if r(0,12)==0 else 1)
    for size,c in [(50,'985787'),(44,'bf678b'),(37,'ea8b8c'),(33,'ffd298'),(31,cream)]:
        oval(c,392,84,size)
    for x,y,s,c in [(210,71,65,'874d8a'),(311,102,42,'d36595'),(594,59,97,'594084'),(227,166,120,'e97183'),(429,146,35,'fe8b87'),(599,143,60,'dd6482'),(385,193,20,'ffae78')]:
        for a in range(17):
            u=x+r(-s,s);v=y-r(0,s//4)
            oval(c,u,v,r(6,s//2),r(2,4+s//8));rect(c,u-5,v,u+7,y)
        rect(c,x-s-12,y-5,x+s+28,y)
        for a in range(6):
            u=x+r(-s,s);v=y+r(0,8);rect('ffb485' if y>110 else 'fd8b9d',u,v,u+r(4,s//2+8),v+r(0,1))
    for x,y in [(325,52),(451,106),(576,33),(353,128),(288,25)]: star(W,x,y,4)
    for x,y in [(417,154),(432,158),(447,145),(343,136),(331,131)]:
        line(slate,x-5,y-2,x,y+1,x+3,y-2)


def city():
    for layer,c in enumerate(['d87481','a45276','754571','4a3863','302952']):
        floor=187+layer*30
        for x in range(0,640,2):
            top=floor+int(17*sin(x/38+layer*2)+21*sin(x/91+layer)+7*sin(x/11)+r(-3,3))
            rect(c,x,top,x+1,399)
        for _ in range(72):
            x=r(15,640);y=floor+int(20*sin(x/38+layer*2))+r(-9,48);w=r(5,10+layer*4)
            rect(c,x,y,x+w,399)
            if r(0,2):
                poly(c,x-2,y,x+w//2,y-r(4,w),x+w+3,y)
                rect(c,x+1,y-r(2,17),x+2,y)
            if layer>0:
                for a in range(x+3,x+w-1,5):
                    for b in range(y+3,y+49,7):
                        if r(0,3)==0: rect(rand.choice([salmon,amber,Y]),a,b,a+1,b+r(1,3))
    # Arched railway
    for x in range(200,640,50):
        poly(indigo,x,272,x+50,272,x+50,370,x+44,370,x+44,298,x+39,288,x+31,283,x+19,283,x+11,288,x+6,298,x+6,370,x,370)
    rect(rose,200,271,639,273);rect(indigo,200,268,639,270)
    for x in range(240,640,20):
        rect(indigo,x,259,x+1,268);oval(amber,x,258,2);oval(W,x,258,1)


def window(x,y,w,h):
    oval(navy,x,y,w+2);rect(navy,x-w-2,y,x+w+2,y+h+2)
    oval(amber,x,y,w);rect(salmon,x-w,y,x+w,y+h);rect(G,x-w,y,x+w,y+h-4)
    rect(cream,x-w+1,y,x-1,y+h-6);rect(I,x,y-w,x+1,y+h);rect(I,x-w,y+4,x+w,y+5)
    rect('648999',x-w-3,y+h+3,x+w+3,y+h+4)


def tower():
    offset(520,0)
    rect(navy,-39,131,45,337);rect('305774',-37,131,15,329);rect(indigo,16,133,41,323)
    for x in range(-32,38,12):
        for y in (216,254,292): window(x,y,3,18)
    for x in (-39,-19,12,37):
        rect(navy,x,140,x+5,306);rect(T,x+1,144,x+3,309);rect(M,x,142,x,301)
    rect(navy,-36,103,39,194);rect(T,-34,110,20,182);rect(slate,21,115,36,182)
    for x in [25,32]: window(x,132,2,30)
    for y in [109,179,191,246]:
        rect(navy,-46,y,47,y+7);rect(M,-46,y,23,y+1);rect('4d677f',24,y,47,y+1)
        rect(C,-41,y+4,40,y+4)
        for x in range(-40,44,8): rect(indigo,x,y+5,x+3,y+10)
    # Roof, dormer and signal mast
    poly(navy,-47,108,-28,88,1,31,28,86,47,108)
    poly('327582',-44,106,-23,85,1,34,12,88,21,106)
    for a in range(-39,43,9): line(T if a<21 else indigo,1,40,a,106,n=2)
    line(N,-43,105,-24,84,1,35);line(M,-37,97,17,97)
    poly(navy,-21,98,-17,80,-8,70,1,80,5,98)
    line(amber,-20,83,-8,70,1,81);window(-8,84,4,9)
    rect(navy,0,9,2,49);oval(C,1,39,5);oval(G,0,37,3)
    poly(R,2,11,16,13,30,9,25,17,31,20,21,25,2,22);line(salmon,2,11,16,13,29,9)
    star(Y,1,9,5);star(W,1,9,3)
    # Backlit clock dial
    offset(512,146)
    for size,c in [(33,navy),(31,C),(29,Y),(28,I),(25,salmon),(23,G),(21,cream)]: oval(c,0,0,size)
    for i in range(12):
        a=i*pi/6;u,v=cos(a),sin(a)
        line(H,round(u*18),round(v*18),round(u*22),round(v*22),n=2)
    line(I,-12,-8,0,0,9,-15,n=3);oval(C,0,0,3);oval(Y,0,0,1)
    offset()
    # Foreground sorting hall
    rect(navy,459,303,639,399);rect(T,466,311,639,395)
    for x in range(481,640,30): window(x,345,9,34)
    for y in [319,390]:
        rect(navy,450,y,639,y+7);rect(M,450,y,639,y+1)
    poly(navy,438,318,472,277,640,277,640,318)
    for x in range(474,690,9): line(T,x,280,x-29,314,n=6)
    line(M,443,314,473,277,639,277,n=2)
    poly(indigo,482,322,530,278,580,322,573,323,572,399,492,399,492,323)
    line(M,482,322,530,278,580,322,n=4);line(N,482,318,530,276,580,318)
    rect(C,512,307,548,329);rect(cream,514,309,546,327);line(C,514,309,530,321,546,309,n=2);oval(R,530,321,4)
    window(530,355,14,42)


def cables():
    for k in [0,7]:
        for x in range(480):
            y=int(211+k-.0012*(x-263)**2)
            rect(indigo,x,y,x,y+1)
    for x in range(392,421):
        y=int(211-.0012*(x-263)**2);rect(navy,x,y-2,x,y+5)
    line(navy,406,192,406,207,n=4)
    rect(indigo,386,206,427,236);rect(T,388,208,425,232)
    rect(navy,383,205,429,208);rect(amber,384,205,425,205)
    for x in range(390,425,9):
        rect(G,x,211,x+5,221);rect(cream,x,211,x+4,218)
    rect(navy,386,224,426,225);rect(M,386,230,426,231);oval(Y,387,227,2)
    for x in range(560,640):
        y=int(202-.005*(x-542)**2);rect(navy,x,y,x,y+2)
    for x in (254,620):
        rect(navy,x,143,x+6,356)
        for y in (145,164,215):rect(navy,x-18,y,x+22,y+4)


def courier():
    offset(350,239)
    for x in [0,21]:
        rect(K,x,84,x+14,113);rect(slate,x,88,x+9,102);rect(I,x,104,x+11,110)
        rect(K,x,110,x+18,114);rect(C,x,102,x+12,104)
    poly(K,-9,50,28,47,41,91,17,97,-13,91)
    poly(C,-8,52,29,49,39,88,17,94,-11,89);poly(G,19,51,30,49,39,87,28,90)
    oval(K,35,70,10,15);oval(G,35,68,8,12);oval(Y,37,66,6,10);oval(W,38,62,4,6)
    rect(I,31,77,42,80)
    # Leather satchel
    line(H,25,50,-5,81,n=8);line(amber,25,49,-5,80,n=2)
    rect(K,-18,58,15,88);rect('853941',-16,60,13,86);rect(C,-16,60,13,71)
    rect(amber,-15,60,13,61);rect(I,-2,68,4,79);rect(Y,-1,70,3,74)
    # Windblown scarf
    poly(H,23,45,-12,39,-42,47,-60,45,-87,34,-79,44,-91,47,-61,56,-41,61,-10,50,2,56,28,55)
    poly(F,18,45,-11,39,-42,47,-60,45,-83,35,-62,50,-42,54,-11,46,7,52)
    line(A,-76,39,-59,45,-42,47,-13,40,n=2)
    oval(I,12,31,26,18);oval('673344',9,30,21,16);oval('f5ab77',32,31,10,13)
    oval(cream,36,31,7,9);rect(I,38,27,40,33);rect(A,35,35,38,37)
    oval(R,14,48,23,7);line(F,-7,45,13,48,35,44,n=4)
    # Uniform cap
    oval(K,12,14,32,17);oval(C,12,13,30,16);oval(G,14,11,29,14);oval(Y,19,9,23,12)
    oval(cream,24,8,17,10);rect(I,-15,21,46,26);rect(C,-14,20,43,21)
    poly(K,33,24,55,20,53,24,40,28);line(G,39,22,54,20,n=2)
    oval(I,31,15,9);oval(C,31,15,8);oval(G,31,14,7);star(W,31,14,6)
    oval(amber,4,23,2);line(H,3,26,4,37,11,41,n=2)
    offset()


def cover():
    rand.seed(47)
    img=start(640,400,navy)
    sky();city();tower();cables()
    for x in range(0,640,58):
        rect(K,x,324,x+4,375);rect(slate,x,324,x+1,358)
    rect(K,0,324,639,327);rect(C,0,324,639,324)
    courier()
    # Iron gas lamps and the warm pools on the platform
    for x in (282,595):
        rect(K,x-3,294,x+3,354);rect(slate,x-2,308,x-1,351)
        rect(K,x-6,348,x+6,353);rect(C,x-5,345,x+5,347)
        poly(K,x-9,279,x+9,279,x+6,303,x-6,303)
        poly(amber,x-7,280,x+7,280,x+4,300,x-4,300)
        rect(cream,x-3,281,x+3,297);rect(C,x-6,303,x+6,304)
        poly(navy,x-12,279,x,270,x+12,279);oval(K,x,269,2)
        line(G,x-11,279,x+11,279)
        for j in range(265,316):
            for i in range(x-25,x+26):
                t=max(0,1-((j-290)**2+(i-x)**2)**.5/25)
                img[j][i]=mix(img[j][i],Y,round(t*t*12)/24)
    rect(navy,0,354,639,399);rect(slate,0,354,639,357);rect(C,0,354,639,355)
    for x in range(-55,640,63):
        poly(I,x,358,x+59,358,x+47,385,x-12,385);line(slate,x,358,x+57,358,n=2)
        line(K,x-9,385,x+48,385,n=3)
    for x in range(265,640,44):
        y=r(366,378);rect(slate,x,y,x+15,y+1)
    for y,row in enumerate(img):
        for x in range(340):
            t=max(0,min(1,(x-205)/138));row[x]=mix('0f1028',row[x],.095+.905*t*t*(3-2*t))
    save('cover.png')
