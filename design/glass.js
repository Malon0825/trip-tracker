class Component extends DCLogic {
  constructor(props) {
    super(props);
    const start = props.start ?? '%%START%%';
    this.state = { who: props.who ?? '%%WHO%%', setup: start === 'setup', on: start === 'setup' ? [] : ['pair', 'loc', 'pics'], tab: start === 'setup' ? 'day' : start,
      sq: '', tall: false, stop: -1, now: -1, playing: false, paused: false, island: false, ask: 'ask', name: 'Noodle shop', photo: -1, lastPhoto: 0, route: 'river', park: false, sel: 23, find: '', sp: { 0: ['', '180'], 2: ['', ''], 3: ['620', '240'], 4: ['480', ''] } };
    this.p = 100; this.el = {}; this.refs_ = {};
    ['his', 'her', 'us1', 'us2', 'dHis', 'dHer', 'rng', 'time', 'heart', 'sheet', 'scroll'].forEach((k) => { this.refs_[k] = (n) => { this.el[k] = n; }; });
  }
  componentDidMount() { if (this.el.rng) this.el.rng.value = 100; this.paint(100); this.lens(); this.fit = () => this.forceUpdate(); if (%%WIN%%) addEventListener('resize', this.fit); }
  componentWillUnmount() { cancelAnimationFrame(this.raf); clearTimeout(this.wait); clearTimeout(this.sizing); if (this.seeSize) this.seeSize.disconnect(); removeEventListener('resize', this.fit); }
%%LENS%%  at(line, f) {
    let total = 0; const len = [];
    for (let i = 1; i < line.length; i++) { const d = Math.hypot(line[i][0] - line[i - 1][0], line[i][1] - line[i - 1][1]); len.push(d); total += d; }
    let left = total * f;
    for (let i = 0; i < len.length; i++) { if (left <= len[i]) { const k = left / len[i]; return [line[i][0] + (line[i + 1][0] - line[i][0]) * k, line[i][1] + (line[i + 1][1] - line[i][1]) * k]; } left -= len[i]; }
    return line[line.length - 1];
  }
  paint(p) {
    const HIS = [[48,312],[48,168],[128,168],[128,96],[284,96]], HER = [[284,96],[352,96],[352,168]], US = [[284,96],[284,236],[206,236],[206,312],[48,312]];
    // from %, to %, from minute, to minute, shared-route start and end
    const S = [[0,10,720,725],[10,18,765,770],[18,42,1028,1054],[42,58,1054,1082,0,.31],[58,62,1082,1130,.31,.31],[62,76,1130,1145,.31,.65],[76,80,1145,1200,.65,.65],[80,100,1200,1221,.65,1]];
    const i = Math.max(0, S.findIndex((s) => p <= s[1])), s = S[i], f = (p - s[0]) / (s[1] - s[0]), E = this.el;
    let his = HIS[0], her = HER[0], hp = 0, us = 0;
    if (i === 0) her = this.at(HER, f);
    if (i === 1) her = this.at(HER, 1 - f);
    if (i === 2) { hp = f; his = this.at(HIS, f); }
    if (i > 2) { hp = 1; us = s[4] + (s[5] - s[4]) * f; const c = this.at(US, us); his = [c[0] - 6, c[1]]; her = [c[0] + 6, c[1]]; }
    const off = (k, v) => { if (E[k]) { E[k].style.strokeDashoffset = 1 - v; E[k].style.opacity = v > 0 ? 1 : 0; } };
    off('his', hp); off('her', i === 0 ? f : 1); off('us1', us); off('us2', us);
    const put = (k, c) => { if (E[k]) E[k].setAttribute('transform', 'translate(' + c[0] + ' ' + c[1] + ')'); };
    put('dHis', his); put('dHer', her);
    const m = Math.round(s[2] + (s[3] - s[2]) * f), h = Math.floor(m / 60);
    if (E.time) E.time.textContent = (h > 12 ? h - 12 : h) + ':' + String(m % 60).padStart(2, '0');
    if (E.rng) { E.rng.style.setProperty('--p', p + '%'); E.rng.setAttribute('aria-valuetext', E.time ? E.time.textContent : ''); }
    if (this.p < 42 && p >= 42 && p < 60 && E.heart) { E.heart.classList.remove('go'); void E.heart.getBoundingClientRect(); E.heart.classList.add('go'); }
    this.p = p;
  }
  step(p) { return p >= 100 ? -1 : [0, 18, 42, 58, 76].reduce((a, v, i) => (p >= v ? i : a), 0); }
  halt() { cancelAnimationFrame(this.raf); }
  play() {
    if (this.state.playing) { this.halt(); this.setState({ playing: false }); return; }
    if (matchMedia('(prefers-reduced-motion: reduce)').matches) { this.go(this.p >= 100 ? 0 : this.p + 20); return; }
    let p = this.p >= 100 ? 0 : this.p, last = 0;
    this.setState({ playing: true, stop: -1, now: this.step(p) });
    const tick = (t) => {
      if (last) p = Math.min(100, p + (t - last) / 110);
      last = t; this.paint(p); this.el.rng.value = p;
      const n = this.step(p); if (n !== this.state.now) this.setState({ now: n });
      if (p < 100) this.raf = requestAnimationFrame(tick); else this.setState({ playing: false, now: -1 });
    };
    this.raf = requestAnimationFrame(tick);
  }
  go(p) { this.halt(); p = Math.max(0, Math.min(100, p)); this.paint(p); this.el.rng.value = p; this.setState({ playing: false, now: this.step(p) }); }
  openStop(i) {
    if (this.state.stop === i) { this.go(100); this.setState({ stop: -1, now: -1 }); return; }
    this.go([10, 18, 42, 60, 78, 100][i]); this.setState({ stop: i, now: i });
    clearTimeout(this.wait);
    this.wait = setTimeout(() => { const box = this.el.scroll, row = box && box.querySelector('[data-stop="' + i + '"]');
    if (row) box.scrollTo({ top: row.getBoundingClientRect().top * box.offsetHeight / box.getBoundingClientRect().height - box.getBoundingClientRect().top * box.offsetHeight / box.getBoundingClientRect().height + box.scrollTop - 44, behavior: matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth' }); }, 420);
  }
  tabTo(t) { this.halt(); if (this.state.playing) this.go(100); this.setState({ tab: t, sq: this.state.sq === 'sqa' ? 'sqb' : 'sqa', tall: false, stop: -1, now: -1, park: false, island: false }); }
  renderVals() {
    const s = this.state, red = s.who === 'red', set = (o) => () => this.setState(o), W = %%WIN%%, slim = W && innerWidth <= 860;
    // spending: sample past days, plus today from the stops. Index 0 is red, 1 is pink.
    const mi = red ? 0 : 1, num = (x) => Number(x) || 0, cash = (n) => '₱' + n.toLocaleString('en-US', { minimumFractionDigits: Math.round(n * 100) % 100 ? 2 : 0, maximumFractionDigits: 2 }), tot = [0, 1].map((k) => Object.values(s.sp).reduce((a, x) => a + num(x[k]), 0));
    const past = { 2: 320, 3: 220, 4: 1450, 5: 2100, 6: 680, 7: 140, 9: 540, 11: 1720, 12: 2640, 13: 890, 14: 190, 15: 260, 17: 380, 18: 1180, 19: 1560, 20: 3480, 22: 410, 23: tot[0] + tot[1] };
    const sp = { a0: '', a1: '', a2: '', a3: '', a4: '', a5: '' }; Object.keys(s.sp).forEach((i) => { const x = s.sp[i], t = num(x[0]) + num(x[1]); sp['a' + i] = t ? cash(t) : ''; sp['m' + i] = x[mi]; sp['t' + i] = num(x[1 - mi]) ? cash(num(x[1 - mi])) : 'None'; });
    const m = {}, top = Math.max(...Object.values(past)), wd = [0, 0, 0, 0, 0, 0, 0], wn = [0, 0, 0, 0, 0, 0, 0]; let month = 0, best = 1;
    for (let i = 1; i <= 23; i++) { const v = past[i] || 0; month += v; wd[i % 7] += v; wn[i % 7]++; if (v > (past[best] || 0)) best = i; m['d' + i] = v ? v >= 1000 ? Math.round(v / 100) / 10 + 'k' : v : ''; }
    const avg = wd.map((v, i) => v / wn[i]), hi = avg.indexOf(Math.max(...avg)), lo = avg.indexOf(Math.min(...avg)), DN = ['Mondays', 'Tuesdays', 'Wednesdays', 'Thursdays', 'Fridays', 'Saturdays', 'Sundays'], wk = {};
    avg.forEach((v, i) => { wk['v' + i] = v >= 1000 ? Math.round(v / 100) / 10 + 'k' : Math.round(v); wk['h' + i] = Math.max(6, Math.round(v / avg[hi] * 76)) + 'px'; wk['c' + i] = i === hi ? 'hi' : ''; });
    const level = (i) => { const v = past[i] || 0; return v ? ' l' + (v > top * .7 ? 4 : v > top * .4 ? 3 : v > top * .15 ? 2 : 1) : ''; }, spentOn = s.find === 'spent';
    const spots = [[352,168],[48,312],[284,96],[284,236],[206,312],[48,312]];
    let c = s.tab === 'day' ? [200, 205, 1] : s.tab === 'habits' ? (s.park ? [168, W ? 202 : 222, 2.1] : (W ? [190, 200, .95] : [178, 246, .9])) : [200, 250, .8];
    if (s.tab === 'day' && s.stop >= 0) c = [...spots[s.stop], 1.7];
    const k = c[2] * (W && !slim ? 1.8 : 1), days = {
      5: ['A long walk by the river', 'river'], 6: ['Sunday noodles', 'noodles'], 12: ['Christmas lights at the mall', 'mall'], 13: ['Sunset after groceries', 'river'], 18: ['Friday noodles', 'noodles'], 20: ['Gift shopping', 'mall'], 23: ['Mall, then noodles by the river', 'river'] };
    const d = {}; for (let i = 1; i <= 23; i++) d['d' + i] = 'day' + (i === s.sel ? ' sel' : '') + (spentOn ? level(i) : '') + (s.find && !spentOn && !(days[i] && (days[i][1] === s.find || (i === 23))) ? ' dim' : '');
    const day = days[s.sel], cls = (t) => 'panel glass p-' + t + (s.tab === t ? '' : ' off') + (s.tall && s.tab === t ? ' tall' : '');
    const r = { river: ['River road saves 5 min', 'Leave at 5:13 to be there by 5:34.'], usual: ['Your usual way', 'Leave at 5:08 to be there by 5:34.'], highway: ['The highway is 7 min slower', 'Leave at 5:01 to be there by 5:34.'] }[s.route];
    const open = {}, now = {}; for (let i = 0; i < 6; i++) { open['s' + i] = 'fold' + (s.stop === i ? ' open' : ''); now['s' + i] = 'row' + (s.now === i ? ' now' : ''); }
    const flip = (x) => () => this.setState({ on: s.on.includes(x) ? s.on.filter((y) => y !== x) : [...s.on, x] });
    return {
      ref: this.refs_, open, now, d, sp, m, wk,
      cash: (e) => { const i = e.target.dataset.i, v = e.target.value.replace(/[^0-9.]/g, '').replace(/(\..*)\./g, '$1').replace(/^(\d{0,7})\d*(\.\d{0,2})?.*$/, '$1$2'), x = [...s.sp[i]]; x[mi] = v; this.setState({ sp: { ...s.sp, [i]: x } }); },
      otherSpent: red ? 'She spent' : 'Your love spent', daySpent: tot[0] + tot[1] ? cash(tot[0] + tot[1]) + ' spent' : '',
      wkTitle: DN[hi] + ' cost the most', wkText: DN[lo] + ' cost the least. Average per day out of ' + cash(month) + ' in December.', byDate: () => { this.tabTo('memories'); this.setState({ find: 'spent' }); }, calCls: 'cal' + (spentOn ? ' spent' : ''), fS: spentOn,
      memSpent: past[s.sel] ? cash(past[s.sel]) + ' spent' : spentOn ? 'Nothing spent' : '',
      root: 'app ' + (W ? 'win' : 'phone') + (red ? '' : ' pink') + (s.paused ? ' paused' : ''),
      cam: 'translate(' + (slim ? '640px,225px' : W ? '410px,400px' : '195px,215px') + ') scale(' + k + ') translate(' + -c[0] + 'px,' + -c[1] + 'px)',
      mapCls: 'map m-' + s.tab + ' r-' + (s.park ? 'none' : s.route), dayCls: cls('day'), habCls: cls('habits'), memCls: cls('memories'),
      topCls: 'top glass lens' + (s.tab === 'day' ? '' : ' gone'), dropCls: 'drop t' + ['day', 'habits', 'memories'].indexOf(s.tab) + ' ' + s.sq,
      tDay: s.tab === 'day', tHab: s.tab === 'habits', tMem: s.tab === 'memories', goDay: () => this.tabTo('day'), goHab: () => this.tabTo('habits'), goMem: () => this.tabTo('memories'),
      you: (red ? 'You' : 'Your love') + (tot[0] ? ' ' + cash(tot[0]) : ''), other: (red ? 'Her' : 'You') + (tot[1] ? ' ' + cash(tot[1]) : ''),
      title: red ? 'Picked her up at 5:34, then the mall and noodles by the river.' : 'Picked up at 5:34, then the mall and noodles by the river.',
      lunch: red ? 'Her lunch' : 'Your lunch', left: red ? 'You left home' : 'On the way to you', pick: red ? 'Picked her up' : 'Picked up at work', office: red ? 'Her office' : 'Your office', drives: red ? 'Picking her up' : 'Getting picked up',
      play: () => this.play(), playing: s.playing, idle: !s.playing, seek: (e) => { const v = Number(e.target.value); this.halt(); this.paint(v); const n = this.step(v); if (n !== s.now || s.playing || s.stop >= 0) this.setState({ now: n, playing: false, stop: -1 }); },
      tapStop: (e) => this.openStop(Number(e.currentTarget.dataset.stop)),
      island: set({ island: !s.island }), islCls: 'fold' + (s.island ? ' open' : ''), isl: s.island, status: s.paused ? 'Paused' : 'At home', statusLong: s.paused ? 'Nothing is recorded until you resume. You both see this.' : 'GPS is off until you travel again.', pauseTxt: s.paused ? 'Resume' : 'Pause', pause: set({ paused: !s.paused }),
      askCls: 'fold' + (s.ask === 'done' ? '' : ' open'), asking: s.ask === 'ask', naming: s.ask === 'name', name: s.name, yes: set({ ask: 'done', name: s.name.trim() || 'Noodle shop' }), rename: set({ ask: 'name' }), type: (e) => this.setState({ name: e.target.value }),
      photo: (e) => { const n = Number(e.currentTarget.dataset.n); this.setState({ photo: n, lastPhoto: n }); }, close: set({ photo: -1 }), next: set({ photo: (s.lastPhoto + 1) % 3, lastPhoto: (s.lastPhoto + 1) % 3 }), viewCls: 'view' + (s.photo < 0 ? ' hid' : ''), strip: 'strip s' + s.lastPhoto, cap: [s.name + ', 7:48', s.name + ', 7:16', 'Riverside Mall, 6:25'][s.lastPhoto],
      grip: () => { if (!this.moved) this.setState({ tall: !s.tall }); this.moved = false; }, tall: s.tall,
      gDown: (e) => { this.y = e.clientY; this.box = e.currentTarget.parentElement; this.moved = false; e.currentTarget.setPointerCapture(e.pointerId); },
      gMove: (e) => { if (this.y == null) return; const dy = e.clientY - this.y; if (Math.abs(dy) > 5) this.moved = true; this.box.style.translate = '0 ' + (s.tall ? Math.max(0, dy) : Math.max(-276, Math.min(30, dy))) + 'px'; },
      gUp: (e) => { if (this.y == null) return; const dy = e.clientY - this.y; this.y = null; this.box.style.translate = ''; if (dy < -50) this.setState({ tall: true }); if (dy > 50) this.setState({ tall: false }); },
      route: (e) => this.setState({ route: e.currentTarget.dataset.r, park: false }), rR: s.route === 'river', rU: s.route === 'usual', rH: s.route === 'highway', rTitle: s.park ? 'Olive Park, 6 min off your way home' : r[0], rText: s.park ? 'You’ve never stopped there together.' : r[1], showPark: set({ park: !s.park, tall: false }), park: s.park, parkTxt: s.park ? 'Back to routes' : 'Show on map',
      pickDay: (e) => this.setState({ sel: Number(e.currentTarget.dataset.d) }), find: (e) => { const f = e.currentTarget.dataset.f; this.setState(s.find === f ? { find: '' } : { find: f, sel: f === 'spent' ? best : 23 }); }, fN: s.find === 'noodles', fR: s.find === 'river', fM: s.find === 'mall',
      found: s.find ? { noodles: 'Noodles: 3 times, last on 23 Dec', river: 'River: 3 times, last on 23 Dec', mall: 'Mall photos: 3 days, last on 23 Dec', spent: cash(month) + ' this month. Most on ' + best + ' Dec.' }[s.find] : 'Tap a day, or find one.',
      memDate: s.sel + ' December', memTitle: day ? day[0] : 'A quiet day, no photos', mRiv: !!day && day[1] === 'river', mNoo: !!day && day[1] === 'noodles', mMal: !!day && day[1] === 'mall', is23: s.sel === 23,
      setCls: 'setup' + (s.setup ? '' : ' hid') + ' k' + s.on.length, red, pink: !red, beRed: set({ who: 'red' }), bePink: set({ who: 'pink' }), oP: s.on.includes('pair'), oL: s.on.includes('loc'), oG: s.on.includes('pics'), fP: flip('pair'), fL: flip('loc'), fG: flip('pics'),
      startTxt: s.on.length === 3 ? 'Start our diary' : 'Turn on ' + (3 - s.on.length) + ' more', begin: () => { if (s.on.length < 3) { this.setState({ on: ['pair', 'loc', 'pics'] }); return; } this.setState({ setup: false, tab: 'day' }); this.go(0); setTimeout(() => this.play(), 700); }
    };
  }
}
