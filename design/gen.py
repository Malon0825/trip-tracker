import json, os, re, sys
root = sys.argv[1]
P = os.path.join(root, "project"); os.makedirs(P, exist_ok=True)
R = os.path.join(root, "preview"); os.makedirs(R, exist_ok=True)

INK, MUTED, BG, LINE = "#1b1a2b", "#5b5a70", "#f3f3f8", "#e3e2ec"
HIM, HER, US = "#2360c5", "#b9481a", "#6a3da3"
USSOFT, HIMSOFT, HERSOFT = "#efe8f8", "#e6eefb", "#fbeae2"
SHADOW = "0 1px 2px rgba(27,26,43,.06), 0 8px 24px rgba(27,26,43,.07)"
GLASS = "background: rgba(255,255,255,.9); backdrop-filter: blur(18px) saturate(1.4); box-shadow: 0 2px 6px rgba(27,26,43,.08), 0 18px 44px rgba(27,26,43,.14)"
FONT = "font-family: Figtree, system-ui, sans-serif"

ICON = {
 "day": '<circle cx="6" cy="18" r="2.5"/><circle cx="18" cy="6" r="2.5"/><path d="M8.5 18H15a3.5 3.5 0 0 0 0-7H9a3.5 3.5 0 0 1 0-7h6"/>',
 "habits": '<path d="M4 19V11M10 19V5M16 19v-6M21 19H3"/>',
 "memories": '<rect x="3" y="4" width="18" height="16" rx="3"/><path d="M3 16l5-5 5 5 3-3 5 5"/><circle cx="15.5" cy="9" r="1.2"/>',
 "pause": '<path d="M9 6v12M15 6v12"/>',
 "check": '<path d="M5 12.5l4.5 4.5L19 7.5"/>',
 "pin": '<path d="M12 21s7-6.2 7-11.5A7 7 0 0 0 5 9.500C5 14.800 12 21 12 21z"/><circle cx="12" cy="9.500" r="2.300"/>',
 "link": '<path d="M9 15l6-6M10 7l2-2a4 4 0 0 1 6 6l-2 2M14 17l-2 2a4 4 0 0 1-6-6l2-2"/>',
 "search": '<circle cx="11" cy="11" r="6.500"/><path d="M16 16l4.500 4.500"/>',
 "left": '<path d="M14.500 6l-6 6 6 6"/>', "right": '<path d="M9.500 6l6 6-6 6"/>',
}
def ic(n, s=22, c="currentColor", w=2):
    return f'<svg width="{s}" height="{s}" viewBox="0 0 24 24" fill="none" stroke="{c}" stroke-width="{w}" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">{ICON[n]}</svg>'

def stop(x, y, c, label, dx=12, dy=4, anchor="start"):
    return (f'<circle cx="{x}" cy="{y}" r="7.500" fill="#fff" stroke="{c}" stroke-width="4"/>'
            f'<text x="{x+dx}" y="{y+dy}" text-anchor="{anchor}" font-size="12.500" font-weight="700" fill="{INK}" stroke="#fff" stroke-width="4" paint-order="stroke" font-family="Figtree, sans-serif">{label}</text>')

def city(style):
    roads = "M-20 96H420M-20 168H420M-20 236H420M-20 312H420M48 -20V420M128 -20V420M206 -20V420M284 -20V420M352 -20V420"
    return f'''<svg viewBox="0 0 390 390" preserveAspectRatio="xMidYMid slice" role="img" aria-label="Map of the day. Your route and hers meet at her office and continue as one line." style="{style}">
<rect x="-400" y="-400" width="1200" height="1200" fill="#e9e9f1"/>
<path d="M-400 372C-60 350 60 392 170 362S330 262 420 270S640 250 800 210" fill="none" stroke="#c4d9ee" stroke-width="40"/>
<rect x="136" y="176" width="62" height="52" rx="8" fill="#d2e6d3"/>
<path d="{roads}M-400 96H-20M-400 168H-20M-400 236H-20M420 96H800M420 168H800" stroke="#fff" stroke-width="9" fill="none"/>
<path d="M-400 28L800 148" stroke="#fff" stroke-width="13" fill="none"/>
<path d="M48 312V168H128V96H284" fill="none" stroke="{HIM}" stroke-width="6" stroke-linecap="round" stroke-linejoin="round"/>
<path d="M352 168V96H290" fill="none" stroke="{HER}" stroke-width="6" stroke-linecap="round" stroke-linejoin="round"/>
<path d="M284 96V236H206V312H48" fill="none" stroke="{US}" stroke-width="9" stroke-linecap="round" stroke-linejoin="round"/>
{stop(48,312,US,"Home",0,26,"middle")}{stop(352,168,HER,"Lunch",0,26,"middle")}{stop(284,96,US,"Her office",0,-16,"middle")}{stop(284,236,US,"Riverside Mall",-14,22,"middle")}{stop(206,312,US,"Noodle shop",0,26,"middle")}
</svg>'''

def noodles(st): return f'''<svg viewBox="0 0 120 100" preserveAspectRatio="xMidYMid slice" role="img" aria-label="Sample photo: a bowl of noodles" style="{st}"><rect width="120" height="100" fill="#7c3a22"/><circle cx="60" cy="54" r="38" fill="#f7f1e6"/><circle cx="60" cy="54" r="30" fill="#d98a35"/><path d="M36 52q8-9 16 0t16 0 16 0M38 62q8-9 16 0t16 0 12 0M42 43q7-7 14 0t14 0 10 0" stroke="#f8dfa0" stroke-width="4" fill="none" stroke-linecap="round"/><circle cx="72" cy="46" r="8" fill="#fff"/><circle cx="72" cy="46" r="4" fill="#f2a51f"/><path d="M84 6L58 48M94 10L64 50" stroke="#2d1a12" stroke-width="3.500" stroke-linecap="round"/></svg>'''
def river(st): return f'''<svg viewBox="0 0 120 100" preserveAspectRatio="xMidYMid slice" role="img" aria-label="Sample photo: evening by the river" style="{st}"><rect width="120" height="100" fill="#3b3268"/><rect y="34" width="120" height="26" fill="#a4507c"/><rect y="48" width="120" height="14" fill="#e78a5a"/><circle cx="78" cy="56" r="11" fill="#ffd58a"/><rect y="60" width="120" height="40" fill="#29315f"/><path d="M66 68h26M70 76h17M74 84h10" stroke="#ffd58a" stroke-width="3" stroke-linecap="round"/><path d="M0 60V44h10v-8h10v24zM24 60V48h12v12z" fill="#201c3d"/><path d="M38 100V84a5 5 0 0 1 10 0v16zM49 100V86a5 5 0 0 1 10 0v14z" fill="#14122a"/><circle cx="43" cy="75" r="5" fill="#14122a"/><circle cx="54" cy="77" r="5" fill="#14122a"/></svg>'''
def mall(st): return f'''<svg viewBox="0 0 120 100" preserveAspectRatio="xMidYMid slice" role="img" aria-label="Sample photo: inside the mall" style="{st}"><rect width="120" height="100" fill="#cfdcec"/><path d="M0 0L42 34V70L0 100zM120 0L78 34V70l42 30z" fill="#8fa9c9"/><rect x="42" y="34" width="36" height="36" fill="#f8f3df"/><path d="M0 100l42-30h36l42 30z" fill="#e8ebf2"/><path d="M8 28l24 14v24L8 80zM112 28L88 42v24l24 14z" fill="#fbe2b0"/><path d="M60 0v20M50 20h20" stroke="#c0392b" stroke-width="4"/><circle cx="60" cy="25" r="6" fill="#c0392b"/></svg>'''

def nav(active):
    out = []
    for key, label, href in (("day","Day","Main.dc.html"),("habits","Habits","Habits.dc.html"),("memories","Memories","Memories.dc.html")):
        on = key == active
        out.append(f'<a href="{href}" {"aria-current=\"page\"" if on else ""} style="flex: 1; min-height: 54px; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 3px; border-radius: 17px; text-decoration: none; font-size: 12px; font-weight: 700; color: {US if on else MUTED}; background: {USSOFT if on else "transparent"}">{ic(key)}<span>{label}</span></a>')
    return f'<nav aria-label="Main" style="position: absolute; left: 12px; right: 12px; bottom: 14px; display: flex; padding: 5px; border-radius: 22px; {GLASS}">{"".join(out)}</nav>'

def page(name, title, w, h, body, script="class Component extends DCLogic { renderVals() { return {}; } }", fluid=False):
    size = "min-height: 100vh; width: 100%" if fluid else f"width: {w}px; height: {h}px; overflow: hidden"
    head = f'<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Figtree:wght@400..900&display=swap">\n<style>\nbody{{margin:0}}\na{{color:{US}}}a:hover{{color:#4d2a7c}}\n</style>'
    inner = f'<div style="position: relative; {size}; box-sizing: border-box; background: {BG}; color: {INK}; {FONT}; font-size: 15px; line-height: 1.45">\n{body}\n</div>'
    props = json.dumps({"$preview": {"width": w, "height": h}})
    open(os.path.join(P, name + ".dc.html"), "w", encoding="utf-8", newline="\n").write(
f'''<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>{title}</title>
<script src="./support.js"></script>
</head>
<body>
<x-dc>
<helmet>
{head}
</helmet>
{inner}
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{props}'>
{script}
</script>
</body>
</html>
''')
    pv = re.sub(r'<sc-if value="\{\{ (?:done|naming|paused) \}\}".*?</sc-if>', '', inner, flags=re.S)
    pv = re.sub(r'</?sc-if[^>]*>|onClick="[^"]*"', '', pv)
    open(os.path.join(R, name + ".html"), "w", encoding="utf-8").write(f'<!doctype html><meta charset="utf-8">{head}{pv}')

def row(time, name, note, c, last=False):
    line = "" if last else f'<span style="position: absolute; left: 5px; top: 20px; bottom: -8px; width: 4px; border-radius: 2px; background: {c}; opacity: .35"></span>'
    return f'<li style="position: relative; display: flex; gap: 14px; min-height: 48px">{line}<span style="flex: none; width: 14px; height: 14px; margin-top: 4px; box-sizing: border-box; border-radius: 50%; border: 4px solid {c}; background: #fff"></span><span style="flex: 1; min-width: 0"><strong style="display: block; font-weight: 700; line-height: 1.35">{name}</strong><span style="display: block; font-size: 13px; color: {MUTED}">{note}</span></span><time style="font-size: 14px; font-weight: 600; color: {MUTED}; font-variant-numeric: tabular-nums">{time}</time></li>'
TIMELINE = '<ol style="list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 6px">' + \
  row("5:08","You left home","26 min drive",HIM) + row("5:34","Picked her up","From here, together",US) + \
  row("6:02",'<a href="Place.dc.html">Riverside Mall</a>',"Stayed 48 min, 1 photo",US) + row("7:05","Noodle shop","Stayed 55 min, 2 photos",US) + row("8:21","Home","",US,True) + '</ol>'
SCRIPT = '''class Component extends DCLogic {
  constructor(props) { super(props); this.state = { step: 'ask', name: 'Noodle shop' }; }
  renderVals() {
    const s = this.state;
    return { ask: s.step === 'ask', naming: s.step === 'naming', done: s.step === 'done', name: s.name,
      type: (e) => this.setState({ name: e.target.value }), rename: () => this.setState({ step: 'naming' }),
      yes: () => this.setState({ step: 'done' }), undo: () => this.setState({ step: 'ask', name: 'Noodle shop' }) };
  }
}'''
PAUSE = '''class Component extends DCLogic {
  constructor(props) { super(props); this.state = { paused: false }; }
  renderVals() {
    return { on: !this.state.paused, paused: this.state.paused, toggle: () => this.setState({ paused: !this.state.paused }) };
  }
}'''
def btn(label, handler, primary):
    st = f"background: {US}; color: #fff" if primary else f"background: {USSOFT}; color: {US}"
    return f'<button type="button" onClick="{{{{ {handler} }}}}" style="min-height: 44px; padding: 0 16px; border: 0; border-radius: 14px; font: inherit; font-weight: 700; cursor: pointer; {st}">{label}</button>'
QUESTION = f'''<sc-if value="{{{{ ask }}}}" hint-placeholder-val="{{{{ true }}}}"><div style="display: flex; align-items: center; gap: 8px; padding: 12px 12px 12px 16px; border-radius: 18px; background: #fff; box-shadow: {SHADOW}"><span style="flex: 1; min-width: 0; font-weight: 650; line-height: 1.35">Noodle shop?</span>{btn("Rename","rename",False)}{btn("Yes","yes",True)}</div></sc-if><sc-if value="{{{{ naming }}}}" hint-placeholder-val="{{{{ false }}}}"><div style="display: flex; gap: 8px; padding: 12px; border-radius: 18px; background: #fff; box-shadow: {SHADOW}"><input type="text" aria-label="Place name" value="{{{{ name }}}}" onChange="{{{{ type }}}}" style="flex: 1; min-width: 0; height: 44px; box-sizing: border-box; padding: 0 12px; border: 1.500px solid {US}; border-radius: 14px; font: inherit; font-size: 16px; color: {INK}">{btn("Save","yes",True)}</div></sc-if><sc-if value="{{{{ done }}}}" hint-placeholder-val="{{{{ false }}}}"><div style="display: flex; align-items: center; gap: 10px; padding: 12px 12px 12px 16px; border-radius: 18px; background: #e3f2e9; color: #1d5c3a">{ic("check")}<span style="flex: 1; font-weight: 650">{{{{ name }}}} saved. I won’t ask again.</span><button type="button" onClick="{{{{ undo }}}}" style="min-height: 44px; padding: 0 12px; border: 0; background: transparent; color: #1d5c3a; font: inherit; font-weight: 700; cursor: pointer">Undo</button></div></sc-if>'''
def key(c, t): return f'<span style="display: inline-flex; align-items: center; gap: 6px"><span style="width: 16px; height: 5px; border-radius: 3px; background: {c}"></span>{t}</span>'
KEYS = f'<div style="display: flex; gap: 14px; font-size: 13px; font-weight: 650">{key(HIM,"You")}{key(HER,"Her")}{key(US,"Together")}</div>'
STORY = "Picked her up at 5:34, then the mall and noodles by the river."
R16 = "display: block; width: 100%; height: 100%; border-radius: 16px"

# 1 Setup
def step(icon, t, d): return f'<li style="display: flex; align-items: center; gap: 14px; padding: 14px 16px; border-radius: 18px; background: #fff; box-shadow: {SHADOW}"><span style="flex: none; width: 44px; height: 44px; border-radius: 14px; background: {USSOFT}; color: {US}; display: grid; place-items: center">{ic(icon)}</span><span style="flex: 1; min-width: 0"><strong style="display: block; font-size: 16px">{t}</strong><span style="font-size: 14px; color: {MUTED}">{d}</span></span><span style="color: #1f7a49">{ic("check",22,"currentColor",2.6)}</span></li>'
page("Setup","Set up once",390,844,f'''<div style="height: 100%; box-sizing: border-box; padding: 56px 20px 28px; display: flex; flex-direction: column; gap: 24px">
<svg viewBox="0 0 350 120" role="img" aria-label="Two lines joining into one" style="width: 100%; height: 120px"><path d="M10 20C110 20 110 60 190 60" fill="none" stroke="{HIM}" stroke-width="9" stroke-linecap="round"/><path d="M10 100C110 100 110 60 190 60" fill="none" stroke="{HER}" stroke-width="9" stroke-linecap="round"/><path d="M190 60H330" stroke="{US}" stroke-width="13" stroke-linecap="round"/><circle cx="190" cy="60" r="11" fill="#fff" stroke="{US}" stroke-width="6"/></svg>
<div><h1 style="margin: 0; font-size: 38px; line-height: 1.08; font-weight: 800; letter-spacing: -.035em">Set up once.<br>Then just live.</h1><p style="margin: 12px 0 0; font-size: 16px; color: {MUTED}">Your days record themselves on both phones.</p></div>
<ul style="list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 12px">{step("link","Pair your phones","Only you two can see this")}{step("pin","Location","Allow all the time")}{step("memories","Photos","From your normal camera app")}</ul>
<div style="margin-top: auto; display: flex; flex-direction: column; gap: 14px; text-align: center"><a href="Main.dc.html" style="display: flex; align-items: center; justify-content: center; min-height: 54px; border-radius: 17px; background: {US}; color: #fff; font-size: 17px; font-weight: 700; text-decoration: none; box-shadow: 0 6px 18px rgba(106,61,163,.32)">Start our diary</a><span style="font-size: 14px; color: {MUTED}">Either of you can pause it at any time.</span></div>
</div>''')

# 2 Day
page("Main","Today",390,970,f'''{city("position: absolute; left: 0; top: 0; width: 390px; height: 400px")}
<div style="position: absolute; left: 12px; right: 12px; top: 14px; display: flex; align-items: center; padding: 4px; border-radius: 20px; {GLASS}"><a href="Memories.dc.html" aria-label="Other days" style="width: 44px; height: 44px; color: {INK}; display: grid; place-items: center">{ic("left")}</a><strong style="flex: 1; text-align: center; font-size: 16px">Today, Wed 23 Dec</strong><button type="button" onClick="{{{{ toggle }}}}" aria-pressed="{{{{ paused }}}}" style="min-width: 44px; height: 44px; padding: 0 12px; border: 0; border-radius: 15px; background: {USSOFT}; color: {US}; font: inherit; font-size: 14px; font-weight: 700; cursor: pointer"><sc-if value="{{{{ on }}}}" hint-placeholder-val="{{{{ true }}}}">Pause</sc-if><sc-if value="{{{{ paused }}}}" hint-placeholder-val="{{{{ false }}}}">Resume</sc-if></button></div>
<main style="position: absolute; left: 0; right: 0; top: 376px; bottom: 0; box-sizing: border-box; padding: 20px 20px 0; border-radius: 26px 26px 0 0; background: {BG}; display: flex; flex-direction: column; gap: 16px"><div style="display: flex; justify-content: space-between; gap: 8px">{KEYS}<span style="font-size: 13px; font-weight: 650; color: {MUTED}">3 h 13 min, 24 km</span></div>
<h1 style="margin: 0; font-size: 25px; line-height: 1.18; font-weight: 800; letter-spacing: -.025em; text-wrap: balance">{STORY}</h1>
<div style="display: grid; grid-template-columns: 1.500fr 1fr 1fr; gap: 8px; height: 104px">{river(R16)}{noodles(R16)}{mall(R16)}</div>
{TIMELINE}</main>
{nav("day")}''', PAUSE)

# 3 One question
page("Question","The only question it asks",390,844,f'''{city("position: absolute; left: 0; top: 0; width: 390px; height: 390px")}
<main style="position: absolute; left: 0; right: 0; bottom: 0; box-sizing: border-box; padding: 24px 20px 100px; border-radius: 26px 26px 0 0; background: {BG}; display: flex; flex-direction: column; gap: 16px"><div><h1 style="margin: 0; font-size: 25px; line-height: 1.18; font-weight: 800; letter-spacing: -.025em">New place tonight</h1><p style="margin: 6px 0 0; color: {MUTED}">7:05 to 8:00, together</p></div>
<div style="display: grid; grid-template-columns: 1fr 1fr; gap: 8px; height: 150px">{noodles(R16)}{river(R16)}</div>
{QUESTION}
<p style="margin: 0; font-size: 14px; color: {MUTED}">Skip it if you like. The day is saved either way.</p></main>
{nav("day")}''', SCRIPT)

# 4 Habits
def bar(name, mins, trips, best):
    c = US if best else "#a9a7bd"
    return f'<div style="display: flex; flex-direction: column; gap: 6px"><div style="display: flex; justify-content: space-between; gap: 8px"><span style="font-weight: 650">{name}</span><span style="font-variant-numeric: tabular-nums"><strong>{mins} min</strong> <span style="color: {MUTED}; font-size: 13px">{trips}</span></span></div><div style="height: 10px; border-radius: 5px; background: {LINE}"><div style="width: {round(mins/33*100)}%; height: 10px; border-radius: 5px; background: {c}"></div></div></div>'
def place(n, t, c): return f'<div style="flex: {n} 1 0; min-width: 0"><div style="height: 40px; border-radius: 10px; background: {c}; color: #fff; display: grid; place-items: center; font-weight: 800">{n}</div><span style="display: block; margin-top: 6px; font-size: 13px; color: {MUTED}">{t}</span></div>'
CARD = f"padding: 18px; border-radius: 20px; background: #fff; box-shadow: {SHADOW}"
page("Habits","Habits",390,880,f'''<div style="padding: 30px 20px 0; display: flex; flex-direction: column; gap: 18px">
<h1 style="margin: 0; font-size: 32px; line-height: 1.1; font-weight: 800; letter-spacing: -.035em">Your last month</h1>
<section style="padding: 20px; border-radius: 22px; background: #2c1a47; color: #fff; display: flex; flex-direction: column; gap: 8px"><h2 style="margin: 0; font-size: 23px; line-height: 1.2; font-weight: 800; letter-spacing: -.02em">Try the river road tomorrow</h2><p style="margin: 0; color: #ddd0ee">It was 5 min quicker on 4 trips.</p></section>
<section style="{CARD}; display: flex; flex-direction: column; gap: 16px"><h2 style="margin: 0; font-size: 18px; font-weight: 750">Picking her up</h2>{bar("River road",21,"4 trips",True)}{bar("Usual way",26,"14 trips",False)}{bar("Highway",33,"1 trip",False)}</section>
<section style="{CARD}"><h2 style="margin: 0 0 14px; font-size: 18px; font-weight: 750">Where evenings went</h2><div style="display: flex; gap: 5px">{place(8,"Malls",US)}{place(6,"Groceries","#2360c5")}{place(5,"Food","#b9481a")}{place(3,"Parks","#2b7350")}</div></section>
<section style="{CARD}; display: flex; flex-direction: column; gap: 12px"><div><h2 style="margin: 0; font-size: 18px; font-weight: 750">Something different?</h2><p style="margin: 4px 0 0; color: {MUTED}">Olive Park is 6 min off your way home. You’ve never stopped there.</p></div><a href="https://www.google.com/maps/search/?api=1&amp;query=park" style="align-self: flex-start; display: inline-flex; align-items: center; gap: 8px; min-height: 44px; padding: 0 16px; border-radius: 14px; background: {USSOFT}; color: {US}; font-weight: 700; text-decoration: none">{ic("pin",20)}Directions</a></section>
</div>{nav("habits")}''')

# 5 Memories
cells = ['<span></span>']
photo = {5:river,6:noodles,12:mall,13:river,18:noodles,20:mall,23:river}
for d in range(1, 32):
    if d in photo:
        cells.append(f'<a href="Main.dc.html" aria-label="{d} December" style="position: relative; display: block; aspect-ratio: 1; border-radius: 12px; overflow: hidden">{photo[d]("display: block; width: 100%; height: 100%")}<span style="position: absolute; left: 4px; top: 4px; min-width: 20px; padding: 0 3px; box-sizing: border-box; border-radius: 7px; background: #fff; color: {INK}; font-size: 12px; font-weight: 750; text-align: center">{d}</span></a>')
    elif d < 23:
        cells.append(f'<a href="Main.dc.html" aria-label="{d} December" style="display: grid; place-items: center; aspect-ratio: 1; border-radius: 12px; background: {USSOFT}; color: {US}; font-weight: 700; text-decoration: none">{d}</a>')
    else:
        cells.append(f'<span style="display: grid; place-items: center; aspect-ratio: 1; color: #6f6e84">{d}</span>')
page("Memories","Memories",390,844,f'''<div style="padding: 30px 20px 0; display: flex; flex-direction: column; gap: 18px">
<h1 style="margin: 0; font-size: 32px; line-height: 1.1; font-weight: 800; letter-spacing: -.035em">December</h1>
<label style="display: flex; align-items: center; gap: 10px; height: 54px; padding: 0 16px; border-radius: 18px; background: #fff; box-shadow: {SHADOW}; color: {MUTED}">{ic("search")}<input type="text" aria-label="Ask about your days" placeholder="When did we last have noodles?" style="flex: 1; min-width: 0; border: 0; outline: 0; background: transparent; font: inherit; font-size: 16px; color: {INK}"></label>
<div style="display: grid; grid-template-columns: repeat(7, minmax(0, 1fr)); gap: 6px; font-size: 14px">{"".join(f'<span style="text-align: center; font-size: 12px; font-weight: 700; color: {MUTED}">{x}</span>' for x in ("Mon","Tue","Wed","Thu","Fri","Sat","Sun"))}{"".join(cells)}</div>
<a href="Main.dc.html" style="display: flex; align-items: center; gap: 14px; padding: 12px; border-radius: 20px; background: #fff; box-shadow: {SHADOW}; color: {INK}; text-decoration: none"><span style="flex: none; width: 92px; height: 92px">{river(R16)}</span><span><span style="display: block; font-size: 14px; color: {MUTED}">One month ago</span><strong style="display: block; font-size: 18px; line-height: 1.25">A long walk by the river, just you two</strong></span></a>
</div>{nav("memories")}''')

# 6 Windows
def rail(k, l, h, on): return f'<a href="{h}" style="display: flex; align-items: center; gap: 10px; min-height: 44px; padding: 0 16px; border-radius: 14px; text-decoration: none; font-weight: 700; color: {US if on else MUTED}; background: {USSOFT if on else "transparent"}">{ic(k)}{l}</a>'
page("Windows","Windows app",1280,800,f'''<div style="display: flex; flex-wrap: wrap; gap: 16px; padding: 16px; box-sizing: border-box; min-height: 100vh">
<section style="position: relative; flex: 999 1 560px; min-width: 0; min-height: 480px; border-radius: 24px; overflow: hidden">{city("position: absolute; inset: 0; width: 100%; height: 100%")}
<nav aria-label="Main" style="position: absolute; left: 16px; top: 16px; display: flex; flex-wrap: wrap; gap: 4px; padding: 5px; border-radius: 20px; {GLASS}">{rail("day","Day","Main.dc.html",True)}{rail("habits","Habits","Habits.dc.html",False)}{rail("memories","Memories","Memories.dc.html",False)}</nav>
<div style="position: absolute; left: 16px; bottom: 16px; padding: 12px 16px; border-radius: 16px; {GLASS}">{KEYS}</div></section>
<main style="flex: 1 1 400px; min-width: 0; padding: 12px 8px; box-sizing: border-box; display: flex; flex-direction: column; gap: 20px"><div style="display: flex; align-items: center; gap: 4px"><strong style="flex: 1; font-size: 16px">Wednesday 23 December</strong><a href="Memories.dc.html" style="display: inline-flex; align-items: center; min-height: 44px; padding: 0 16px; border-radius: 14px; background: #fff; font-weight: 700; text-decoration: none">Other days</a></div>
<h1 style="margin: 0; font-size: 30px; line-height: 1.15; font-weight: 800; letter-spacing: -.03em; text-wrap: balance">{STORY}</h1>
<div style="display: grid; grid-template-columns: 2fr 1fr; grid-template-rows: 112px 112px; gap: 8px"><div style="grid-row: span 2; min-width: 0">{river(R16)}</div>{noodles(R16)}{mall(R16)}</div>
{TIMELINE}</main></div>''', fluid=True)

# 7 Notification
def note(t, d, a, b=None):
    bt = lambda x, on: f'<button type="button" style="flex: 1; min-height: 44px; border: 0; border-radius: 14px; font: inherit; font-weight: 700; background: {US if on else USSOFT}; color: {"#fff" if on else US}">{x}</button>'
    return f'<div style="padding: 16px; border-radius: 22px; background: #fff; color: {INK}"><div style="display: flex; gap: 12px"><span style="flex: none; width: 44px; height: 44px; border-radius: 14px; background: {USSOFT}; color: {US}; display: grid; place-items: center">{ic("day")}</span><div><strong style="display: block; font-size: 17px; line-height: 1.3">{t}</strong><span style="color: {MUTED}">{d}</span></div></div><div style="display: flex; gap: 8px; margin-top: 14px">{bt(a, b is not None)}{bt(b, False) if b else ""}</div></div>'
def cap(t): return f'<p style="margin: 0 0 10px 4px; font-size: 14px; font-weight: 650; color: #d5cbe6">{t}</p>'
page("Travel","Travel notification",390,844,f'''<div style="height: 100%; box-sizing: border-box; padding: 72px 16px 28px; background: #231638; color: #fff; display: flex; flex-direction: column; gap: 32px">
<div style="text-align: center"><div style="font-size: 76px; line-height: 1; font-weight: 700; letter-spacing: -.04em">5:12</div><div style="margin-top: 8px; font-size: 17px; color: #d5cbe6">Wednesday 23 December</div></div>
<div>{cap("Normally, nothing to tap")}{note("Recording your trip","Started when you drove off.","Pause")}</div>
<div>{cap("If your phone’s location is off")}{note("Looks like you’re travelling","Turn on location to save this trip?","Turn on","Not now")}</div>
</div>''')

# 8 Place details
def fact(v, l): return f'<div style="padding: 14px 16px; border-radius: 18px; background: #fff; box-shadow: {SHADOW}"><strong style="display: block; font-size: 22px; line-height: 1.2; font-weight: 800; letter-spacing: -.02em; font-variant-numeric: tabular-nums">{v}</strong><span style="font-size: 14px; color: {MUTED}">{l}</span></div>'
def col(d, m, on=False): return f'<div style="flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: flex-end; gap: 5px; height: 128px"><span style="font-size: 13px; font-weight: 700">{m}</span><span style="width: 100%; max-width: 40px; height: {m}px; max-height: 84px; border-radius: 9px; background: {US if on else "#b9b5cc"}"></span><span style="font-size: 13px; color: {MUTED}">{d}</span></div>'
page("Place","Riverside Mall",390,844,f'''<div style="padding: 20px 20px 0; display: flex; flex-direction: column; gap: 16px">
<a href="Main.dc.html" style="align-self: flex-start; display: inline-flex; align-items: center; gap: 4px; min-height: 44px; padding-right: 12px; font-weight: 700; text-decoration: none">{ic("left")}Wed 23 Dec</a>
<div><h1 style="margin: 0; font-size: 32px; line-height: 1.1; font-weight: 800; letter-spacing: -.035em">Riverside Mall</h1><p style="margin: 6px 0 0; font-size: 16px; color: {US}; font-weight: 650">Together, 6:02 to 6:50</p></div>
<div style="height: 150px">{mall(R16)}</div>
<div style="display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 10px">{fact("48 min","stayed")}{fact("28 min","drive to get here")}{fact("9.4 km","from her office")}{fact("8 visits","this month")}</div>
<section style="{CARD}"><h2 style="margin: 0 0 10px; font-size: 18px; font-weight: 750">You usually stay 1 h 5 min</h2><p style="margin: -6px 0 10px; font-size: 14px; color: {MUTED}">Last 5 visits, in minutes</p><div style="display: flex; gap: 10px">{col("4 Dec",60)}{col("9 Dec",75)}{col("12 Dec",52)}{col("20 Dec",90)}{col("Today",48,True)}</div></section>
</div>''')

# 9 Photos fallback
PICK = '''class Component extends DCLogic {
  constructor(props) { super(props); this.state = { a: true, b: true, c: true }; }
  renderVals() {
    const s = this.state, n = [s.a, s.b, s.c].filter(Boolean).length;
    return { a: s.a, b: s.b, c: s.c, label: n === 0 ? 'Skip photos' : n === 1 ? 'Add 1 photo' : 'Add ' + n + ' photos',
      ta: () => this.setState({ a: !s.a }), tb: () => this.setState({ b: !s.b }), tc: () => this.setState({ c: !s.c }) };
  }
}'''
def pick(k, art, label): return f'<button type="button" onClick="{{{{ t{k} }}}}" aria-pressed="{{{{ {k} }}}}" aria-label="{label}" style="position: relative; display: block; width: 100%; height: 160px; padding: 0; border: 0; background: transparent; cursor: pointer">{art(R16)}<span style="position: absolute; right: 8px; top: 8px; width: 28px; height: 28px; box-sizing: border-box; border-radius: 50%; border: 2px solid #fff; background: rgba(27,26,43,.45)"></span><sc-if value="{{{{ {k} }}}}" hint-placeholder-val="{{{{ true }}}}"><span style="position: absolute; right: 8px; top: 8px; width: 28px; height: 28px; border-radius: 50%; background: {US}; color: #fff; display: grid; place-items: center">{ic("check",18,"currentColor",3)}</span></sc-if></button>'
def group(t, n): return f'<div style="display: flex; justify-content: space-between; margin-bottom: 8px"><h2 style="margin: 0; font-size: 17px; font-weight: 750">{t}</h2><span style="color: {MUTED}; font-size: 14px">{n}</span></div>'
page("Photos","Photos from tonight",390,844,f'''<div style="height: 100%; box-sizing: border-box; padding: 40px 20px 28px; display: flex; flex-direction: column; gap: 22px">
<div><h1 style="margin: 0; font-size: 32px; line-height: 1.1; font-weight: 800; letter-spacing: -.035em">3 photos, sorted</h1><p style="margin: 8px 0 0; font-size: 16px; color: {MUTED}">Placed by time and location. Tap one to leave it out.</p></div>
<section>{group("Riverside Mall","6:02 to 6:50")}<div style="display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 8px">{pick("a",mall,"Mall photo")}</div></section>
<section>{group("Noodle shop","7:05 to 8:00")}<div style="display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 8px">{pick("b",noodles,"Noodles photo")}{pick("c",river,"River photo")}</div></section>
<div style="margin-top: auto; display: flex; flex-direction: column; gap: 14px; text-align: center"><a href="Main.dc.html" style="display: flex; align-items: center; justify-content: center; min-height: 54px; border-radius: 17px; background: {US}; color: #fff; font-size: 17px; font-weight: 700; text-decoration: none; box-shadow: 0 6px 18px rgba(106,61,163,.32)">{{{{ label }}}}</a><span style="font-size: 14px; color: {MUTED}">Allow gallery access and this happens by itself.</span></div>
</div>''', PICK)

boards = {}
x = 0
for n, t, h in (("Setup","1. Set up once",844),("Main","2. Open the app: today is ready",970),("Question","3. The only question it asks",844),("Habits","4. Habits and a change",880),("Memories","5. Look back",844)):
    boards[n + ".dc.html"] = {"x": x, "y": 0, "w": 390, "h": h, "title": t, "is_interactive": True, "radius": 32}
    x += 470
boards["Windows.dc.html"] = {"x": 0, "y": 1120, "w": 1280, "h": 800, "title": "6. Windows app", "is_interactive": True, "expand": "fill"}
for i, (n, t) in enumerate((("Travel","7. When you drive off"),("Place","8. Details of each stop"),("Photos","9. No gallery access? Pick, and it sorts"))):
    boards[n + ".dc.html"] = {"x": 1360 + i*470, "y": 1120, "w": 390, "h": 844, "title": t, "is_interactive": n != "Travel", "radius": 32}
order = ["Main.dc.html"] + [b for b in boards if b != "Main.dc.html"]
json.dump({"v":3,"createdOnFiles":{"v":1,"at":"2026-12-24T00:30:00Z"},"title":"Our days: couple diary app","launch":{"view":"canvas"},"pages":[],"boards":boards,"order":order,"notes":{},"designSystems":[]}, open(os.path.join(P,"canvas.json"),"w"), indent=1)
