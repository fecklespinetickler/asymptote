// The calculator: graphs (graph.js), calculations, calculus, solving and distributions. All worked out in Rust.
'use strict';
const TABS = ['Graph', 'Calculate', 'Calculus', 'Solve', 'Distributions'], inMock = () => view === 'paper';
class Calculator {
  constructor() {
    this.mode = 'Graph'; this.deg = false; this.hist = []; this.ans = 0; this.graph = new Grapher();
    this.el = document.createElement('div'); this.el.className = 'calc'; const e = this.el;
    e.innerHTML = `<div class="tabs" role="tablist">${TABS.map(m => `<button type="button" role="tab" data-c="mode" data-v="${m}">${m}</button>`).join('')}<span class="sp"></span></div><div class="cbody"></div>`; this.body = e.lastChild;
    e.addEventListener('click', x => { const b = x.target.closest('[data-c]'); if (b) this.click(b.dataset.c, b.dataset.v, b); }); e.addEventListener('input', x => this.typed(x.target));
    e.addEventListener('keydown', x => { if (x.target.matches('[data-sci]')) { if (x.key === 'Enter') { x.preventDefault(); this.equals(); } if (x.key === 'ArrowUp' && this.hist.length) { x.preventDefault(); x.target.value = this.hist.at(-1).s; this.peek(); } } });
  }
  b(c, t, v = '', m = '') { return `<button type="button" data-c="${c}" data-v="${v}" ${m}>${t}</button>`; }
  show() { this.render(); }
  restyle() { this.graph.restyle(); }
  render(way = '') {
    for (const t of this.el.querySelectorAll('[role=tab]')) t.setAttribute('aria-selected', t.dataset.v === this.mode); this.body.className = 'cbody ' + way; if (way) { this.body.style.animation = 'none'; void this.body.offsetWidth; this.body.style.animation = ''; } this.body.style.overflow = this.mode === 'Calculus' || this.mode === 'Solve' ? 'hidden auto' : ''; this['ui' + this.mode](); const on = this.el.querySelector('[aria-selected=true]'), T = on.parentElement; T.scrollTo({ left: on.offsetLeft - T.offsetLeft - (T.clientWidth - on.offsetWidth) / 2, behavior: way && !Scene.still ? 'smooth' : 'auto' });
  }
  click(c, v) {
    const c1 = this.cal, s1 = this.sol, go = { mode: () => { if (v === this.mode) return; const w = TABS.indexOf(v) > TABS.indexOf(this.mode) ? 'fromr' : 'froml'; this.mode = v; this.render(w); sfx('tap'); },
      cal: () => { c1.k = v; this.render(); }, sol: () => { s1.k = v; this.render(); }, pn: () => { s1.n = +v; this.render(); }, subj: () => { s1.v = v; this.solve(); }, more: () => { if (v) s1.s.push(''); else s1.s.pop(); this.render(); },
      try: () => { if (this.mode === 'Calculus') c1.s = v; else if (s1.k === 'p') { const l = v.split(',').reverse(); s1.n = l.length - 1; s1.c = l; } else if (s1.k === 'e') s1.e = v; else s1.s = v.split(';'); this.render(); },
      plot: () => { const t = c1.s.replace(/^\s*(y|[a-z]\(x\))\s*=\s*/, ''); this.mode = 'Graph'; this.render('froml'); this.graph.put('y=' + t); if (c1.k === 'd') this.graph.put(`y=d/dx(${t})`); }, deg: () => { this.deg = v === '1'; this.render(); }, eq: () => this.equals(), clr: () => { this.in.value = ''; this.peek(); this.in.focus(); }, bk: () => { const p = this.in.selectionStart; if (p) { this.in.setRangeText('', p - 1, this.in.selectionEnd, 'end'); this.peek(); } this.in.focus(); }, k: () => { this.in.setRangeText(v, this.in.selectionStart, this.in.selectionEnd, 'end'); this.in.focus(); this.peek(); }, use: () => { this.in.value = this.hist[v].s; this.peek(); this.in.focus(); } }; go[c]?.();
  }
  typed(t) { if (t.matches('[data-sci]')) this.peek(); else if (t.dataset.df) this.dists(t.closest('.dbox')); else if (t.dataset.pc) { this.sol.c[t.dataset.pc] = t.value; this.solve(); } }

  uiGraph() { this.body.replaceChildren(this.graph.el); this.graph.show(); }
  // ---- calculate
  uiCalculate() {
    const K = [['sin', 'sin('], ['cos', 'cos('], ['tan', 'tan('], ['π', 'π'], ['e', 'e'], ['C', '', 'clr'], ['sin⁻¹', 'arcsin('], ['cos⁻¹', 'arccos('], ['tan⁻¹', 'arctan('], ['ln', 'ln('], ['log', 'log('], ['⌫', '', 'bk'], ['x²', '^2'], ['xⁿ', '^'], ['√', '√('], ['(', '('], [')', ')'], ['÷', '/'], ['n!', '!'], ['7', '7'], ['8', '8'], ['9', '9'], ['|x|', '|'], ['×', '*'], ['×10ⁿ', '*10^'], ['4', '4'], ['5', '5'], ['6', '6'], ['%', '/100'], ['−', '-'], ['Ans', 'Ans'], ['1', '1'], ['2', '2'], ['3', '3'], ['.', '.'], ['+', '+']];
    this.body.innerHTML = `<div class="cacts">${this.b('deg', 'Degrees', '1', `aria-pressed="${this.deg}" ${this.deg ? 'class="go"' : ''}`)}${this.b('deg', 'Radians', '', `aria-pressed="${!this.deg}" ${this.deg ? '' : 'class="go"'}`)}</div><div class="chist"></div><div class="cin"><input data-sci="1" aria-label="Calculation" placeholder="3sin(30) + √(2)" spellcheck="false" autocomplete="off"></div><div class="cprev"></div><div class="keys">${K.map(k => this.b(k[2] || 'k', k[0], k[1])).join('')}${this.b('k', '0', '0')}${this.b('eq', '=', '', 'class="go" style="grid-column:span 5"')}</div>`;
    this.in = this.body.querySelector('[data-sci]'); this.hl = this.body.querySelector('.chist'); this.pv = this.body.querySelector('.cprev'); this.history(); this.in.focus({ preventScroll: true });
  }
  history() { this.hl.innerHTML = this.hist.map((h, i) => `<div${i < this.hist.length - 1 ? ' style="animation:none"' : ''}><span>${h.h}</span>${this.b('use', '= ' + h.t, i, 'class="link" title="Use this again"')}</div>`).join(''); this.hl.scrollTop = 1e6; }
  async peek() { const s = this.in.value; const r = await api('sci', { s, ans: this.ans, deg: this.deg }); if (this.in.value !== s) return; this.last = { s, r }; this.pv.innerHTML = r.err ? '' : r.h ? `${r.h} = <b>${r.t}</b>` : ''; }
  async equals() { const s = this.in.value; if (!s.trim()) return; const r = await api('sci', { s, ans: this.ans, deg: this.deg }); if (r.err) { this.pv.innerHTML = `<span class="soft">${esc(r.err)}</span>`; return; } this.hist.push({ s, h: r.h, t: r.t }); if (this.hist.length > 40) this.hist.shift(); this.ans = r.v; this.in.value = ''; this.pv.innerHTML = ''; this.history(); this.in.focus(); }

  // ---- calculus and solving
  seg(c, now, l) { return `<div class="cacts" role="group">${l.map(([v, t]) => this.b(c, t, v, `aria-pressed="${String(now) === String(v)}"${String(now) === String(v) ? ' class="go"' : ''}`)).join('')}</div>`; }
  /** Put a line of maths in each place left for one. Its text is kept in s[k]. */
  fields(s, go, o) {
    for (const at of this.body.querySelectorAll('[data-f]')) {
      const k = at.dataset.f, f = new MathField({ ...o, label: at.dataset.l, hint: at.dataset.h, ...(at.dataset.small ? { kind: 'Num' } : {}), value: s[k] || '', change: v => { s[k] = v; go(); }, focus: f => keysAt(f, f.el.closest('.cf')),
        enter: () => { const l = [...this.body.querySelectorAll('.mf')].filter(e => e.offsetParent), n = l[l.indexOf(f.el) + 1]; if (n) n._mf.focus(); else if (COARSE.matches) { f.k.blur(); keys.remove(); } } }); at.replaceWith(f.el); f.draw();
    }
  }
  place(k, label, hint = '', small = true) { return `<i data-f="${k}" data-l="${label}" data-h="${esc(hint)}"${small ? ' data-small="1"' : ''}></i>`; }
  tries(l) { return `<div class="ctry"><span class="cap">Try</span>${l.map(([v, h]) => this.b('try', h, esc(v), 'class="sub"')).join('')}</div>`; }
  row(x) { return `<div class="cr${x.big ? ' big' : ''}"><span>${x.h}</span>${x.r ? `<span class="crr">${x.r}</span>` : ''}${x.t ? `<span class="num">${x.q ? `<span class="soft">${x.q}</span> ` : ''}${x.t}</span>` : ''}${x.n ? `<small>${x.n}</small>` : ''}</div>`; }
  /** Ask for an answer a moment after the typing stops, and drop it if something newer has been asked since. */
  ask(cmd, a, empty, show) {
    const out = this.body.querySelector('.cres'), job = this.job = (this.job || 0) + 1; if (empty) { out.innerHTML = empty; return; }
    later('cas', async () => { const r = await api(cmd, a); if (job !== this.job || !out.isConnected) return; out.innerHTML = r.err ? `<p class="soft">${esc(r.err)}</p>` : show(r); }, 130);
  }
  uiCalculus() {
    const s = this.cal ||= { k: 'd', s: '', at: '', from: '', to: '' }, d = s.k === 'd';
    this.body.innerHTML = `${this.seg('cal', s.k, [['d', 'Differentiate'], ['i', 'Integrate']])}<div class="cf"><div class="cfl"><span>${mk(d ? '<mi>y</mi><mo>=</mo>' : '<mo>∫</mo>')}</span>${this.place('s', d ? 'Differentiate' : 'Integrate', d ? 'x^2 sin(x)' : 'x e^(2x)', false)}${d ? '' : `<span class="cdx">${mk('<mi>d</mi><mi>x</mi>')}</span>`}</div>
      <div class="cfs">${d ? `<div><span>At ${mk('<mi>x</mi><mo>=</mo>')}</span>${this.place('at', 'Value of x', 'optional')}</div>` : `<div><span>From</span>${this.place('from', 'Lower limit', 'optional')}</div><div><span>to</span>${this.place('to', 'Upper limit', 'optional')}</div>`}</div></div><div class="cres" aria-live="polite"></div>`;
    this.fields(s, () => this.calculus(), { kind: 'Expr', vars: ['x'] }); this.calculus(); if (!COARSE.matches) this.body.querySelector('.mf')._mf.focus();
  }
  calculus() {
    const s = this.cal, d = s.k === 'd', T = d ? [['x^3-4x', '<mi>x</mi>³ − 4<mi>x</mi>'], ['x^2 sin(x)', '<mi>x</mi>² sin <mi>x</mi>'], ['ln(x)/x', 'ln <mi>x</mi> / <mi>x</mi>']] : [['x e^(2x)', '<mi>x</mi> <mi>e</mi><sup>2<mi>x</mi></sup>'], ['1/(x^2-1)', '1 / (<mi>x</mi>² − 1)'], ['sin(x)^2', 'sin² <mi>x</mi>']];
    this.ask('calculus', { ...s, exam: inMock() }, s.s.trim() ? '' : this.tries(T.map(t => [t[0], t[1].replace(/<(\/?)mi>/g, '<$1i>')])), r => { const e = this.body.querySelector('.cdx'); if (e && r.v) e.innerHTML = mk(`<mi>d</mi><mi>${esc(r.v)}</mi>`); return r.rows.map(x => this.row(x)).join('') + (r.note ? `<p class="cap">${esc(r.note)}</p>` : '') + (r.v === 'x' ? `<div class="cacts">${this.b('plot', 'Show on graph')}</div>` : ''); });
  }
  uiSolve() {
    const s = this.sol ||= { k: 'p', n: 2, c: [], e: '', lo: '', hi: '', v: '', s: ['', ''] }, P = ['', 'x', 'x²', 'x³', 'x⁴', 'x⁵', 'x⁶'], W = ['The number on its own', 'x', 'x squared', 'x cubed', 'x to the power 4', 'x to the power 5', 'x to the power 6'];
    const body = { p: () => `<div class="cfd"><span class="cap">Highest power</span>${this.seg('pn', s.n, [2, 3, 4, 5, 6].map(n => [n, n]))}</div><div class="cpoly">${Array.from({ length: s.n + 1 }, (_, i) => s.n - i).map(i => `<label><input data-pc="${i}" value="${esc(s.c[i] || '')}" placeholder="0" aria-label="${i ? 'Number in front of ' : ''}${W[i]}" autocomplete="off" autocapitalize="off" spellcheck="false"><span>${P[i].replace('x', '<i>x</i>')}${i ? ' +' : ' = 0'}</span></label>`).join('')}</div>`,
      e: () => `<div class="cf"><div class="cfl">${this.place('e', 'Equation', '2x^2 = 5x + 3', false)}</div><div class="cfs" hidden><div><span>From</span>${this.place('lo', 'Start of the range', '0')}</div><div><span>to</span>${this.place('hi', 'End of the range', this.deg ? '360' : '2π')}</div>${this.seg('deg', this.deg ? '1' : '', [['1', 'Degrees'], ['', 'Radians']])}</div></div>`,
      s: () => `<div class="cf">${s.s.map((_, i) => `<div class="cfl"><span class="num soft">${i + 1}</span>${this.place(i, 'Equation ' + (i + 1), ['y = x + 1', 'x^2 + y^2 = 25', 'x + y + z = 6'][i], false)}</div>`).join('')}<div class="cacts">${s.s.length < 3 ? this.b('more', 'Add an equation', '1') : this.b('more', 'Take one out')}</div></div>` }[s.k]();
    this.body.innerHTML = `${this.seg('sol', s.k, [['p', 'Polynomial'], ['e', 'Equation'], ['s', 'Simultaneous']])}${body}<div class="cres" aria-live="polite"></div>`;
    if (s.k !== 'p') this.fields(s.k === 's' ? s.s : s, () => this.solve(), { kind: 'Eqn', vars: ['x', 'y'] }); this.solve(); if (!COARSE.matches) { const f = this.body.querySelector('.mf'); if (f) f._mf.focus(); else this.body.querySelector('[data-pc]').focus({ preventScroll: true }); }
  }
  solve() {
    const s = this.sol, mock = inMock(), note = r => r.note ? `<p class="${r.rows.length || r.pairs?.length ? 'cap' : 'cnone'}">${esc(r.note)}</p>` : '', X = t => t.replace(/[xy]/g, '<i>$&</i>');
    if (s.k === 'p') { const c = Array.from({ length: s.n + 1 }, (_, i) => (s.c[s.n - i] || '').trim()); return this.ask('polysolve', { c }, c.some(Boolean) ? '' : this.tries([['2,-5,-3', X('2x² − 5x − 3')], ['1,-6,11,-6', X('x³ − 6x² + 11x − 6')], ['1,0,-2', X('x² − 2')]]), r => `<div class="ceq">${r.eq || ''}</div>${r.rows.map(x => this.row(x)).join('')}${note(r)}${r.cx?.length ? `<p class="cap">Complex roots (Further Maths)</p>${r.cx.map(h => this.row({ h })).join('')}` : ''}${(r.more || []).filter(m => !mock || m.n === 'Discriminant').map(m => `<div class="cr cm"><span class="soft">${m.n}</span><span>${m.h}</span></div>`).join('')}`); }
    if (s.k === 'e') return this.ask('solve', { eqs: [s.e], lo: s.lo, hi: s.hi, deg: this.deg, v: s.v }, s.e.trim() ? '' : this.tries([['2x^2=5x+3', X('2x² = 5x + 3')], ['e^(2x)=5', '<i>e</i><sup>2<i>x</i></sup> = 5'], ['cos(x)=x', X('cos x = x').replace('<i>c', 'c')]]), r => {
      const g = this.body.querySelector('.cfs'); if (g.hidden === !!r.range) { g.hidden = !r.range; for (const e of g.querySelectorAll('.mf')) e._mf.draw(); } if (r.letters?.length && mock) return '<p class="soft">In a mock, the calculator solves for numbers only. Use one letter.</p>';
      return (r.letters?.length ? `<div class="cfd"><span class="cap">Find</span>${this.seg('subj', r.v, r.letters.map(v => [v, `<i>${esc(v)}</i>`]))}</div>` : '') + r.rows.map(x => this.row(x)).join('') + note(r); });
    this.ask('solve', { eqs: s.s, deg: this.deg }, s.s.some(t => t.trim()) ? '' : this.tries([['2x+y=7;x-y=2', X('2x + y = 7, x − y = 2')], ['y=x+1;x^2+y^2=25', X('y = x + 1, x² + y² = 25')]]), r => (r.pairs ? r.pairs.map(p => `<div class="cpair">${p.map(x => this.row(x)).join('')}</div>`).join('') : r.rows.map(x => this.row(x)).join('')) + note(r));
  }

  // ---- distributions
  uiDistributions() {
    const box = (k, t, f) => `<section class="dbox" data-k="${k}"><h3>${t}</h3><div class="df">${f.map(x => `<label>${x[0]}<input data-df="1" value="${x[1]}" aria-label="${x[0]}"></label>`).join('')}</div><dl></dl></section>`;
    this.body.style.overflow = 'auto'; this.body.innerHTML = box('bin', 'Binomial, X ~ B(n, p)', [['n', '20'], ['p', '0.3'], ['x', '5']]) + box('nor', 'Normal, X ~ N(μ, σ²)', [['μ', '50'], ['σ', '8'], ['a', '45'], ['b', '60']]) + box('inv', 'Inverse normal', [['μ', '50'], ['σ', '8'], ['Area to the left', '0.95']]) + '<p class="cap">For one-sided normal probabilities, type −∞ or ∞, or read the lines for a or b alone.</p>'; this.body.querySelectorAll('.dbox').forEach(b => this.dists(b));
  }
  async dists(b) { const v = [...b.querySelectorAll('input')].map(i => i.value), r = await api('dist', { k: b.dataset.k, v }); b.querySelector('dl').innerHTML = r.note ? `<div><dd class="soft">${r.note}</dd></div>` : r.rows.map(x => `<div><dt>${x.h}</dt><dd>${x.v}</dd></div>`).join(''); }
}
