"""The Dusk Bell Tower | 30 hand-pixeled actors, two idle poses each.
Run `python tools/cast.py` (stdlib only); --preview also makes enlarged contact sheets.
Glyphs 1..5 select the local ramp, 6..9/@ a second ramp. Other glyphs
use the global swatches below. Dots leave lower layers untouched.
"""
from pathlib import Path
from struct import pack
import zlib, sys
ROOT = Path(__file__).resolve().parents[1]
ramps = {
    'gold':'8c4239 ce773a f5ac3f ffdc65 fff5b1',
    'red':'631736 ab1a3e ed2843 ff6147 ffb576',
    'pink':'823c79 ca5a99 f48ab8 ffbed5 fff1ec',
    'hair':'9c5144 de8a43 ffc351 ffe682 fffbc1',
    'lav':'643b87 995ca6 d599d7 ffc5e4 fff1ef',
    'skin':'934153 d36c61 fca47d ffd3a1 fff0ce',
    'steel':'302e56 4f578a 7998bc b3d9ec f4ffff',
    'ice':'264786 387bc7 5cbded 92f2ff e5ffff',
    'blue':'242151 383477 4259b8 558dee 82d9ff',
    'violet':'322054 552c8b 8946d2 c37cff f4bcff',
    'jade':'144557 067676 11bc96 58f4b3 daffbf',
    'teal':'18315e 216392 16aec1 50efd8 cdffee',
    'flame':'a1203a ef3724 ff7822 ffd13c ffffac',
    'shell':'802944 c43d3b fd5a32 ff9d53 ffe58c',
    'ivory':'64435e a4777d d8b699 ffeed1 fffffa',
    'plum':'26173e 432157 693074 af459a fe8eca',
    'onyx':'191634 2b2652 493e75 7567ae a696dc',
    'sea':'163366 2359a8 358cdb 45dadd c3ffff',
}
ramps={k:v.split() for k,v in ramps.items()}
sw={'#':'140f27','!':'fffefa',':':'3c2035','?':'ff637c'}
for keys,name in [('abcde','gold'),('fghij','skin'),('klmno','steel'),('pqrst','red'),('uvwxy','violet'),('ABCDE','jade'),('FGHIJ','ice'),('KLMNO','pink'),('PQRST','teal'),('UVWXY','onyx')]:
    sw.update(zip(keys,ramps[name]))

def put(x,y,pixels,r='steel',s='gold',*,mirror=False,edge='#',flip=False):
    pal={**sw,**dict(zip('123456789@',ramps[r]+ramps[s]))}
    rows=pixels.strip().split()
    points={}
    for j,row in enumerate(rows):
        if flip: row=row[::-1]
        for i,c in enumerate(row):
            if c=='.':continue
            points[x+i,y+j]=pal[c]
            if mirror: points[31-x-i,y+j]=pal[c]
    if edge:
        for i,j in points:
            for dx,dy in ((-1,0),(0,-1),(0,1),(1,0)):
                if (i+dx,j+dy) not in points:canvas[i+dx,j+dy]=pal[edge]
    canvas.update(points)

def sym(x,y,pixels,*args,**kwargs):put(x,y,pixels,*args,mirror=True,**kwargs)

def shine(x,y,t=0):
    put(x-2,y-2, '..d.. .ded. de!ed .ded. ..d..' if t==0 else '..e.. ..e.. ee!ee ..e.. ..e..',edge=None)

def eyes(y,x=11,c='c',lash=False):
    sym(x,y,'## !# '+c+'#',edge=None)
    if lash:sym(x-1,y,'###',edge=None)

def smile(y,blush='?'):
    sym(10,y,blush+'g',edge=None)
    put(15,y+1,'gg',edge=None)

def hero(t):
    # Split cloak, dark leather boots and polished cuirass
    sym(3,16,'''
    ......2333321 ....343333221 ...3433222111 ...4322121111 ..33332111111 .433322111111 .433322111111 .333221111111 4333221111111 3332211...111 3221........1 21
    ''','red')
    put(1,17+t,'''
    .......sr
    ......srr
    .....srrq
    ....srrrq
    ....rrrqp
    ...srrrqp
    ...rrrqqp
    ..srrrqqp
    ..rrrqqpp
    .srrrqqp
    .rrrqqp
    rrrqq
    ''')
    sym(9,24,'..kllkk ..abcaa .klmlk. .lklkk. mnmlk.. lllkk..')
    sym(8,17,'''
    ..3222kk .mno4llk mn44lkln 34lkkklm kklkmlkk .lknnnnn ..kbbbed ..kklklk
    ''')
    sym(7,15+t,'..4333332 .43322223 33223pp23 2211..p22 1','red')
    # Cheeks under the bangs
    sym(7,6+t,'..ghhhhhg .hiiiiiii ghiiiiiii ghiiiiiii ghiiiiiii hghiiiiii ihhiiiiii hghh?iiii .gghiiiii ....ghhhh','skin')
    put(6,2+t,'''
    .........44...5
    ....3...4554443
    .....3455555544433
    ...34554444444432
    .344444454445443223
    ...435554345443343
    ..34445334443243543
    .344433234432.4332
    .34332.2432...2332
    43232..22......2323
    ..32...........232
    ..32...........22
    .22.............23
    .2..............2
    ''','hair',edge=':')
    eyes(11+t,c='S')
    smile(14+t)
    put(11,16+t,'ssrrrqqpp rqsdedpqq ppbSScp.. ..accb...',edge=None)
    put(2,8+t,'''
    .5
    .5
    454
    454
    453
    453
    453
    453
    453
    453
    353
    .4
    ''')
    put(1,19+t,'e...d deeec .cSc. ..a.. ..lmk ..nml ..klk ..d.. ..b..')
    put(19,17+t,'''
    ....de
    ..deeenb
    ddennnmdcb
    e!lkkkklnd
    dnlmnnmklc
    dmlm!!mklc
    cmlk!nkklb
    .clknmklb
    .bmlkklcb
    ..acllcb
    ....bb
    ''')
    put(22,20+t,'..e.. .ded. de!ed .dcd. ..c.. ..b..',edge=None)

def lumi(t):
    sym(10,25,'..vu.. .xvu.. .kmlk. .llkk. mmlkk.','violet')
    sym(6,16+t,'..23334 .233343 .343332 .43222 .3242 2333 232 .2','lav')
    sym(8,18+t,'''
    ...3lkkc ..4333no .433231n .3322211 2331ddcd .1312223 ..323323 .4d23323 .3cddcdd .1u1uvuu
    ''','violet')
    sym(7,10+t,'...gghhhh ..hiiiiii .ghiiiiii .hiiiiiii .hiiiiiii .giiiiiii .ghhMiiii ..ghiiiii ....ghhhh','skin')
    put(6,8+t,'''
    ....34444444444333
    ...3444555444554433
    ..354443344434444443
    ..34432.34432.344333
    .34332..2332...24333
    .3432....22.....2433
    23432............232
    2332.............232
    232..............232
    32................22
    ''','lav',edge='u')
    put(2,1+t,'''
    ...............3443332
    .............3443332222
    ...........34433222211.2
    ..........34332221221
    .........34333222221
    ........322222211112
    .......3NNNMMMMMLLLL2
    .....3443333332222222222
    ..344443333333333332222222
    3433222111111111111122233322
    .22111.................1111
    ''','violet')
    put(6,8+t,'..d.. .ded. de!ed .ded. .c.c.',edge=':')
    put(21,11+t,'D.S. .D.S',edge=None)
    eyes(13+t,c='c',lash=True)
    smile(16+t,'M')
    put(12,19+t,'oo..oo .ocdeo ..cQb ..ba',edge=None)
    put(4,17,'dc cb bb cb cb cb b. c. b. a. b. a.')
    put(4,21+t,'jii ihg',edge=':')
    shine(4,16+t,t)
    put(14,20+t,'dee. dTSc .bc.',edge=':')
    put(16,6+t,'x..x. ..x..',edge=None)
    put(8,17+t,'34. .32 .2','lav',edge=None)

def princess(t):
    sym(4,6+t,'''
    .......34444 .....3444444 ....34433333 ...343333333 ...433333333 ...433333333 ...432222222 ...432222222 ...343333333 ...344333333 ..3433222222 ..4333222222 .34433222222 .34322222222 .34323422222 ..3433222222 ...222222222
    ''','hair')
    sym(4,18,'''
    ........MLLL ......55N4MM ......45N443 .....343Lcdc .....MMMN455 ....MMNNM455 ...LMNNN3445 ..LMNNNM3455 .LMMNNM34455 .bcdeebcdede ..45554n5555 ....44334444
    ''','steel')
    sym(8,17+t,'..NNOOMc .ONOMNOO ONNNLMMN NMM3LNNM .kjiNiii ..ghiihh','pink')
    sym(7,7+t,'...hhiiii ..hiiiiii ..iiiiiii .hiiiiiii .hiiiiiii .giiiiiii .ghhMiiii ..ghiiiii ....ghhhh')
    put(7,4+t,'''
    .....344444443
    ...3455554544433
    ..355544444544443
    .34554333443444433
    .34433344322334443
    .43323432...223443
    3432322.......2233
    332............232
    32..............32
    32..............23
    ''','hair',edge=':')
    eyes(11+t,c='H',lash=True)
    smile(14+t,'M')
    sym(10,1+t,'.....d ..d..e ..dcde ..cdMN ..deec','gold',edge=':')
    sym(6,12+t,'n! oo .e',edge=':')
    put(13,16+t,'en..ne .dMMd. ..rL..',edge=None)
    sym(10,22,'..N..i ...gi. .M.... d.....',edge=None)
    put(14,6+t,'dMMd .rL.',edge=None)

def cat(t):
    put(22,14-t,'''
    .....234
    ....3544
    ....3443
    ....3232
    .....32
    .....33
    ....343
    ...3322
    ..34333
    .343332
    .43222
    ''','hair')
    sym(8,22,'..232211 .4443231 .3443312 .2333332 ..111111 .555433. 5444433. 4333322.','ivory')
    sym(6,16+t,'...3222222 ..33222222 .434233333 .3321ccddd ..21233221 ...12bcdee ...1ccbbba','jade')
    put(10,19+t,'d....d .c..d. ..dd.. .deecc .dcccb ..ccb.',edge=None)
    sym(6,5+t,'''
    .3
    .43
    .453
    .4M43..333
    .4MM434433
    .4ML344433
    .433344333
    3433333333
    3433333334
    2333333445
    3444434555
    .255555455
    4355555555
    ..24445555
    .....23344
    ''','hair')
    sym(5,11+t,'..122...22 .3.......1 .12..##... .....!#... .....C#... ..?.....5: k......55. .k.....5::',edge=None)
    put(12,16+t,'..:MM:.. ...::... ..:..:.. .:....:.',edge=None)
    sym(11,3+t,'..3332 .34333 433332 222222 eddcdc','jade')
    put(16,5+t,'de ed',edge=None)
    put(3,20+t,'...cd. ..4344 .34333 .edde. .cbbb. 333333 343322 233221','hair')
    put(18,20+t,'baaab deeed dSSSc dT!Sc dQQRc cdddc','steel')
    put(22,21+t,'554 444 333','ivory')
    put(5,25+t,'de. cdc .d.',edge=None)

def slime(t):
    # A dewdrop sprouting a tiny crown of leaves.
    put(12,4+2*t,'''
    ........32
    .24....343
    .343..5432
    ..4343432
    ...2332
    ....2
    ''','jade')
    body = '''
    ............45
    .........34444
    .......3444444
    ......34444444
    .....344444444
    ....3444444444
    ....3444444444
    ...34444444444
    ...34444444444
    ..344444444444
    ..433333333333
    ..433333333333
    .4333333333333
    .4333333333333
    .4333333333333
    33222222222222
    23222222222222
    .2333334444444
    .1223333333333
    ...11222222222
    '''
    if t:
        rows=body.split()
        del rows[10:12]
        body=' '.join(row+row[-1] for row in rows)
    sym(2-t,9+2*t,body,'jade')
    put(7-t,10+2*t,'...........C .....EEEEE ...E!!E.... ..E!!E..E.. .E!E...E... .EE..E..... .E.........',edge=None)
    sym(8,18+t,'..### .#!## .#### .#### ..AQA MM',edge=None)
    put(13,20+t,'#....# .####.',edge=None)
    put(21,14+2*t,'D.. .E. .EE ..D',edge=None)
    put(5,22+t,'D.. ... ..D',edge=None)

def bat(t):
    if not t:
        sym(1,6,'''
        .......3
        .....343
        ...34432
        ..343232
        .3432232
        .4322232
        43322232
        432322232
        4323222322
        43223222323
        43223222233
        42.23222223
        3...3222222
        ....32.2222
        ....3....22
        ..........2
        ''','violet')
    else:
        sym(1,12,'''
        ......4332
        ....344223
        ...43232223
        ..432232222
        .4322223222
        .4322223222
        43233222322
        43222332232
        43222223333
        43222222322
        32..2222232
        3....222232
        .......2222
        ........222
        .........22
        ''','violet')
    sym(7,9+t,'''
    3
    43
    4L3
    3ML3
    3MM31..33
    .3L243433
    .23343332
    ..2322222
    ..32#2222
    .232##222
    ..22###22
    ...1r!#11
    ...1p##1s
    ....11111
    .....2!##
    ......!11
    .......11
    ''','violet')
    sym(11,25+t,'..bb. .d..d',edge=None)
    sym(11,18+t,'#rs# #se# .pq#',edge=None)
    sym(10,22+t,'..o### ..!##r ...o#r',edge=None)

def bone(t):
    sym(7,23,'....2mk22 ...lk2111 ...4k.... ...3k.... ...4k.... ..434.... .4543.... 34321....','ivory')
    sym(7,16+t,'''
    ...srpqsr ..pnmlkpp .n4mlklmn .llkk1443 .34..2##2 23...3443 4....2##2 3...aabbc
    ''')
    sym(8,4+t,'''
    .....344
    ...34555
    ..455555
    .4555444
    .4544444
    35444444
    45444444
    44443334
    343###23
    34#####3
    33#r!##3
    .32rs#2#
    ..22123#
    ...34#4#
    ...23#3#
    ....2222
    ''','ivory')
    sym(11,17+t,'...#.. ....2. .nnmlk ...4.. ..3344 ..1#.. ..3444', 'ivory',edge=None)
    put(9,7+t,'....2. ...2.. ..2... .22...', 'ivory',edge=None)
    put(4,7+t,'...5 ..54 ..54 .543 .543 .543 .543 .54 .53 54 54 54 53 43')
    put(2,20+t,'d...c eedcb ..a.. .444. .323. ..a.. ..c..','ivory')
    put(19,19+t,'''
    ..mlnml
    .maabaam
    mabadabam
    maabdbbam
    naabbbaal
    maabbbaal
    labbbbaal
    .laaaaak
    ..lllkk
    ''')
    put(21,21+t,'k...k ..m.. .n!m. ..l.. k...k',edge=None)

def flame(t):
    if t:
        put(6,2,'''
        ..........2
        .........32
        ........332
        .......34332
        .......34332
        ........34332
        ....2...34332
        ....32..344332....2
        ...332.3444332...32
        ...343334444332.332
        ..33444444444323332
        ..33444445544433332
        .233444455544444332
        .233444555554444332
        .233444555555444332
        ''','flame')
    else:
        put(6,2,'''
        .......2
        .......32
        .......332
        ........332
        ........3432
        ........34332
        ...2....34432
        ...32..344432
        ...3323344432.....2
        ..33433444432....32
        ..334444444432..332
        ..34444455444323332
        .234444555544433332
        .234445555554443332
        .234445555554444332
        ''','flame')
    sym(5,16+t,'''
    .3344555555
    .3344555555
    .3344555555
    ..334555555
    ..334455555
    ..334455555
    ...23345555
    ....2233444
    .....112332
    ......24333
    ......34433
    .......3432
    ......32..3
    ''','flame')
    sym(6,15+t,'2334445555 2344555555', 'flame',edge=None)
    sym(8,16+t,'...:## ...!## ...### ...?p: ..ss..',edge=None)
    put(14,20+t,'p..p .pp.',edge=None)
    sym(2,16-t,'..3 .24 3453 3532 232 .2','flame')
    put(7,13+t,'t... ..! ..!',edge=None)
    put(6+t,8-t,'c e c',edge=None)
    put(23-t,6+t,'s .c .t',edge=None)

def armor(t,dark=False):
    shell='onyx' if dark else 'blue'
    trim='gold' if dark else 'steel'
    sym(5,17,'''
    ...32222222 ..322222222 ..322222222 ..322222222 .3222222222 .3222222222 .3222222222 32222222222 33222222222 32..2222222 2.........2
    ''','red' if dark else 'blue')
    sym(7,22,'..3443311 ..8998611 ..2322166 ..#111... ..34431.. .432231.. 4332231.. 3211111..',shell,trim)
    sym(6,14+t,'''
    ....388886 ...3443333 ..34333222 .342222221 .328992221 .122368996 ...1112222 ...2688666 ..34211221 ..89612332 ..21168888
    ''',shell,trim)
    sym(3,14+t,'''
    ...89986 ..9433436 .943333216 .832222226 6889988876 .61111116 ...24331 ...23431 ...98886 ...32221 ...33221 ....111
    ''',shell,trim)
    sym(8,5+t,'''
    .....899
    ...84339
    ..943338
    .9433228
    .8433228
    84332228
    89888889
    226####8
    2186rs#7
    .1896#16
    .1217238
    .1212128
    ..121217
    ...11116
    ''',shell,trim)
    if dark:
        sym(4,3+t,'9 98 98 987 .987 .9877 ..87776 ...777666',trim)
        put(13,3+t,'..s ..sr .srqr .rqp',edge='p')
        put(14,9+t,'.s. s!r .q.',edge=None)
    else:
        put(10,2+t,'..4333332 .432211233 432.....22 32 2','red')
    if dark:
        put(1,9+t,'..s .s4r .s4r .s4r s44rq s34rq s34rq s34rq s34rq s34rq s34rq .43r. .43r.','onyx')
    else:
        put(2,6+t,'.n. n!m n!m n!m n!m n!m n!m n!m n!m n!m n!m n!m n!m n!m .n.')
    put(1,20+t,'c...d cdeec ..b.. .433. .323. ..a.. ..c..',shell)
    put(21,16+t,'''
    ....89
    ..898998
    8994344398
    9833222239
    8322111128
    7322181127
    7321888127
    6321181126
    .83218128
    .63211116
    ..832218
    ...7217
    ....66
    ''',shell,trim)
    sym(11,18+t,'.3822 ..338 ...26 ...12','onyx' if dark else 'blue',trim,edge=None)
    sym(8,11+t,'..9 ..6 .92 ..97',shell,trim,edge=None)
    sym(10,13+t,'..s!# ..rp# 2..87',shell,trim,edge=None)
    put(24,20+t,'.@. 9!9 .8. .8. .8.',shell,trim,edge=None)
    if dark:
        put(24,20+t,'.s. s!s .r.',edge=None)
        put(14,19+t,'.rr. r!!r .qq.',edge=None)
    else:
        put(14,19+t,'.nn. n!!n .ll.',edge=None)
        put(8,24,'..32. .43.. 43...',shell,edge=None)

def jelly(t):
    sym(5,15+t,'''
    ..345333333 ..34.344333 ..23..34423 ..32..32323 .23..344323 .34..34.223 .45..34.223 .34..23..23 ..23.34..34 ..23..34.34 ...3..34..2 ......23..3 ......2
    ''','ice')
    if t:sym(4,23,'....3...34 ...34...34 ...34..32 ..34...3 .34....3 .2','ice')
    sym(4,5+t,'''
    .........455
    ......455444
    ....45444444
    ...454444443
    ..4544444433
    ..5444444333
    .45444433333
    .44333333333
    453333333322
    443333322222
    332222211111
    322111133444
    3444434455@@
    .45554@99888
    ..3443887777
    ''','ice','violet')
    sym(8,13+t,'..11 ..## ..!# ..## ..12', 'ice',edge=None)
    sym(8,18+t,'MM',edge=None)
    put(15,17+t,'FF',edge=None)
    sym(9,19+t,'...!@! ...@98 ....8','violet','lav',edge=None)
    put(9,9+t,'!.. .! ....! ..!',edge=None)
    put(24,23-t,'x y',edge=None)

# Minimal RGBA writer. No intermediary sprites or image libraries needed.
def png(target,rows):
    def chunk(kind,payload):
        return pack('>I',len(payload))+kind+payload+pack('>I',zlib.crc32(kind+payload))
    hdr=pack('>IIBBBBB',len(rows[0]),len(rows),8,6,0,0,0)
    raw=b''.join(b'\0'+b''.join(bytes.fromhex(c+'ff') if c else bytes(4) for c in row) for row in rows)
    target.parent.mkdir(exist_ok=True,parents=True)
    target.write_bytes(b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',hdr)+chunk(b'IDAT',zlib.compress(raw,9))+chunk(b'IEND',b''))

def render(cast):
    global canvas
    sheet=[[None]*(32*len(cast)) for _ in range(64)]
    for t in range(2):
        for i,actor in enumerate(cast):
            canvas={}
            actor(t)
            for (x,y),c in canvas.items():
                assert 0<=x<32 and 0<=y<32,(i,t,x,y)
                sheet[32*t+y][32*i+x]=c
    png(ROOT/'assets/cast.png',sheet)
    if '--preview' in sys.argv:
        for f in range(2):
            data=[]
            for i in range(0,len(cast),6):
                for line in sheet[f*32:f*32+32]:
                    row=[c or ('474362' if (j//32+i//6)%2 else '373451') for j,c in enumerate(line[i*32:i*32+192]) for _ in range(7)]
                    data += [row]*7
            png(ROOT/f'.work/retro/show{f}.png',data)


def mage(t):
    sym(7,16,'''
    ....33322 ...344333 ...342222 ..3322211 ..3322113 ..432212d .3432212c .343212c3 .43212c34 34222c342 4332c3422 42ce34232 cb4323221 ...211111
    ''','sea')
    sym(5,14+t,'''
    .......44cd .....44332c ...44333222 ..3422221cd ..32cbcce43 .32c2322211 .3c2342c1 3c23221c1 c2321111
    ''','sea')
    sym(7,2+t,'''
    ........4
    .......45
    ......443
    .....3443
    ....34433
    ....3422c
    ...3422cd
    ..3422cde
    ..432cd11
    .342c11##
    .32c##S!#
    .32c##CS#
    4322c####
    32c2cd###
    2c32c2dd9
    23..3cccd
    3...33
    ''','sea')
    put(14,8+t,'.dd. d!!d dRRc .cc.',edge=':')
    sym(6,13+t,'..o. .ob. ..e.',edge=None)
    put(23,19+t,'.hii. .ghgh ..g..')
    put(4,11+t,'edb .c. .b. .c. .c. .b. .b. .b. .c. .b. .b. .b. .b. .b. .b. .b. .a. .b.')
    put(1,4+t,'''
    ....4
    ...454
    d.45!54.d
    d.45554.d
    e.34443.e
    ce.333.cd
    .de...dc
    ..cdddc
    ...bcb
    ''','teal')
    put(12,15+t,'G......G .G....G. ..HHHH.. ...IJ... ...SS...',edge=None)
    put(4,19+t,'iiig hhhg gghf',edge=':')
    shine(25,17+t,t)

def crab(t):
    sym(2,19,'''
    ...43332 .434232222 .32..12222 21..343222 1..32..233 ..21..3432 ..1...32.. .....21... .....1....
    ''','shell')
    sym(5,11+t,'''
    .......4555
    .....445444
    ....4544433
    .3.45433333
    .3443333333
    ..433333333
    .3433333333
    33233233333
    .3322333222
    ..222222222
    ...35555555
    ....3444444
    ......22222
    ''','shell')
    sym(9,8+t,'..444. .45554 45!### 455#!# 455### .34### ..233. ..32..','shell')
    sym(11,10+t,'!##1 !!#1 .##3 .##3', 'shell',edge=None)
    put(13,17+t,'#....# .####. .prrp. ..pp..',edge=None)
    sym(1,5+2*t,'''
    ....33
    ...454
    ..4543
    .45433
    .44332.3
    454332.43
    44332.343
    433332343
    433333332
    .33223322
    ..322222
    ...2112
    ...232
    ....21
    ''','shell')
    sym(10,17+t,'54.',edge=None)
    sym(3,11+2*t,'45.. 54.. 4... .2.. ..22', 'shell',edge=None)

def golem(t):
    sym(6,20,'''
    ..33332111 .343321111 .322211111 ..1111.... .addcba... .cbaaab... .344321... 34333221.. 33223221.. 21111111..
    ''','steel')
    sym(4,10+t,'''
    .....3333333 ...443322211 ..4333221133 .33222113332 .11221132222 ..1113211111 ....22113333 .....12cbdde .....122bcdS .....1122bcd .....211122c ......221112 ......111111
    ''','steel')
    # Obsidian mask with raised gold ridges
    sym(7,3+t,'''
    4......44
    54..44555
    44.454433
    344432344
    .44323455
    .3434433T
    33333443S
    444333443
    .23333244
    .23211124
    .322#CT#3
    .332###14
    ..2333245
    ..3213245
    ...213243
    ....12233
    .......12
    ''','gold')
    sym(2,11+t,'..44433 .4333222 43322221 33221111 3321deed 322dcba 221baa','steel')
    sym(1,18-t,'..44443 .4333322 43333221 32121121 31c3d1c1 21b2b1b1 21121121 .111111','steel')

    sym(7,8+t,'..a1... .cc..1. .bbab12 ...bba. .ba..#T ..aa..# ..b23.. ...a..a ...b..b','gold',edge=None)
    sym(9,19+t,'..m. :.ln ..l. ...cdbb ....ca',edge=None)
    sym(11,12+t,'.bccc .#TT# .#QQ# .bbcb',edge=None)
    put(14,19+t,'.cd. dTTc cSSb .bb.',edge=None)

def orb(t):
    sym(1,4+t,'''
    ..d
    ..cdd
    ...c4dd
    ...c443cd
    ....c343cd
    c...c34323d
    cd...c2323d
    .cd...c2322
    .c4dc.c2322
    ..c34d33221
    ...c3343211
    ...22332211
    ..344332211
    .342211111
    .32..21111
    .2..32111
    ....21
    ''','plum')
    sym(7,7+t,'''
    ......yxx
    ....xyxww
    ...yxwwwv
    ..yxwwvvv
    .yxwvvuuu
    .xwvvuu##
    xwwvu####
    xwvuu####
    wvvuu####
    wvuu#####
    vvuu#####
    vvu######
    .vu######
    .vvuu####
    ..vvuu###
    ...vvuuu#
    ....wvvvv
    ......www
    ''')
    sym(8,12+t,'''
    ......MMM ....MNNOO ...ONKKKK ..NMK###d .NMK###de NMOK##de! .NMK###de ..NMK###d ...MNKKKK ....LMMNN ......LLM
    ''',edge=None)
    put(13,15+t,'..dd.. ..ee.. de!!ed ..ee.. ..dd..',edge=None)
    put(11,14+t,'!! !!',edge=None)
    put(15,12+t,'.. .. cc dd',edge=None)
    put(15,19+t,'dd cc',edge=None)
    sym(9,17+t,'..bde',edge=None)
    sym(10,15+t,'.#k# .#k#',edge=None)
    shine(5,24-t,t)
    shine(25,25+t,1-t)
    put(14,26+t,'cddc .cc. .bb.',edge=':')

def dragon(t):
    # Wing fingers and scalloped membranes behind the face
    sym(1,2+2*t,'''
    ....d
    ...45
    ..443
    .4432
    .4323
    .43323
    4333233
    43223233
    432243233
    4323433233
    43234333233
    432432332233
    4324323332333
    4323322333223
    4332232233223
    32.1222113222
    3...1221..232
    ....121....22
    ....21.....2
    ....1
    ''','red')
    sym(1,19,'''
    .3.....34322211
    .43...343322acc
    .433..33222cdee
    ..433322222abcc
    ...33222222bcde
    ....2222222abcc
    ......22222bcdc
    .......2222aabb
    ........11111aa
    ''','red')
    sym(4,23,'....34321 ...3433221 ..44332211 ..3332211 .43333322 .34443322 oeoeeo221 e.e..e','red')
    sym(5,17+t,'..443322 ..432332 .43212332 .33321332 43333221 3333221 32o32o1 oe.eo.e e..e','red')
    sym(5,6+t,'''
    .......43.4
    ..3....4344
    ..433.34343
    .2443433333
    23244333343
    .1424443333
    ..134544333
    43212344433
    .4321#ed243
    ..232##d123
    .4322111344
    32122334333
    ....2342#23
    .....233223
    .....1e1###
    ......e2srr
    .......1222
    ''','red')
    sym(5,2+t,'''
    ..e
    ..e
    .ed
    .edc
    .edc
    .edbc
    ..dcbc
    ...cba
    ''','gold',edge=':')
    sym(10,14+t,'..de1. ...d..','red',edge=None)
    put(14,7+t,'.44. 4ee4 .33.', 'red',edge=None)
    sym(8,12+t,'..4432 .233443 ..#de#2 ..1#dd2 ..2###1 .12...3 ..34333 ..43#23 ..32333 ..1e111 ...!#rr ...b222 ....211', 'red',edge=None)
    sym(6,22+t,'..33322 ..43221 .433221 .322221 .2..2..', 'red',edge=None)
    sym(12,25,'.bcc .abc .abo .bcd',edge=None)
    sym(9,17+t,'...srpq ..sr#qr ..rrqqq ..q#### ...!#pr ...o#rs ...ppqq',edge=None)
    sym(4,22+t,'...srrq ..srrrp ..rqqpq ..noeoe ..o.o.o',edge=None)
    sym(5,11+t,'....srr ..psssr .prrsrr ..prp## ..prq##',edge=None)

def siren(t):
    # Curled fishtail and flukes
    put(5,19,'''
    ..........34443322
    .........345443322
    ........3444343322
    ......33444343322
    ....334443433322
    ...34444333222
    ..34443332211
    .344433222111112334433
    .344333333333333444432
    ..3443334444444443322
    ...2333333333333222
    .....222222222
    ''','teal')
    put(22,19+t,'......5 .....54 .4..544 .44.543 .445433 .34433 ..433 ..3433 ...3443 ....344 .....34','sea')
    sym(3,5+t,'''
    .........4555
    .......454444
    ......4544433
    .....45443333
    ....454333333
    ....543333333
    ....443333333
    ...4433333222
    ..44333332222
    .443333322222
    3433233222222
    3432333222222
    3323443322222
    32.3423322222
    .2343.3322222
    ..33...222222
    ..2......2222
    ''','sea')
    sym(6,16+t,'''
    ......mnnn
    ....44cdnm
    ...545yNeo
    ..nn.433xy
    .nm..23223
    nm...22cdd
    om...3dbcc
    .m..3d4234
    ''','sea')
    sym(7,7+t,'...nnnnoo ..nnooooo .nnoooooo .nooooooo .nooooooo .nooooooo .mnoooooo .mnnooooo ..mnnoooo ....mmnnn')
    sym(6,6+t,'''
    ........44
    .....45554
    ....455443
    ...4544433
    ..45443322
    ..443322..
    ..332.....
    .432......
    .432......
    .32.......
    ''','sea',edge='P')
    eyes(12+t,c='x',lash=True)
    sym(4,9+t,'d.... .ed.. .4ec. .543c ..43c ...2d ....e','teal',edge='P')
    sym(9,1+t,'......d e.....e d..d.de cd.cdcd .dcdedc .ccdcMN ..baecL','gold',edge=':')
    put(13,17+t,'e....e .eMMe. ..xw..',edge=None)
    eyes(11+t,c='S')
    smile(14+t)
    put(11,16+t,'ssrrrqqpp rqsdedpqq ppbSScp.. ..accb...',edge=None)
    put(2,8+t,'..d.. e.e.e c.e.c c.d.c .dcd. ..c.. ..c.. ..b.. ..c.. ..c.. ..c.. ..b.. ..c.. ..a.. ..b.. ..a.. ..c..')
    put(3,20+t,'noo mnm',edge='P')
    shine(27,5+2*t,1-t)
    put(10,26,'.S.T.S.S.. .S.T.S.S.. ..S.S.S.S.',edge=None)
    put(14,9+t,'.dd. dMMd .KL.',edge=None)
    put(13,17+t,'.e..e. .dMMd. ..xw..',edge=None)
    put(13,15+t,'noooon .nLLn. .nnon.',edge=None)
    sym(10,14+t,'M Q P',edge=None)

def angel(t):
    # Brass halo surrounds a dark dial. Hands tick above the veil.
    sym(6,1,'''
    ........dd
    .....deeee
    ....ecbddd
    ...ebWUUUb
    ..ebWbUUXb
    .dcWUUUUUU
    .ebUbUUUUU
    .dbUUUUUUU
    dcbUUUUUUU
    debbbUUUUU
    dcbUUUUUUU
    .cbUUUUUUU
    .dcUbUUUUU
    .dcUUUUUUU
    ..dcUbbUUU
    ...dbUUUUU
    ....dcbbbb
    .....cdddd
    ''')
    put(11,5,'.......d ......d. .e...d.. ..e.d... ...e....' if t==0 else '.........e .d.....ee. ..d..ee.. ...de.... ....d....',edge=None)
    sym(1,3+t,'''
    5
    55
    455
    3455
    34455
    .34555
    .c34555
    .4cc44555
    .544cc4555
    .45544cce5
    ..344543ced
    .54334443de
    .454434433c
    ..34553432b
    .54.344343b
    .455.34332b
    .345534432a
    ..34553321a
    ...3.43331
    .....34221
    ......421
    ''','steel')
    sym(2,18-t,'''
    ........cde
    ......4554c
    .....45544c
    ....455443a
    ...4553343
    ..45533443
    .45333443
    .433.343
    .3...43
    .....3
    ''','steel')
    sym(6,16+t,'''
    .......d4cd
    ..o...ed5dc
    ..on.edd45c
    .nm.ncb5342
    .nnncb435cd
    ..ccb4334cb
    .....dc545c
    .....cd543d
    ....dd45343
    ...cd455343
    ..cd4455433
    .de44553432
    .c..44333bc
    ....4..2..d
    ''','steel')
    sym(9,8+t,'''
    ......d
    ....dee
    ...de55
    ..de554
    ..e554c
    .d554cu
    .e54cuu
    de43cuu
    d543bcc
    c5433dc
    c44332c
    .33321a
    .32
    ''','steel',edge=':')
    put(13,14+t,'d....d .e..e. ..dd..',edge=None)
    put(14,18+t,'.ee. dSSd dTTd .cc.',edge=':')
    sym(3,9+t,'d... cd.. .db. .mdd ..ocd ..mocd ...modc',edge=None)
    sym(5,22-t,'...oo.. .on... on..d. n..dc ..dc ..b',edge=None)
    put(12,13+t,'..uuuu.. .#uuuu#. .de##ed. ..e##e.. ...##...',edge=None)
    put(12,1,'cddeeddc b..dd..b ...bb...',edge=None)
    sym(10,9+t,'....de ...de! ..de!n ..e!nd .deod# .don#e .conu# .cmmdd .bmnmd',edge=None)
    sym(5,16+t,'.b...... .cc..... ..de.... ...de... ....de.. ....dd.. ....db.. .....b..',edge=None)
    put(14,9+t,'.de. dTTd .cc.',edge=None)
    sym(12,13+t,'..u# .### .!d# .u## ..cu ..bc',edge=None)
    if not t:put(13,5,'.....e ....e. e..d.. .ed...',edge=None)
    put(14,22+t,'.de. dcbd ebac ecbc ecbc dcbc cbbc',edge=None)
    shine(6,17+t,t)
    shine(25,17+t,1-t)

# Midnight menagerie, slots 18..29. All silhouettes use the same 32px grid.
def tortoise(t):
    sym(2,20,'..DDCCBA .DEDCCBA .DCCAABC .CBBAADD ..ABCDDC ...DCDCC ..DCCBBB .oCoCoAA','jade')
    sym(2,5+t,'''
    ............54 .......5...544 .....45o..5nnm ....454mnoonml ....43mn444333 ...onnm2344332 ..onmmlk23332k ..nml21ml2222l .nmll32nml11lm .onmml2mnooomm .mllkllmno5433 mllklkmmn43322 llmlkllmm32211 cdeedccccceddd bcccbabaaabccb .abaaa..aaa''')
    sym(1,12+t,'..o .on .nmm ollk',edge=None)
    sym(9,14+t,'''
    ....443 ...4544 ..45333 .343322 3433333 32#3333 32##233 22#e#22 .1#d#33 .233344 ..322#3 ...3222 ....111''','jade')
    sym(10,13+t,'...onm ..onm3 .onml2 nnnmml 3l2lmn 2.12lm ....1l',edge=None)
    sym(10,22+t,'.#e#DD .#c#DE ..BCC# ...AAA ...DCC',edge=None)

def cleaver(t):
    sym(7,21,'..rpqqrr .qqpprrq .pqaaabc ..dabbaa .carrqp. .aqqqp.. rrqpp... oeoea...')
    sym(4,12+t,'.....4333322 ...344333322 ..3433322233 .34223333333 432212344333 432112233332 321112222221 .2111.112112 .31...2ccbcc','shell')
    sym(6,3+t,'''
    5...4..344 54.4534454 5444334543 .542234332 .443233433 .342233333 ..32322222 ..33##3332 ..32#d###3 .322#e#322 .32o#p#hhh 23on.gh### 2.4oiigfgg ..3mnif##f ...2233223 ....132211''','shell')
    sym(8,2+t,'5.....3. 54...43. .5434332 .5443223 ..442233 ...2233', 'ivory',edge=None)
    put(4,11-t,'db bc bc bc bc bc bc bc bc bc bc bc bc bc bc bc bc dc',edge='#')
    put(1,3-t,'..nnn...o. .onmm..no onmlm.nno nmlkmnmno nmlkmmlmo nmlkmnnmo onmlm.mno .onmm..no ..nnn...o ...m', 'steel')
    put(3,6-t,'edc cbc cbc bba',edge=None)
    sym(2,19+t,'.4433 454322 343321 323221 .2111', 'shell')

def boots():
    sym(6,23,'....VWWVVW ...VWWWVV. ...bcbaV.. ..VXYWW... .VWWVVV... XYYXWV.... WWWVVV....')

def ninja(t):
    boots()
    put(1,10-t,'4.3 .4343...3 ..43444333 ...3323444332 ....223333322 ...3322..2221 ..32 .3','red')
    sym(6,14+t,'....233343 ...3433322 ..34322k33 .342233nmk 2322.2kknm 32...2nnkk 21...3cdda .....21322 ....232112', 'onyx')
    sym(7,4+t,'......444 ...454443 ..4544333 .34433333 .34333322 343332222 333222222 32hhiiiii 32hh###ii 23gh#s#hi .322##### .23333332 ..2222333 ...222222','onyx')
    sym(9,8+t,'.mlmmmo mnonmno mmlllmn .....kl',edge=None)
    put(14,8+t,'.nn. n##n n##n .mm.',edge=None)
    put(8,16+t,'ssrrrqqqqrrrss rssssssrrrrrrr .qqrrrrrrrrqq ..pppqqqqppp',edge=None)
    sym(1,8-t,'5 54 543 543 .543 .543 ..543 ..543 ...543 ...543 ....54 ..d..54 ...dc.m.d .....dcd .....bd .....VWV ....VYWVV .....VWV .......ba ........c','steel')

def count(t):
    sym(2,11-t,'4 443. .44333 .4333322 ..43333221 ...43332221 ....43222211 ....4322211111 ...43221111111 ...42211111111 ..432211111111 ..432111111111 .4321111111111 .4321111111111 43211111221111 42111122221111 4112222.....11 4222','red')
    boots()
    sym(6,16+t,'.....VWWno ...VWWVnno ..VXWVWWno .VXWWV.Wmn VWWVV..Vmn VVV...VWbd onm..VWWVW mno.VWWVVW ...VWWVVVV ...VWVV.kk ...VV','onyx')
    sym(6,3+t,'.....54433 ...5444333 ..43433333 .433223333 .332222333 .332333223 .3322mmm22 .332noooom mn32noooon omn2o###oo .nm2o#r#no ..m2n#r#no ...2mnnooo ...2mn#### .....mo.on ......mnnn','onyx')
    sym(12,16+t,'n#### .!pn. .nnn. ..mn.',edge=None)
    put(14,20+t,'.dd. drrd csrc .cc.',edge=None)
    sym(4,22+t,'..om. .oonn nnonm .mmm.',edge=None)

    sym(11,15+t,'mnooo .mn!p ..m!n',edge=None)

def briar(t):
    sym(2,17-t,'.....D...E ..C..DB.DC .DCC.DCCD .CDDDCCB. ..BCCBBA ...ABCB.E .E.ADCCDD .DDDCCBA ..CCBAA ...BBA ..BA.BB .CB...BA D......C')
    sym(2,4+t,'.....D....D ...E.CD..ED .D.DDCDC.DC .CC.CDCCDCC ..CCBCCBCBB ...CBBCBBAA ...ABBCCBBACCC D...ABCBCDCCCB CDCC.ABCBCCBBA .DDCCCABCBBBBB ..CBBBAABBAAAA ...ABBBBBAAAAA .....ABBBAAAAA')
    sym(7,10+t,'......433 ....44333 ..4433322 .43222211 432222111 322211111 32##11111 22#E##111 21#ED#111 .11###111 ..1111111 ...111111 ....21111 .....2222 ......112','jade')
    sym(10,3+t,'...344 .34554 454344 443235 .33243 .32232 ..2323 ...122','pink')
    sym(9,19+t,'....D.. .ED.CCD ..CD.CD ..BCBBB .EDCABA ..CB.AA ...B..B ....C.. .....D.','jade',edge=None)
    sym(1,12-t,'o. no ..n ...m',edge=None)
    sym(5,20-t,'...o ..on .onm .m..',edge=None)

def serpent(t):
    put(2,15-t,'..4 .45 54 43 43 43 342 .432 ..332 ...333','jade')
    put(4,20,'.....3444443333333 ...34543332223D33322 ..3433221111122223322 .332111...111122223332 .223333333344444332222 34445433334333333322221 43333332222222222211111 3222222111111111111111 .21111111111111111111','jade')
    sym(7,4+t,'.....4444 ...454333 ..4543332 .34332222 343332222 34d332222 3de322222 3d3222222 3d3222222 23d222222 23dc22222 .23dc2222 .22332222 ..2233333 ...2233dc ....23ced ....23cdc ....23cdc ....23cdc ....23cdc .....23cc','jade')
    sym(10,7+t,'...433 ..4543 .34332 343333 32##33 22#d## 21#e#3 132233 .33#33 .2#### ..o##p ..n### ...222', 'jade')
    put(15,17+t,'rr rr r. r. sr r.s' if t else 'rr rr .r .r rr r.s',edge=None)
    sym(6,23,'.D...D..D .CC..CC.C ..B...B..',edge=None)

def hexer(t):
    sym(6,15,'....3l3221 ...3l32211 ...3l32211 ..3l32211x ..3l3211xv .3l32211xv .3l32111xv .3l3211xv2 3l32211xv2 3l3221xv22 3l3211xv22 33211xv222 3wxxww3222 ww22223222 ..11111111')
    sym(6,3+t,'.......444 ......4543 ....454333 ...4543322 ..45433222 .454332221 .443322211 4433222111 4332211### 33221##### 3321##xy## 321###xy## 321###wx## 321####### 3321###### 23322##### .2333221## ..22wxxw22 ....2222wx')
    put(12,15+t,'..mm..mm .mnmnnmn mnonnmmm .mmnmnm ..mnmm ...mm ....m',edge=None)
    put(4,11+t,'ml ml ml ml ml ml ml ml ml ml ml ml ml ml ml ml ml ml',edge='#')
    put(1,4+t,'..x..x. .xy..yx xv....v xw.y..w .xxyyxw ..xwwv ..mnm ...m')
    put(2,19+t,'.hhh hiiig hhgg .ggf')
    put(20,18+t,'...32 ..432 .4322 43221 .hg21 .ghg')
    put(23,11-t,'..x ...y .x.y .xyyx xyy!yx .wxxw ..vv',edge=None)

def curse(t):
    sym(3,2+t,'..4 ..43. ..432..4 ..332..43 .433224433 .4322333322 432232223233 4322223322222 3222222222222 3222222222222 3222222222222 2322222222222 2322222222222 .232222222222 .232222222222 .232222222222 ..23222222222 ...2322222222 ...2322222222 ....322222222 .....32222222 .....32322222 .....32.32222 .....3...3222 ..........322 ..........32 ..........3','violet')
    sym(6,8+t,'....nnnooo ..nnooomnn .nnooonmnn .nooommnnn nooomnnnnn noommmnmmn no#####mmm nm#pqq##mm .m#qsrp#m# .mn#srp#m# ..nm###mm# ...mmnmmmn ....nn#nn# ....nm#nm# .....m#mm#','steel')
    sym(1,15-t,'..x ..x.x .xy.x .xyxx xyxxw wxxw .wv',edge=None)
    put(14,8+t,'.ww. wxxw .ww. .ww.',edge=None)

def storm(t):
    sym(4,13,'....44223333 ....33221222 ....32211222 .....3321122 .....3321122 .....33211I1 .....3321IH1 .....3321IH1 .....33211I1 ....43321111 ...544333222 ..3333222111 ..eddcccbbba .44333322222 543333332211 332221111111 222111111111')
    sym(4,5+t,'o....4..4 no...4..4 .no..44.4 .nm..33.3 .nmm.3333 ..nmm2333 ..mnm2222 ...mn3222 .deeedccba .cbbaaaabb ..nmmmlkkk')
    sym(9,2+t,'.....45 ...4554 ..45433 .454333 4543332 5433222 4333221 3322211 3222111 .322111 ..22111 ...11','ice')
    put(13,3+t,'...JJ ..JJ ..J .JJJJJ ...J ..J .J J',edge=None)
    put(14,15,'.de. dIJd bHIb .ab.',edge=None)
    sym(1,4-t,'..I.. ..JII ....J ...J ..J ..I' if t else '..I .J JII ..J ..I',edge=None)
    sym(3,19+t,'...J ..J .IJI ...J ...I',edge=None)

def sentry(t):
    boots()
    sym(7,14+t,'.....4443 ...454433 ..4433322 .44333221 443322112 33221d332 22211c233 .21.1ab33 ....2cbba ...232112 ..2321a32 ..221.aba','blue')
    sym(7,2+t,'......srr .....sstr ....srrqp .....rqp ......qp ....nmmon ..nonmmmn .nonmmmln .onmmllln onmlllkko nmllkkkkn nm######m ml##hh##m ml##ii##m ml######m .lmmkkkkl ..llmmmmk ...lklmlk ....llklk')
    sym(1,6-t,'..o ..on ..on .non .non .nmm mnoom .dcd ..c ..b ..b ..b ..b ..b ..b ..b ..b ..b ..b ..b ..b ..b ..b')
    sym(2,17+t,'....dc ...decdd ..de554cc .dd54433c .dc43332c .cc43332c .c433d32c .c43ddd2c .c433d32c .b432222c ..b3222c ...bccc','blue')

def trumpeter(t):
    boots()
    sym(7,13+t,'...433332 ..4333333 .44333222 44333222c 4332222dc 332212ccb 221112bab ...222cbc ...2232b2 ...32cbab ..43222b2 .43222cb2 .32221ba1','teal')
    sym(8,5+t,'....4333 ..454333 .4544333 .4433333 44333222 edddcccc ccbbbaaa 2ghhhhhh 2giii#ii 2gii#!ii .hii#kii .ghh#Rii ..ghiiii ...gghhh','teal')
    put(18,2+t,'....4 ..4454 .4553 .453 343 32 2','red')
    put(3,10+t,'..ed. .eedd .eedd .eeddc .eedddcc .eeddddddcccd .eedcccccccce .edccbbbbbbbb .edcb....bb.c .edb....bcd.c .db....cdeddc .......bbccc ........bbb')
    put(8,17+t,'.iih hiiig ghhg .gg',edge=None)
    put(19,16+t,'.c443 .cd433 c.hi43 ..hig3 ...gg2','teal')
    put(1,7-t,'d...d .e.d ..e' if t else '..e. ..d. d...',edge=None)

    put(19,12+t,'iiih i##i i!#i iR#i hhhg',edge=None)

def obsidian(t):
    sym(1,13,'......srrqqqqpp .....srrqqqqppp .....rqqqqppppp ....rqqqqpppppp ....rqqqqpppppp ...rqqqqppppppp ...rqqqqppppppp ..rqqqqpppppppp ..rqqqqpppppppp ..rqqqqpppppppp .rrqqqqpppppppp .rqqqqppppppppp .rqqqqppppppppp rrqqqqppppppppp rqqqqpp...ppppp rqqp........ppp rq','red')
    boots()
    sym(4,13+t,'.......34443 ......343322 .....4322111 ...454322211 ..4332432221 .43223444322 322123333322 2211122222ba .31..44432cd .....332221b ....32221aaa ...43221bc32 ...32211c321','onyx')
    sym(2,12+t,'...5...4 ...54.5444 ...45443333 ..454432223 .4543321112 4543321bcdb deeedccbaaa baa.2232111 .....4321 .....3221','onyx')
    sym(5,2+t,'5 54........4 54......454 454...45443 .4545433322 .3443333221 ..3322111ab ..2211abbbc ...1abdcdcc ...44433322 ...33###### ...32#pssrr ...32##pprr ...32432211 ....3413211 ....3313211 .....21211a ......111ab .......abcc','onyx')
    sym(4,2+t,'o no mn .mn .mnn ..mnm ...mnn ....lmm',edge=None)
    put(14,7+t,'.dd. dssd brrb .aa.',edge=None)
    put(1,6-t,'..5 .454 .454 .453 45433 45323 45323 45r23 45r23 45323 45323 45323 45323 .453 .453 d.c.d .dcd ..b ..b ..b ..b ..d','onyx')
    put(2,22+t,'..XYX .YXXWV XWWVVV .VWWV ..VV','onyx')
    put(21,17+t,'....ed ..deXXcd .dYXXWVWc dYWWVVVVWc cXWVrssVVc cWWrsssrVc cWWrrsrUVc cWWVrrrUVc bWWVrVrUWa .bWVVUVWa ..bVVUWa ...bccb')
    sym(11,12+t,'###pp .#ssr ..#tr ...##',edge=None)
    shine(25,18+t,t)

if __name__=='__main__':
    render([hero,lumi,princess,cat,slime,bat,bone,flame,armor,jelly,
            mage,crab,golem,lambda t:armor(t,True),orb,dragon,siren,angel,
            tortoise,cleaver,ninja,count,briar,serpent,hexer,curse,storm,sentry,trumpeter,obsidian])
