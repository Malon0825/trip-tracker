import json, os, re, math
exec(open("gen.py", encoding="utf-8").read().split("# 1 Setup")[0].replace("sys.argv[1]", "'.'"))  # shared icons and sample pictures
CSS = open("glass.css", encoding="utf-8").read(); LENS = open("lens.js", encoding="utf-8").read(); JS = open("glass.js", encoding="utf-8").read().replace("%%LENS%%", LENS)
RED, PINK = "#d3122f", "#ff7ab8"
HEART = "M12 21C5 15.500 2 12 2 8.200 2 5.200 4.300 3 7.200 3 9.200 3 11 4 12 5.700 13 4 14.800 3 16.800 3 19.700 3 22 5.200 22 8.200 22 12 19 15.500 12 21z"
ICON.update(play='<path d="M8 5.500v13l10.500-6.500z" fill="currentColor"/>', x='<path d="M6 6l12 12M18 6L6 18"/>', next='<path d="M5 12h13M12.500 6l6 6-6 6"/>', chev='<path d="M6 9.500l6 6 6-6"/>')
H = lambda n: "{{ " + n + " }}"
def If(n, body, on=True): return f'<sc-if value="{H(n)}" hint-placeholder-val="{{{{ {str(on).lower()} }}}}">{body}</sc-if>'

def path(pts, rad=12, off=0):
    if off:
        o = []
        for i, (x, y) in enumerate(pts):
            ns = []
            for a, b in ((i-1, i), (i, i+1)):
                if a >= 0 and b < len(pts):
                    dx, dy = pts[b][0]-pts[a][0], pts[b][1]-pts[a][1]; l = math.hypot(dx, dy); ns.append((-dy/l, dx/l))
            nx, ny = sum(n[0] for n in ns)/len(ns), sum(n[1] for n in ns)/len(ns); q = nx*nx + ny*ny
            o.append((x + nx/q*off, y + ny/q*off))
        pts = o
    d = f"M{pts[0][0]:.1f} {pts[0][1]:.1f}"
    for i in range(1, len(pts)-1):
        (ax, ay), (bx, by), (cx, cy) = pts[i-1], pts[i], pts[i+1]
        l1, l2 = math.hypot(bx-ax, by-ay), math.hypot(cx-bx, cy-by); r = min(rad, l1/2, l2/2)
        d += f"L{bx-(bx-ax)/l1*r:.1f} {by-(by-ay)/l1*r:.1f}Q{bx:.1f} {by:.1f} {bx+(cx-bx)/l2*r:.1f} {by+(cy-by)/l2*r:.1f}"
    return d + f"L{pts[-1][0]:.1f} {pts[-1][1]:.1f}"
HIS = [(48,312),(48,168),(128,168),(128,96),(284,96)]; HERS = [(284,96),(352,96),(352,168)]; US_ = [(284,96),(284,236),(206,236),(206,312),(48,312)]
ALT = {"usual": HIS, "river": [(48,312),(48,346),(214,346),(318,262),(318,96),(284,96)], "highway": [(48,312),(8,312),(8,52),(284,52),(284,96)]}
def rt(pts, c, ref, off=0): return f'<path ref="{H("ref."+ref)}" class="rt {"hisl" if c == RED else "herl"}" d="{path(pts, off=off)}" pathLength="1" stroke-dasharray="1 1" stroke="{c}"/>'
def pin(x, y, name, dy, fill="#fff", edge=None): return f'<circle class="pin" cx="{x}" cy="{y}" r="7.500" stroke-width="4"/><text x="{x}" y="{y+dy}">{name}</text>'

def world(win):
    vb = "0 0 1280 800" if win else "0 0 390 844"
    xs = [-592,-512,-432,-352,-272,-192,-112,-32,48,128,206,284,352,432,512,592,672,752,832,912]; ys = [-464,-384,-304,-224,-144,-64,16,96,168,236,312,392,472,552,632,712,792,872]
    grid = "".join(f"M{x} -900V1300" for x in xs) + "".join(f"M-900 {y}H1300" for y in ys)
    trees = "".join(f'<circle cx="{x}" cy="{y}" r="5" class="tree"/>' for x, y in ((148,190),(162,186),(180,193),(190,212),(152,216),(-80,130),(-64,140),(-92,148),(480,420),(496,436),(470,440)))
    return f'''<svg class="{H("mapCls")}" viewBox="{vb}" preserveAspectRatio="xMidYMid slice" role="img" aria-label="Map of the day. The red route and the pink route meet at the office, then run side by side.">
<g class="cam" style="transform: {H("cam")}"><rect x="-900" y="-900" width="2200" height="2200" class="land"/>
<path d="M-900 470C-500 330 -300 440 -60 400S140 392 230 352 330 262 420 270S640 250 1300 90" fill="none" class="water" stroke-width="42"/>
<rect x="134" y="174" width="66" height="56" rx="16" class="park"/><rect x="-106" y="102" width="68" height="60" rx="16" class="park"/><rect x="438" y="398" width="68" height="68" rx="16" class="park"/>{trees}
<path d="{grid}" class="road" stroke-width="9" fill="none"/><path d="M-900 -57L1300 191" class="road" stroke-width="14" fill="none"/>
<g class="habl">{"".join(f'<path class="rt altb" d="{path(p)}"/>' for p in ALT.values())}{"".join(f'<path class="rt alt a-{k}" d="{path(p)}" pathLength="1"/>' for k, p in ALT.items())}{pin(48,312,"Home",26)}{pin(284,96,H("office"),-20)}<circle cx="168" cy="202" r="8" fill="#2f7d57" stroke="#fff" stroke-width="3"/><text x="168" y="187">Olive Park</text></g>
<g class="dayl"><path class="rt" d="{path(US_)}" stroke="#fff" stroke-width="18" opacity=".8"/>{rt(HIS, RED, "his")}{rt(HERS, PINK, "her")}{rt(US_, RED, "us1", 3.4)}{rt(US_, PINK, "us2", -3.4)}
{pin(48,312,"Home",28)}{pin(352,168,H("lunch"),26)}{pin(284,236,"Riverside Mall",26)}{pin(206,312,H("name"),28)}<text x="284" y="70">{H("office")}</text>
<g ref="{H("ref.heart")}" class="beat"><circle class="ring" cx="284" cy="96" r="12" fill="none" stroke="{PINK}" stroke-width="4"/><g transform="translate(266 78) scale(1.500)"><path d="{HEART}" fill="{PINK}" stroke="#fff" stroke-width="3.400"/><path d="{HEART}" fill="{PINK}"/><path d="M12 21C5 15.500 2 12 2 8.200 2 5.200 4.300 3 7.200 3 9.200 3 11 4 12 5.700z" fill="{RED}"/></g></g>
<g ref="{H("ref.dHer")}"><circle r="9.500" fill="{PINK}" stroke="#fff" stroke-width="3.500"/></g><g ref="{H("ref.dHis")}"><circle r="9.500" fill="{RED}" stroke="#fff" stroke-width="3.500"/></g></g></g></svg>'''

def fold(cls, body): return f'<div class="{H(cls)}"><div>{body}</div></div>'
def key(c, t): return f'<span style="display: inline-flex; align-items: center; gap: 6px"><span style="width: 10px; height: 10px; border-radius: 50%; background: {c}"></span>{t}</span>'
def facts(*f): return '<div class="facts num">' + "".join(f"<div><b>{a}</b><span>{b}</span></div>" for a, b in f) + "</div>"
def spend(i): return f'''<div class="spend"><label><span><i class="own"></i>You spent</span><span class="cash num">₱<input type="text" inputmode="decimal" autocomplete="off" placeholder="0" aria-label="You spent" data-i="{i}" value="{H(f"sp.m{i}")}" onChange="{H("cash")}"></span></label><div><span><i class="their"></i>{H("otherSpent")}</span><span class="cash num">{H(f"sp.t{i}")}</span></div></div>'''
def stop(i, time, name, note, who, body): return f'''<li><button type="button" class="{H(f"now.s{i}")}" data-stop="{i}" onClick="{H("tapStop")}"><span class="pt {who}"></span><span style="flex: 1; min-width: 0"><strong style="display: block; font-weight: 700; line-height: 1.35">{name}</strong><span class="mut">{note}</span></span><span class="num" style="text-align: right"><time class="mut" style="display: block; font-weight: 650">{time}</time><span class="amt">{H(f"sp.a{i}")}</span></span></button>{fold(f"open.s{i}", body)}</li>'''
bars = '<div style="display: flex; align-items: flex-end; gap: 10px; padding: 0 10px 14px 40px" role="img" aria-label="Last five stays in minutes: 60, 75, 52, 90, 48">' + "".join(f'<span class="mut num" style="flex: 1; text-align: center; font-weight: 650">{m}<span style="display: block; height: {m//2}px; border-radius: 9px; background: {"var(--ac)" if m == 48 else "var(--altb)"}"></span>{d}</span>' for d, m in (("4","60"),("9","75"),("12","52"),("20","90"),("23","48")) for m in [int(m)]) + '</div>'
def pic(n, art, label): return f'<button type="button" class="phb" data-n="{n}" onClick="{H("photo")}" aria-label="Open photo: {label}">{art}</button>'
ph = lambda f: re.sub(r'style="[^"]*"', 'class="ph"', f(""), count=1)
RIV, NOO, MAL = ph(river), ph(noodles), ph(mall)

ASK = fold("askCls", f'<div class="card" style="display: flex; align-items: center; gap: 8px">{If("asking", f"""<span style="flex: 1; min-width: 0; font-weight: 700">Right name?</span><button type="button" class="btn" onClick="{H("rename")}">Rename</button><button type="button" class="btn pri" onClick="{H("yes")}">Yes</button>""")}{If("naming", f"""<input type="text" aria-label="Place name" value="{H("name")}" onChange="{H("type")}" style="flex: 1; min-width: 0; height: 44px; padding: 0 14px; border: 2px solid var(--ac); border-radius: 22px; background: #fff; color: var(--ink); font: 600 16px Figtree, sans-serif"><button type="button" class="btn pri" onClick="{H("yes")}">Save</button>""", False)}</div>')
DAY = f'''<section class="{H("dayCls")}" aria-label="Day"><button type="button" class="grip" aria-label="Expand or shrink the day" aria-expanded="{H("tall")}" onClick="{H("grip")}" onPointerDown="{H("gDown")}" onPointerMove="{H("gMove")}" onPointerUp="{H("gUp")}"><i></i></button>
<div class="scroll" ref="{H("ref.scroll")}"><h1 class="h1">{H("title")}</h1>
<div style="display: flex; align-items: center; gap: 12px"><button type="button" class="play" onClick="{H("play")}" aria-label="Play or pause the day">{If("idle", ic("play",24))}{If("playing", ic("pause",24,"currentColor",3), False)}</button><input ref="{H("ref.rng")}" class="rng" type="range" min="0" max="100" step="0.500" aria-label="Move through the day" onChange="{H("seek")}"><span ref="{H("ref.time")}" class="num" style="width: 44px; text-align: right; font-weight: 750">8:21</span></div>
<div style="display: grid; grid-template-columns: 1.500fr 1fr 1fr; gap: 8px; height: 86px">{pic(0,RIV,"evening by the river")}{pic(1,NOO,"noodles")}{pic(2,MAL,"the mall")}</div>
<div class="num" style="display: grid; gap: 4px; font-size: 14px; font-weight: 700"><span style="display: flex; gap: 14px">{key(RED, H("you"))}{key(PINK, H("other"))}</span><div style="display: flex; justify-content: space-between; gap: 8px"><span class="mut">3 h 13 min out, 24 km</span><span aria-live="polite">{H("daySpent")}</span></div></div>
<ol style="display: flex; flex-direction: column; gap: 4px; margin: -6px -10px 0">
{stop(0,"12:05",H("lunch"),"Stayed 40 min","her",facts(("40 min","stayed"),("5 min","walk"),("400 m","from work")) + spend(0))}
{stop(1,"5:08",H("left"),"26 min drive","",facts(("26 min","drive"),("8.2 km","to the office"),("Usual","route")))}
{stop(2,"5:34",H("pick"),"Together from here","us",facts(("19","pickups this month"),("5:34","usual time"),("2 h 47","together")) + spend(2))}
{stop(3,"6:02","Riverside Mall","Stayed 48 min","us",facts(("48 min","stayed"),("28 min","drive, 9.4 km"),("8 visits","this month")) + spend(3) + '<p class="mut" style="padding: 0 10px 8px 40px">You usually stay 1 h 5 min</p>' + bars)}
{stop(4,"7:05",H("name"),"Stayed 55 min","us",facts(("55 min","stayed"),("15 min","drive, 2.1 km"),("First","visit")) + spend(4)).replace("</li>", ASK + "</li>")}
{stop(5,"8:21","Home","21 min drive","us",facts(("21 min","drive"),("4.3 km","from dinner"),("5 min","later than usual")))}
</ol></div></section>'''

def route(k, name, m, trips, hole): return f'<button type="button" class="rte" data-r="{k}" aria-pressed="{H(hole)}" onClick="{H("route")}"><span style="display: flex; justify-content: space-between; gap: 8px"><strong style="font-weight: 700">{name}</strong><span class="num"><strong>{m} min</strong> <span class="mut">{trips}</span></span></span><span class="trk"><i style="width: {round(m/33*100)}%"></i></span></button>'
def seg(n, t, bg, fg): return f'<div style="flex: {n} 1 0"><i style="background: {bg}; color: {fg}">{n}</i><span class="mut" style="display: block; margin-top: 5px">{t}</span></div>'
HAB = f'''<section class="{H("habCls")}" aria-label="Habits"><button type="button" class="grip" aria-label="Expand or shrink habits" aria-expanded="{H("tall")}" onClick="{H("grip")}" onPointerDown="{H("gDown")}" onPointerMove="{H("gMove")}" onPointerUp="{H("gUp")}"><i></i></button><div class="scroll">
<div style="min-height: 86px"><h1 class="h1">{H("rTitle")}</h1><p class="mut num" style="margin-top: 6px; font-size: 16px">{H("rText")}</p></div>
<div><h2 class="h2" style="margin-bottom: 6px">{H("drives")}</h2><div style="display: flex; flex-direction: column; gap: 2px; margin: 0 -12px">{route("river","River road",21,"4 trips","rR")}{route("usual","Usual way",26,"14 trips","rU")}{route("highway","Highway",33,"1 trip","rH")}</div></div>
<div><h2 class="h2">{H("wkTitle")}</h2><p class="mut num" style="margin: 3px 0 10px">{H("wkText")}</p><div class="wk num" role="img" aria-label="{H("wkText")}">{"".join(f'<span class="{H(f"wk.c{i}")}"><b>{H(f"wk.v{i}")}</b><i style="height: {H(f"wk.h{i}")}"></i>{d}</span>' for i, d in enumerate(("Mon","Tue","Wed","Thu","Fri","Sat","Sun")))}</div><button type="button" class="btn" style="margin-top: 12px" onClick="{H("byDate")}">See by date</button></div>
<div class="card"><h2 class="h2">Something different?</h2><p class="mut" style="margin: 3px 0 12px">Olive Park is 6 min off your way home.</p><div style="display: flex; flex-wrap: wrap; gap: 8px"><button type="button" class="btn pri" onClick="{H("showPark")}">{H("parkTxt")}</button><a class="btn" href="https://www.google.com/maps/search/?api=1&amp;query=park">Directions</a></div></div>
<div><h2 class="h2" style="margin-bottom: 10px">Where evenings went</h2><div class="seg">{seg(8,"Malls","var(--s1)","var(--on)")}{seg(6,"Groceries","var(--s2)","var(--s2on)")}{seg(5,"Food","var(--s3)","#fff")}{seg(3,"Parks","var(--s4)","var(--s4on)")}</div></div>
</div></section>'''

pd = {5:RIV,6:NOO,12:MAL,13:RIV,18:NOO,20:MAL,23:RIV}
cells = "<span></span>" + "".join(f'<button type="button" class="{H(f"d.d{i}")}" data-d="{i}" onClick="{H("pickDay")}" aria-label="{i} December">{pd[i]+f"<b>{i}</b>" if i in pd else f"<b class=pl>{i}</b>"}<em>{H(f"m.d{i}")}</em></button>' for i in range(1,24)) + "".join(f'<span class="mut" style="display: grid; place-items: center; aspect-ratio: 1">{i}</span>' for i in range(24,32))
chip = lambda f, t, h: f'<button type="button" class="chip" data-f="{f}" aria-pressed="{H(h)}" onClick="{H("find")}">{t}</button>'
thumb = lambda h, a: If(h, f'<span class="swap" style="flex: none; width: 88px; height: 88px">{a}</span>', h == "mRiv")
MEM = f'''<section class="{H("memCls")}" aria-label="Memories"><div class="scroll" style="padding-top: 26px; gap: 14px"><h1 class="h1" style="font-size: 32px">December</h1>
<div><div style="display: flex; gap: 8px">{chip("noodles","Noodles","fN")}{chip("river","River","fR")}{chip("mall","Mall","fM")}{chip("spent","Spent","fS")}</div><p class="mut" style="margin-top: 8px" aria-live="polite">{H("found")}</p></div>
<div class="{H("calCls")}">{"".join(f'<span class="mut" style="font-size: 12px; font-weight: 700">{x}</span>' for x in ("Mon","Tue","Wed","Thu","Fri","Sat","Sun"))}{cells}</div>
<div class="card" style="display: flex; align-items: center; gap: 14px; min-height: 116px">{thumb("mRiv",RIV)}{thumb("mNoo",NOO)}{thumb("mMal",MAL)}<div style="flex: 1; min-width: 0"><span class="mut">{H("memDate")}</span><strong style="display: block; font-size: 18px; line-height: 1.25">{H("memTitle")}</strong><span class="num" style="display: block; margin-top: 3px; font-weight: 700">{H("memSpent")}</span>{If("is23", f'<button type="button" onClick="{H("goDay")}" style="min-height: 44px; color: var(--act); font-weight: 700">Open this day</button>')}</div></div>
</div></section>'''

NAV = f'<nav class="nav glass lens" aria-label="Main"><span class="{H("dropCls")}" aria-hidden="true"><i></i></span>' + "".join(f'<button type="button" aria-pressed="{H(h)}" onClick="{H(g)}">{ic(k)}<span>{l}</span></button>' for k, l, h, g in (("day","Day","tDay","goDay"),("habits","Habits","tHab","goHab"),("memories","Memories","tMem","goMem"))) + '</nav>'
TOP = f'''<div class="{H("topCls")}"><div style="display: flex; align-items: center; gap: 8px"><button type="button" onClick="{H("goMem")}" aria-label="Other days" style="width: 44px; height: 44px; display: grid; place-items: center">{ic("left")}</button><strong style="flex: 1; font-size: 16px">Wed 23 December</strong><button type="button" onClick="{H("island")}" aria-expanded="{H("isl")}" class="chipw" style="display: flex; align-items: center; gap: 7px; min-height: 44px; padding: 0 14px; border-radius: 24px; font-size: 14px; font-weight: 700"><span class="dot"></span>{H("status")}</button></div>{fold("islCls", f'<div style="display: flex; align-items: center; gap: 12px; padding: 10px 8px 8px 14px"><p style="flex: 1; font-size: 14px">{H("statusLong")}</p><button type="button" class="btn pri" onClick="{H("pause")}">{H("pauseTxt")}</button></div>')}</div>'''
VIEW = f'''<div class="{H("viewCls")}" role="dialog" aria-label="Photo"><div class="fr"><div class="{H("strip")}">{RIV}{NOO}{MAL}</div></div><div class="glass" style="display: flex; align-items: center; gap: 10px; width: 100%; max-width: 560px; margin: 0 auto; padding: 8px 8px 8px 18px; border-radius: 32px"><strong style="flex: 1; min-width: 0; font-size: 17px">{H("cap")}</strong><button type="button" class="btn" aria-label="Next photo" onClick="{H("next")}">{ic("next")}</button><button type="button" class="btn" aria-label="Close photo" onClick="{H("close")}">{ic("x")}</button></div></div>'''
opt = lambda i, t, d, h, g: f'<button type="button" class="opt glass lens" aria-pressed="{H(h)}" onClick="{H(g)}"><span style="color: var(--act)">{ic(i,24)}</span><span style="flex: 1; min-width: 0"><strong style="display: block; font-size: 16px">{t}</strong><span class="mut">{d}</span></span><span class="tick">{ic("check",18,"currentColor",3)}</span></button>'
SETUP = f'''<div class="{H("setCls")}" style="background: var(--veil); backdrop-filter: blur(14px) saturate(1.500)"><svg viewBox="0 0 24 24" role="img" aria-label="A heart, half red and half pink, that completes as you set up" style="width: 128px; height: 128px; align-self: center; overflow: visible"><path d="{HEART}" fill="none" stroke="#fff" stroke-width="2.300" opacity=".8"/><g class="hrt"><path class="half" pathLength="1" stroke="{RED}" d="M12 21C5 15.500 2 12 2 8.200 2 5.200 4.300 3 7.200 3 9.200 3 11 4 12 5.700"/><path class="half" pathLength="1" stroke="{PINK}" d="M12 21C19 15.500 22 12 22 8.200 22 5.200 19.700 3 16.800 3 14.800 3 13 4 12 5.700"/></g></svg>
<div style="text-align: center"><h1 style="font-size: 36px; line-height: 1.08; font-weight: 800; letter-spacing: -.035em">Set up once.<br>Then just live.</h1></div>
<div style="display: flex; gap: 10px"><button type="button" class="sw glass lens" aria-pressed="{H("red")}" onClick="{H("beRed")}"><i style="background: {RED}"></i>I’m red</button><button type="button" class="sw glass lens" aria-pressed="{H("pink")}" onClick="{H("bePink")}"><i style="background: {PINK}"></i>I’m pink</button></div>
<div style="display: flex; flex-direction: column; gap: 10px">{opt("link","Pair your phones","Only you two can see this","oP","fP")}{opt("pin","Location","Used only while you travel","oL","fL")}{opt("memories","Photos","From your normal camera app","oG","fG")}</div>
<div style="margin-top: auto; text-align: center"><button type="button" class="btn pri" style="width: 100%; min-height: 58px; border-radius: 29px; font-size: 17px" onClick="{H("begin")}">{H("startTxt")}</button><p class="mut" style="margin-top: 12px">Either of you can pause it at any time.</p></div></div>'''

FONTS = '<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Figtree:wght@400..900&display=swap">'
def write(name, title, w, h, body, js, css=CSS):
    css = css.replace("\n\n", "\n")
    props = json.dumps({"$preview": {"width": w, "height": h}})
    open(f"project/{name}.dc.html", "w", encoding="utf-8", newline="\n").write(f'''<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>{title}</title>
<script src="./support.js"></script>
</head>
<body>
<x-dc>
<helmet>
{FONTS}
<style>
{css}</style>
</helmet>
{body}
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{props}'>
{js}</script>
</body>
</html>
''')
    open(f"preview/{name}.html", "w", encoding="utf-8").write(f'<!doctype html><meta charset="utf-8">{FONTS}<style>{css}</style><div id="r"></div><template id="t">{body}</template><script src="shim.js"></script><script>{js}\nmount(Component);</script>')
def app(name, title, who, start, win=False):
    js = JS.replace("%%START%%", start).replace("%%WHO%%", who).replace("%%WIN%%", "true" if win else "false")
    write(name, title, 1280 if win else 390, 800 if win else 844, f'<div class="{H("root")}">{world(win)}{TOP}{DAY}{HAB}{MEM}{NAV}{VIEW}{"" if win else SETUP}</div>', js)
for pre, who, whose in (("","red","Your"),("Her","pink","Her")):
    app(pre+"App", whose+" app", who, "day"); app(pre+"Habits2", whose+" habits", who, "habits"); app(pre+"Memories2", whose+" memories", who, "memories"); app(pre+"Setup2", whose+" setup", who, "setup"); app(pre+"Windows2", whose+" Windows app", who, "day", True)

# phone notification, and photo sorting for when gallery access is off
SM = '''class Component extends DCLogic {
  constructor(props) { super(props); this.state = { loc: false, no: false, paused: false, a: true, b: true, c: true }; }
  componentDidMount() { this.lens(); }
  componentWillUnmount() { clearTimeout(this.sizing); if (this.seeSize) this.seeSize.disconnect(); }
%%LENS%%  renderVals() {
    const s = this.state, n = [s.a, s.b, s.c].filter(Boolean).length, f = (k) => () => this.setState({ [k]: !s[k] });
    return { recTitle: s.paused ? 'Recording is paused' : 'Recording your trip', recTxt: s.paused ? 'Nothing is saved until you resume.' : 'Started when you drove off.', recBtn: s.paused ? 'Resume' : 'Pause', pause: f('paused'),
      offTitle: s.loc ? 'Recording your trip' : s.no ? 'Not recording this trip' : 'Looks like you’re travelling', offTxt: s.loc ? 'Location is on. Drive safely.' : s.no ? 'We’ll ask again next time.' : 'Turn on location to save it?', askCls: 'fold' + (s.loc || s.no ? '' : ' open'), turn: f('loc'), nope: f('no'),
      a: s.a, b: s.b, c: s.c, ta: f('a'), tb: f('b'), tc: f('c'), label: n === 0 ? 'Skip photos' : n === 1 ? 'Add 1 photo' : 'Add ' + n + ' photos' };
  }
}
'''.replace('%%LENS%%', LENS)
note = lambda t, d, b: f'<div class="glass lens note" style="padding: 16px; border-radius: 28px"><div style="display: flex; gap: 14px; align-items: center"><svg width="36" height="36" viewBox="0 0 24 24" aria-hidden="true"><path d="{HEART}" fill="{RED}"/></svg><div><strong style="display: block; font-size: 17px; line-height: 1.3">{t}</strong><span class="mut" style="font-size: 15px">{d}</span></div></div>{b}</div>'
back = world(False).replace(H("mapCls"), "map m-day").replace(f'style="transform: {H("cam")}"', 'style="transform: translate(195px,520px) scale(1.500) translate(-200px,-205px)"')
back = re.sub(r'<g class="(habl|dayl)">.*?(?=<g class="dayl">|</g></svg>$)', '', back, flags=re.S)
def travel(name, cls):
    HC = PINK if "pink" in cls else RED
    note = lambda t, d, b: f'<div class="glass lens note" style="padding: 16px; border-radius: 28px"><div style="display: flex; gap: 14px; align-items: center"><svg width="36" height="36" viewBox="0 0 24 24" aria-hidden="true"><path d="{HEART}" fill="{HC}"/></svg><div><strong style="display: block; font-size: 17px; line-height: 1.3">{t}</strong><span class="mut" style="font-size: 15px">{d}</span></div></div>{b}</div>'
    write(name,"Travel notification",390,844,f'''<div class="app phone {cls}">{back}<div style="position: absolute; inset: 0; padding: 72px 16px 28px; display: flex; flex-direction: column; gap: 30px"><div style="text-align: center"><div style="font-size: 88px; line-height: 1; font-weight: 750; letter-spacing: -.045em">5:12</div><div style="margin-top: 6px; font-size: 17px; font-weight: 650">Wednesday 23 December</div></div>
<div><p style="margin: 0 0 10px 8px; font-weight: 700">Normally, nothing to tap</p>{note(H("recTitle"),H("recTxt"),f'<button type="button" class="btn" style="width: 100%; margin-top: 14px" onClick="{H("pause")}">{H("recBtn")}</button>')}</div>
<div><p style="margin: 0 0 10px 8px; font-weight: 700">If your phone’s location is off</p>{note(H("offTitle"),H("offTxt"),fold("askCls", f'<div style="display: flex; gap: 8px; padding-top: 14px"><button type="button" class="btn pri" style="flex: 1; box-shadow: none" onClick="{H("turn")}">Turn on</button><button type="button" class="btn" style="flex: 1" onClick="{H("nope")}">Not now</button></div>'))}</div></div></div>''', SM)
travel("Travel2",""); travel("HerTravel2","pink")
sel = lambda k, a, l: f'<button type="button" class="opt" aria-pressed="{H(k)}" aria-label="{l}" onClick="{H("t"+k)}" style="position: relative; height: 164px; padding: 0"><span style="position: absolute; inset: 0">{a}</span><span class="tick" style="position: absolute; right: 10px; top: 10px; box-shadow: 0 0 0 2px #fff">{ic("check",18,"currentColor",3)}</span></button>'
grp = lambda t, d, b: f'<div class="glass lens note" style="padding: 14px; border-radius: 30px"><div style="display: flex; justify-content: space-between; padding: 0 4px 10px"><h2 class="h2">{t}</h2><span class="mut num">{d}</span></div><div style="display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 8px">{b}</div></div>'
write("Photos2","Sorted photos",390,844,f'''<div class="app phone">{back}<div style="position: absolute; inset: 0; padding: 40px 18px 28px; display: flex; flex-direction: column; gap: 16px; background: var(--veil)"><div style="padding: 0 4px"><h1 class="h1" style="font-size: 32px">3 photos, sorted</h1><p class="mut" style="margin-top: 6px; font-size: 16px">Tap one to leave it out.</p></div>{grp("Riverside Mall","6:02 to 6:50",sel("a",MAL,"Mall photo"))}{grp("Noodle shop","7:05 to 8:00",sel("b",NOO,"Noodles photo")+sel("c",RIV,"River photo"))}<div style="margin-top: auto; text-align: center"><a class="btn pri" style="width: 100%; min-height: 58px; border-radius: 29px; font-size: 17px; color: var(--on)" href="App.dc.html">{H("label")}</a><p class="mut" style="margin-top: 12px">With gallery access, this happens by itself.</p></div></div></div>''', SM)

def icon(cls, bg, fg, name): return f'<div class="app {cls}" style="flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 14px"><span style="width: 116px; height: 116px; border-radius: 34px; display: grid; place-items: center; background: linear-gradient(145deg, rgba(255,255,255,.38), transparent 55%), {bg}; box-shadow: inset 0 2px 2px rgba(255,255,255,.7), 0 14px 30px var(--glow)"><svg width="66" height="66" viewBox="0 0 24 24" aria-hidden="true"><path d="{HEART}" fill="{fg}"/></svg></span><strong style="font-size: 16px">{name}</strong></div>'
write("Icons2","App icons",390,844,f'<div style="width: 390px; height: 844px; display: flex; flex-direction: column">{icon("",RED,"#fff","On your phone")}{icon("pink",PINK,"#fff","On her phone")}</div>', "class Component extends DCLogic { renderVals() { return {}; } }\n")

open("preview/shim.js","w").write(r'''
class DCLogic{constructor(p){this.props=p;this.state={}}setState(o){this.state={...this.state,...o};this._r&&this._r()}forceUpdate(){this._r()}}
const errs=[];addEventListener('error',e=>errs.push(e.message));window.errs=errs;
function mount(C){const c=new C({}),root=document.getElementById('r'),B=[];window.cmp=c;
const get=(v,p)=>{p=p.trim();if(p==='true')return true;if(p==='false')return false;const x=p.split('.').reduce((a,k)=>a==null?a:a[k],v);if(x===undefined)errs.push('missing '+p);return x};
const fill=(v,s)=>s.replace(/\{\{([^}]*)\}\}/g,(_,p)=>get(v,p));
function walk(src,par,ns,B){for(const n of src.childNodes){if(n.nodeType===3){const t=document.createTextNode(n.data);par.appendChild(t);if(n.data.includes('{{'))B.push(v=>{const x=fill(v,n.data);if(t.data!==x)t.data=x})}
else if(n.nodeType===1){if(n.localName==='sc-if'){const mark=document.createComment('');par.appendChild(mark);const e=n.getAttribute('value').match(/\{\{(.*)\}\}/)[1];let live=null;B.push(v=>{if(get(v,e)){if(!live){const f=document.createDocumentFragment(),b=[];walk(n,f,ns,b);live={k:[...f.childNodes],b};mark.after(f)}live.b.forEach(x=>x(v))}else if(live){live.k.forEach(x=>x.remove());live=null}});continue}
const el=n.cloneNode(false);for(const a of [...n.attributes]){const m=a.value.match(/^\{\{([^}]*)\}\}$/);if(a.name==='ref'){el.removeAttribute('ref');B.push((d=>v=>{if(!d){d=1;get(v,m[1])(el)}})(0))}
else if(/^on/.test(a.name)){el.removeAttribute(a.name);let h;let ev=a.name.slice(2);if(ev==='change')ev='input';el.addEventListener(ev,e=>h(e));B.push(v=>{h=get(v,m[1])})}
else if(a.value.includes('{{')){B.push((o=>v=>{const x=fill(v,a.value);if(x!==o){o=x;if(a.name==='value')el.value=x;else el.setAttribute(a.name,x)}})(null))}}
par.appendChild(el);walk(n,el,ns,B)}}}
walk(document.getElementById('t').content,root,0,B);c._r=()=>{const v=c.renderVals();B.forEach(b=>b(v))};c._r();c.componentDidMount&&c.componentDidMount()}
''')
row = lambda ns: "".join(f'<iframe src="{n}.html" width=390 height=844 style="border:0"></iframe>' for n in ns)
open("preview/glass.html","w").write('<body style="margin:0;background:#888;display:flex;flex-wrap:wrap;gap:20px">'+row(("App","Habits2","Memories2","Setup2","Travel2","HerApp","HerHabits2","HerMemories2","HerSetup2","HerTravel2")))
open("preview/more.html","w").write('<body style="margin:0;background:#888;display:flex;gap:20px">'+row(("Icons2","Photos2"))+'<iframe src="Windows2.html" width=1280 height=800 style="border:0"></iframe><iframe src="HerWindows2.html" width=1280 height=800 style="border:0"></iframe>')
c=json.load(open("project/canvas.json",encoding="utf-8"))
old=[k for k in c["boards"] if c["boards"][k].get("page")=="glass"]
for k in old: del c["boards"][k]
new=[]
def put(n,t,x,y,w=390,h=844,play=True):
    b={"x":x,"y":y,"w":w,"h":h,"title":t,"page":"glass","is_interactive":play}
    b.update({"expand":"fill"} if w>1000 else {"radius":40}); c["boards"][n+".dc.html"]=b; new.append(n+".dc.html")
for p,t,y in (("","Yours",0),("Her","Hers",980)):
    for i,(n,l) in enumerate((("App","Day (press play)"),("Habits2","Habits"),("Memories2","Memories"),("Setup2","Setup"),("Travel2","Notification"))): put(p+n,f"{t}: {l}",i*470,y)
put("Photos2","No gallery access: pick, it sorts",2350,0); put("Icons2","App icons",2350,980,play=False)
put("Windows2","Yours: Windows",0,1960,1280,800); put("HerWindows2","Hers: Windows",1360,1960,1280,800)
c["order"]=new+[o for o in c["order"] if o not in old and o not in new]
c["pages"][0]["name"]="Red app and pink app"
json.dump(c,open("project/canvas.json","w",encoding="utf-8"),indent=1)
