// The calculator: graphs (graph.js), calculations and distributions. Every value is worked out in Rust.
'use strict';
class Calculator {
  constructor() {
    this.mode = 'Graph'; this.deg = false; this.hist = []; this.ans = 0; this.graph = new Grapher();
    this.el = document.createElement('div'); this.el.className = 'calc'; const e = this.el;
    e.innerHTML = `<div class="tabs" role="tablist">${['Graph', 'Calculate', 'Distributions'].map(m => `<button type="button" role="tab" data-c="mode" data-v="${m}">${m}</button>`).join('')}<span class="sp"></span></div><div class="cbody"></div>`; this.body = e.lastChild;
    e.addEventListener('click', x => { const b = x.target.closest('[data-c]'); if (b) this.click(b.dataset.c, b.dataset.v, b); }); e.addEventListener('input', x => this.typed(x.target));
    e.addEventListener('keydown', x => { if (x.target.matches('[data-sci]')) { if (x.key === 'Enter') { x.preventDefault(); this.equals(); } if (x.key === 'ArrowUp' && this.hist.length) { x.preventDefault(); x.target.value = this.hist.at(-1).s; this.peek(); } } });
  }
  b(c, t, v = '', m = '') { return `<button type="button" data-c="${c}" data-v="${v}" ${m}>${t}</button>`; }
  show() { this.render(); }
  restyle() { this.graph.restyle(); }
  render(way = '') {
    for (const t of this.el.querySelectorAll('[role=tab]')) t.setAttribute('aria-selected', t.dataset.v === this.mode); this.body.className = 'cbody ' + way; if (way) { this.body.style.animation = 'none'; void this.body.offsetWidth; this.body.style.animation = ''; } this.body.style.overflow = ''; this['ui' + this.mode[0]]();
  }
  click(c, v) {
    const M = ['Graph', 'Calculate', 'Distributions'], go = { mode: () => { if (v === this.mode) return; const w = M.indexOf(v) > M.indexOf(this.mode) ? 'fromr' : 'froml'; this.mode = v; this.render(w); sfx('tap'); }, deg: () => { this.deg = v === '1'; this.render(); }, eq: () => this.equals(), clr: () => { this.in.value = ''; this.peek(); this.in.focus(); }, bk: () => { const p = this.in.selectionStart; if (p) { this.in.setRangeText('', p - 1, this.in.selectionEnd, 'end'); this.peek(); } this.in.focus(); }, k: () => { this.in.setRangeText(v, this.in.selectionStart, this.in.selectionEnd, 'end'); this.in.focus(); this.peek(); }, use: () => { this.in.value = this.hist[v].s; this.peek(); this.in.focus(); } }; go[c]?.();
  }
  typed(t) { if (t.matches('[data-sci]')) this.peek(); else if (t.dataset.df) this.dists(t.closest('.dbox')); }

  uiG() { this.body.replaceChildren(this.graph.el); this.graph.show(); }
  // ---- calculate
  uiC() {
    const K = [['sin', 'sin('], ['cos', 'cos('], ['tan', 'tan('], ['π', 'π'], ['e', 'e'], ['C', '', 'clr'], ['sin⁻¹', 'arcsin('], ['cos⁻¹', 'arccos('], ['tan⁻¹', 'arctan('], ['ln', 'ln('], ['log', 'log('], ['⌫', '', 'bk'], ['x²', '^2'], ['xⁿ', '^'], ['√', '√('], ['(', '('], [')', ')'], ['÷', '/'], ['n!', '!'], ['7', '7'], ['8', '8'], ['9', '9'], ['|x|', '|'], ['×', '*'], ['×10ⁿ', '*10^'], ['4', '4'], ['5', '5'], ['6', '6'], ['%', '/100'], ['−', '-'], ['Ans', 'Ans'], ['1', '1'], ['2', '2'], ['3', '3'], ['.', '.'], ['+', '+']];
    this.body.innerHTML = `<div class="cacts">${this.b('deg', 'Degrees', '1', `aria-pressed="${this.deg}" ${this.deg ? 'class="go"' : ''}`)}${this.b('deg', 'Radians', '', `aria-pressed="${!this.deg}" ${this.deg ? '' : 'class="go"'}`)}</div><div class="chist"></div><div class="cin"><input data-sci="1" aria-label="Calculation" placeholder="3sin(30) + √(2)" spellcheck="false" autocomplete="off"></div><div class="cprev"></div><div class="keys">${K.map(k => this.b(k[2] || 'k', k[0], k[1])).join('')}${this.b('k', '0', '0')}${this.b('eq', '=', '', 'class="go" style="grid-column:span 5"')}</div>`;
    this.in = this.body.querySelector('[data-sci]'); this.hl = this.body.querySelector('.chist'); this.pv = this.body.querySelector('.cprev'); this.history(); this.in.focus({ preventScroll: true });
  }
  history() { this.hl.innerHTML = this.hist.map((h, i) => `<div${i < this.hist.length - 1 ? ' style="animation:none"' : ''}><span>${h.h}</span>${this.b('use', '= ' + h.t, i, 'class="link" title="Use this again"')}</div>`).join(''); this.hl.scrollTop = 1e6; }
  async peek() { const s = this.in.value; const r = await api('sci', { s, ans: this.ans, deg: this.deg }); if (this.in.value !== s) return; this.last = { s, r }; this.pv.innerHTML = r.err ? '' : r.h ? `${r.h} = <b>${r.t}</b>` : ''; }
  async equals() { const s = this.in.value; if (!s.trim()) return; const r = await api('sci', { s, ans: this.ans, deg: this.deg }); if (r.err) { this.pv.innerHTML = `<span class="soft">${esc(r.err)}</span>`; return; } this.hist.push({ s, h: r.h, t: r.t }); if (this.hist.length > 40) this.hist.shift(); this.ans = r.v; this.in.value = ''; this.pv.innerHTML = ''; this.history(); this.in.focus(); }

  // ---- distributions
  uiD() {
    const box = (k, t, f) => `<section class="dbox" data-k="${k}"><h3>${t}</h3><div class="df">${f.map(x => `<label>${x[0]}<input data-df="1" value="${x[1]}" aria-label="${x[0]}"></label>`).join('')}</div><dl></dl></section>`;
    this.body.style.overflow = 'auto'; this.body.innerHTML = box('bin', 'Binomial, X ~ B(n, p)', [['n', '20'], ['p', '0.3'], ['x', '5']]) + box('nor', 'Normal, X ~ N(μ, σ²)', [['μ', '50'], ['σ', '8'], ['a', '45'], ['b', '60']]) + box('inv', 'Inverse normal', [['μ', '50'], ['σ', '8'], ['Area to the left', '0.95']]) + '<p class="cap">For one-sided normal probabilities, type −∞ or ∞, or read the lines for a or b alone.</p>'; this.body.querySelectorAll('.dbox').forEach(b => this.dists(b));
  }
  async dists(b) { const v = [...b.querySelectorAll('input')].map(i => i.value), r = await api('dist', { k: b.dataset.k, v }); b.querySelector('dl').innerHTML = r.note ? `<div><dd class="soft">${r.note}</dd></div>` : r.rows.map(x => `<div><dt>${x.h}</dt><dd>${x.v}</dd></div>`).join(''); }
}
