//! Pure Mathematics Year 1: one or more questions for every textbook section the first bank missed.
use super::*;

// ================================================================ 1 Algebraic expressions
fn ex_brk(r: &mut Rng) -> Q {
    let [a, b, c, d] = [r.int(1.0, 3.0), r.nz(-5.0, 5.0), r.nz(-4.0, 4.0), r.nz(-4.0, 4.0)];
    let ans = poly(&[a, a * (c + d) + b, a * c * d + b * (c + d), b * c * d]); let f = fn_of(&ans);
    one(t!(r"Expand and simplify $(${poly(&[a, b])})(${poly(&[1.0, c])})(${poly(&[1.0, d])})$."), expr(&ans),
        ms![t!(r"M1 Multiplies two of the brackets, for example $(${poly(&[1.0, c])})(${poly(&[1.0, d])})=${poly(&[1.0, c + d, c * d])}$"), "M1 Multiplies every term of the result by each term of the third bracket", t!(r"A1 $${ans}$")], eq(f(1.7), (a * 1.7 + b) * (1.7 + c) * (1.7 + d)))
}
fn ex_fac(r: &mut Rng) -> Q {
    let [k, p, q] = r.until(|r| [r.int(2.0, 5.0), r.nz(-7.0, 7.0), r.nz(-7.0, 7.0)], |&[_, p, q]| p < q);
    let e = poly(&[k, k * (p + q), k * p * q, 0.0]); let f = fn_of(&e);
    one(t!(r"Given that $${e}\equiv kx(x+p)(x+q)$, where $p<q$, find the constants $k$, $p$ and $q$. Enter $(k, p, q)$."), pt(vals![k, p, q]),
        ms![t!(r"B1 Takes out the common factor $${co(k)}x$"), t!(r"M1 Factorises $${poly(&[1.0, p + q, p * q])}$"), t!(r"A1 $${co(k)}x(${poly(&[1.0, p])})(${poly(&[1.0, q])})$")], eq(f(1.3), k * 1.3 * (1.3 + p) * (1.3 + q)))
}
fn idx_frac(r: &mut Rng) -> Q {
    let (p, q, n, m) = r.until(|r| (r.int(1.0, 5.0), r.int(2.0, 5.0), r.int(2.0, 4.0), r.int(1.0, 3.0)), |&(p, q, n, m)| gcd(p, q) == 1.0 && gcd(m, n) == 1.0 && m != n && pw(p.max(q), n) < 700.0);
    let (a, b) = (pw(p, n), pw(q, n)); let s = frs(pw(q, m), pw(p, m));
    one(t!(r"Without using a calculator, find the exact value of $\left(${fr(a, b)}\right)^{-${fr(m, n)}}$."), num(&s),
        ms![t!(r"M1 Uses the negative power to turn the fraction over: $\left(${if a == 1.0 { js(b) } else { fr(b, a) }}\right)^{${fr(m, n)}}$"), t!(r"M1 Takes the root first: $\left(${fr(q, p)}\right)^{${m}}$"), t!(r"A1 $${fr(pw(q, m), pw(p, m))}$")], eq((a / b).powf(-m / n), val(&s))).slip(traps![(frs(pw(p, m), pw(q, m)), "The negative power means one over: turn the fraction upside down.")])
}
fn srd_simp(r: &mut Rng) -> Q {
    let k = r.pick(&[2.0, 3.0, 5.0, 6.0, 7.0]); let [a, b, c] = r.until(|r| [r.int(2.0, 7.0), r.int(2.0, 7.0), r.int(2.0, 7.0)], |&[a, b, c]| a != b && b != c && a != c && a + b - c > 1.0); let s = a + b - c;
    let [p, q] = r.until(|r| [r.int(2.0, 8.0), r.int(2.0, 8.0)], |&[p, q]| p != q); let w = format!("{}+{}*sqrt({k})", js(p * q - k), js(q - p));
    let sh = t!(r"${js(p * q - k)}${sc(q - p)}\sqrt{${k}}$"); let sh = sh.trim_end_matches('$').to_string();
    qs("Answer these without a calculator.", vec![
        p_(t!(r"Write $\sqrt{${a * a * k}}+\sqrt{${b * b * k}}-\sqrt{${c * c * k}}$ in the form $a\sqrt{${k}}$. Enter the value of $a$."), num(s).pre("a="), ms![t!(r"M1 Writes each root as a multiple of $\sqrt{${k}}$: $${a}\sqrt{${k}}+${b}\sqrt{${k}}-${c}\sqrt{${k}}$"), t!(r"A1 $${s}\sqrt{${k}}$")]),
        p_(t!(r"Expand and simplify $(${p}+\sqrt{${k}})(${q}-\sqrt{${k}})$."), num(&w).show(&sh), ms![t!(r"M1 $${p * q}-${p}\sqrt{${k}}+${q}\sqrt{${k}}-${k}$"), t!(r"A1 $${sh}$")])], eq(val(&w), (p + k.sqrt()) * (q - k.sqrt())))
}
// ================================================================ 2 Quadratics
fn qua_form(r: &mut Rng) -> Q {
    let [a, b, c] = r.until(|r| [r.int(1.0, 4.0), r.nz(-9.0, 9.0), r.nz(-6.0, 6.0)], |&[a, b, c]| { let d = b * b - 4.0 * a * c; d > 0.0 && !isSq(d) && surd(d)[0] == 1.0 });
    let d = b * b - 4.0 * a * c; let x = |s: &str| format!("({}{s}sqrt({}))/{}", js(-b), js(d), js(2.0 * a));
    one(t!(r"Solve $${poly(&[a, b, c])}=0$, giving your answers as exact values."), set(vals![x("+"), x("-")]),
        ms![t!(r"M1 Uses the quadratic formula with $a=${a}$, $b=${b}$, $c=${c}$"), t!(r"A1 Discriminant $=${d}$"), t!(r"A1 $x=\frac{${-b}\pm\sqrt{${d}}}{${2.0 * a}}$")], { let t = val(&x("+")); eq(a * t * t + b * t + c + 1.0, 1.0) })
}
fn qua_fn(r: &mut Rng) -> Q {
    let [p, q, s, u] = r.until(|r| [r.int(-6.0, 6.0), r.int(-6.0, 6.0), r.int(-6.0, 6.0), r.int(-6.0, 6.0)], |&[p, q, s, u]| p < q && s < u && p + q != s + u && p * q != s * u && p != 0.0 && q != 0.0);
    let (m, n) = (s + u - p - q, p * q - s * u); let k = r.int(-3.0, 4.0); let (f, g) = (poly(&[1.0, -p - q, p * q]), poly(&[m, n])); let (ff, gg) = (fn_of(&f), fn_of(&g));
    qs(t!(r"The functions $f$ and $g$ are given by $f(x)=${f}$ and $g(x)=${g}$, $x\in\mathbb{R}$."), vec![
        p_(t!(r"Find the value of $f(${k})$."), num((k - p) * (k - q)), ms![t!(r"B1 $${(k - p) * (k - q)}$")]),
        p_(r"Find the roots of $f(x)$.", set(vals![p, q]), ms![t!(r"M1 $(${poly(&[1.0, -p])})(${poly(&[1.0, -q])})=0$"), t!(r"A1 $x=${p}$, $x=${q}$")]),
        p_(r"Find the values of $x$ for which $f(x)=g(x)$.", set(vals![s, u]), ms![t!(r"M1 Rearranges to $${poly(&[1.0, -s - u, s * u])}=0$"), t!(r"A1 $x=${s}$, $x=${u}$")])], eq(ff(s) + 9.0, gg(s) + 9.0) && eq(ff(u) + 9.0, gg(u) + 9.0))
}
fn qua_graph(r: &mut Rng) -> Q {
    let [a, p, q] = r.until(|r| [r.pick(&[-2.0, -1.0, 1.0, 2.0, 3.0]), r.int(-4.0, -1.0), r.int(1.0, 5.0)], |&[_, p, q]| p + q != 0.0);
    let c = a * p * q; let e = poly(&[a, -a * (p + q), c]); let f = fn_of(&e); let v = f((p + q) / 2.0); let (lo, hi) = (v.min(0.0), v.max(0.0)); let w = (hi - lo) * 0.35;
    qs(t!(r"The diagram shows the graph of a quadratic function, $y=f(x)$.${dia::curve(&[&*f], Curve::new([p - 1.5, q + 1.5], [lo - w, hi + w]).marks(vec![(p, 0.0, js(p)), (q, 0.0, js(q)), (0.0, c, js(c))]))}"), vec![
        p_(r"Find $f(x)$.", expr(&e).pre("f(x)="), ms![t!(r"M1 Uses the roots: $f(x)=a(${poly(&[1.0, -p])})(${poly(&[1.0, -q])})$"), t!(r"M1 Uses $f(0)=${c}$ to find $a=${a}$"), t!(r"A1 $f(x)=${e}$")]),
        p_(r"Find the $x$-coordinate of the turning point.", num(frs(p + q, 2.0)).pre("x="), ms![t!(r"B1 Halfway between the roots: $${fr(p + q, 2.0)}$")])], eq(f(p) + 1.0, 1.0) && eq(f(q) + 1.0, 1.0) && eq(f(0.0), c))
}
fn qua_mod(r: &mut Rng) -> Q {
    let (b, c, h0) = (r.pick(&[4.0, 5.0]), r.int(1.0, 4.0), r.int(1.0, 9.0)); let top = h0 + b * c * c; let t = c + (top / b).sqrt();
    let k = r.pick(&["A ball is thrown upwards from a platform", "A firework is launched from the roof of a building", "A toy rocket is fired upwards from a stand"]);
    qs(t!(r"${k}. Its height, $h$ metres above the ground, $t$ seconds later is modelled by $h=${h0}+${2.0 * b * c}t-${b}t^2$, $t\ge 0$."), vec![
        p_("State the height from which it starts.", num(h0).unit("m"), ms![t!(r"B1 ${h0} m")]),
        p_(r"Write $h$ in the form $A-B(t-C)^2$. Enter $(A, B, C)$.", pt(vals![top, b, c]), ms![t!(r"M1 $-${b}\left(t^2-${2.0 * c}t\right)+${h0}$"), t!(r"M1 $-${b}\left((t-${c})^2-${c * c}\right)+${h0}$"), t!(r"A1 $${top}-${b}(t-${c})^2$")]),
        p_("Hence write down the greatest height.", num(top).unit("m"), ms![t!(r"B1 ${top} m")]),
        p_("Find the time at which it hits the ground, to 3 significant figures.", num(t).sf(3.0).unit("s"), ms![t!(r"M1 $(t-${c})^2=${fr(top, b)}$"), t!(r"A1 $t=${sf(t, 3.0)}$, rejecting the negative root")])], eq(h0 + 2.0 * b * c * t - b * t * t + 1.0, 1.0))
}
// ================================================================ 3 Equations and inequalities
fn sim_lin(r: &mut Rng) -> Q {
    let [a, b, d, e, x, y] = r.until(|r| [r.int(2.0, 7.0), r.nz(-6.0, 6.0), r.int(2.0, 7.0), r.nz(-6.0, 6.0), r.int(-5.0, 6.0), r.int(-5.0, 6.0)], |&[a, b, d, e, x, y]| a * e != b * d && x != 0.0 && y != 0.0 && b.abs() > 1.0 && a != d);
    let l = |a: f64, b: f64| t!(r"${co(a)}x${sc(b)}y=${a * x + b * y}");
    one(t!(r"Solve the simultaneous equations $$${l(a, b)}$$ $$${l(d, e)}$$"), pt(vals![x, y]), ms!["M1 Multiplies one or both equations so that a coefficient matches", "M1 Adds or subtracts to eliminate a variable", t!(r"A1 One value correct: $x=${x}$ or $y=${y}$"), t!(r"A1 Both values correct: $x=${x}$, $y=${y}$")], true).ask("Enter your answer as $(x, y)$.")
}
fn sim_graph(r: &mut Rng) -> Q {
    let n = r.int(0.0, 2.0); let [b, c, m, k] = r.until(|r| [r.nz(-6.0, 6.0), r.nz(-6.0, 8.0), r.nz(-4.0, 4.0), r.nz(-8.0, 8.0)], |&[b, c, m, k]| { let d = (b - m) * (b - m) - 4.0 * (c - k); b != m && c != k && (if n == 0.0 { d < 0.0 } else if n == 1.0 { d == 0.0 } else { d > 0.0 }) && d.abs() < 60.0 });
    let (p, q) = (b - m, c - k); let d = p * p - 4.0 * q; let o = ["They do not meet", "They meet at exactly one point", "They meet at two distinct points"];
    let w: Vec<String> = (0..3).filter(|&i| i as f64 != n).map(|i| o[i].to_string()).collect();
    qs(t!(r"The line $y=${poly(&[m, k])}$ and the curve $y=${poly(&[1.0, b, c])}$ are drawn on the same axes."), vec![
        p_(r"At any point where they meet, $x^2+px+q=0$. Find $p$ and $q$. Enter $(p, q)$.", pt(vals![p, q]), ms![t!(r"M1 Sets $${poly(&[1.0, b, c])}=${poly(&[m, k])}$"), t!(r"A1 $${poly(&[1.0, p, q])}=0$")]),
        p_("Find the discriminant of this quadratic.", num(d), ms![t!(r"B1 $(${p})^2-4(${q})=${d}$")]),
        p_("What does this tell you about the line and the curve?", mcq(r, o[n as usize], w), ms![t!(r#"B1 The discriminant is ${if d < 0.0 { "negative" } else if d == 0.0 { "zero" } else { "positive" }}: ${o[n as usize].to_lowercase()}"#)])], roots(|x| x * x + p * x + q, -60.0, 60.0).len() as f64 == n || n == 1.0)
}
fn inq_lin(r: &mut Rng) -> Q {
    let [a, b, c, k] = r.until(|r| [r.int(2.0, 6.0), r.nz(-5.0, 5.0), r.int(1.0, 9.0), r.int(-6.0, 7.0)], |&[a, _, c, k]| a != c && k != 0.0);
    let d = a * (k + b) - c * k; if d == 0.0 || d.abs() > 60.0 { return Q::retry(); } let up = a > c; let o = |s: &str, v: f64| t!(r"$\{x:x${s}${v}\}$");
    let (s, n) = if up { (">", "<") } else { ("<", ">") };
    qs(t!(r"Consider the inequality $${a}(${poly(&[1.0, b])})>${poly(&[c, d])}$."), vec![
        p_("Solve the inequality.", ineq(t!("x${s}${k}"), "x"), ms![t!(r"M1 Expands and collects terms: $${co(a - c)}x>${d - a * b}$"), t!(r#"A1 $x${s}${k}$${if up { "" } else { ", reversing the inequality when dividing by a negative" }}"#)]),
        p_("Which of these is the solution in set notation?", mcq(r, o(s, k), vec![o(n, k), o(if up { r"\ge " } else { r"\le " }, k), t!(r"$\{${k}\}$")]), ms![t!(r"B1 $\{x:x${s}${k}\}$")])], { let f = |x: f64| a * (x + b) > c * x + d; f(k + 1.0) == up && f(k - 1.0) != up })
}
fn inq_graph(r: &mut Rng) -> Q {
    let [p, q, m] = r.until(|r| [r.int(-4.0, 1.0), r.int(1.0, 5.0), r.nz(-2.0, 2.0)], |&[p, q, m]| q - p > 2.0 && q - p < 7.0 && p != 0.0 && m != p + q);
    let n = r.int(-3.0, 5.0); let (b, c) = (m - p - q, n + p * q); let f = move |x: f64| x * x + b * x + c; let g = move |x: f64| m * x + n; let low = roots_min(&f, p - 1.0, q + 1.0); let hi = g(p).max(g(q)) + 4.0;
    let above = r.bool(); let a = if above { t!("${p}<x<${q}") } else { t!("x<${p} or x>${q}") };
    qs(t!(r#"The diagram shows the curve $y=${poly(&[1.0, b, c])}$ and the line $y=${poly(&[m, n])}$.${dia::curve(&[&f, &g], Curve::new([p - 1.4, q + 1.4], [low.min(0.0) - 2.0, hi]).marks(vec![(p, g(p), "A".into()), (q, g(q), "B".into())]))}"#), vec![
        p_(r"Find the $x$-coordinates of the points $A$ and $B$ where they meet.", set(vals![p, q]), ms![t!(r"M1 $${poly(&[1.0, b, c])}=${poly(&[m, n])}$, so $${poly(&[1.0, -p - q, p * q])}=0$"), t!(r"A1 $x=${p}$, $x=${q}$")]),
        p_(t!(r#"Hence write down the values of $x$ for which the curve is ${if above { "below" } else { "above" }} the line."#), ineq(a, "x"), ms![t!(r#"M1 Reads off where the curve is ${if above { "below: between" } else { "above: outside" }} the points of intersection"#), if above { t!(r"A1 $${p}<x<${q}$") } else { t!(r"A1 $x<${p}$ or $x>${q}$") }])], eq(f(p) + 50.0, g(p) + 50.0) && eq(f(q) + 50.0, g(q) + 50.0) && f((p + q) / 2.0) < g((p + q) / 2.0))
}
fn roots_min(f: &dyn Fn(f64) -> f64, a: f64, b: f64) -> f64 { (0..=200).map(|i| f(a + (b - a) * i as f64 / 200.0)).fold(f64::INFINITY, f64::min) }
fn inq_reg(r: &mut Rng) -> Q {
    let [p, q, n] = r.until(|r| [r.int(-3.0, -1.0), r.int(1.0, 3.0), r.int(1.0, 4.0)], |&[p, q, _]| p + q != 0.0); let m = r.pick(&[-1.0, 1.0]); let (b, c) = (m - p - q, n + p * q);
    let dash = r.bool(); let f = move |x: f64| x * x + b * x + c; let g = move |x: f64| m * x + n; let (cv, li) = (poly(&[1.0, b, c]), poly(&[m, n]));
    let o = |up: bool, lo: bool, s: bool| t!(r#"$y${if up { if s { "<" } else { r"\le " } } else if s { ">" } else { r"\ge " }}${li}$ and $y${if lo { if s { ">" } else { r"\ge " } } else if s { "<" } else { r"\le " }}${cv}$"#);
    let low = roots_min(&f, p, q);
    qs(t!(r#"The shaded region is bounded by the curve $y=${cv}$ and the line $y=${li}$. A dashed boundary is not included in the region; a solid one is.${dia::region([p - 1.5, q + 1.5], [low.min(0.0) - 1.5, g(p).max(g(q)) + 2.5], &[(&f, dash, ""), (&g, dash, "")], &|x, y| y > f(x) && y < g(x))}"#), vec![
        p_("Which pair of inequalities defines the region?", mcq(r, o(true, true, dash), vec![o(true, true, !dash), o(false, true, dash), o(true, false, dash)]), ms!["M1 The region is below the line and above the curve", t!(r#"A1 ${if dash { "Dashed boundaries need strict inequalities" } else { "Solid boundaries are included" }}: ${o(true, true, dash)}"#)]),
        p_(r"Is the point $(0,\,0)$ in the region?", mcq(r, if 0.0 < g(0.0) && 0.0 > f(0.0) { "Yes: both inequalities hold" } else { "No: at least one inequality fails" }, ms![if 0.0 < g(0.0) && 0.0 > f(0.0) { "No: at least one inequality fails" } else { "Yes: both inequalities hold" }]), ms![t!(r"B1 Tests $x=0$, $y=0$: the line is at $${n}$ and the curve is at $${c}$")])], c != 0.0 && f((p + q) / 2.0) < g((p + q) / 2.0)).keep(c != 0.0)
}
// ================================================================ 4 Graphs and transformations
fn gra_quart(r: &mut Rng) -> Q {
    let [a, b, c] = r.until(|r| [r.nz(-4.0, 4.0), r.nz(-4.0, 4.0), r.nz(-4.0, 4.0)], |&[a, b, c]| a < b && c != a && c != b); let y0 = a * b * c * c;
    qs(t!(r"The curve $C$ has equation $y=(${poly(&[1.0, -a])})(${poly(&[1.0, -b])})(${poly(&[1.0, -c])})^2$."), vec![
        p_(r"Find the $y$-coordinate of the point where $C$ crosses the $y$-axis.", num(y0), ms![t!(r"B1 $(${-a})(${-b})(${-c})^2=${y0}$")]),
        p_(r"Write down the $x$-coordinates of all the points where $C$ meets the $x$-axis.", set(vals![a, b, c]), ms![t!(r"B1 Two of $${a}$, $${b}$, $${c}$"), "B1 All three"]),
        p_(r"At which of these values of $x$ does $C$ touch the $x$-axis without crossing it?", num(c).pre("x="), ms![t!(r"B1 $x=${c}$, from the repeated factor")]),
        p_(r"What happens to $y$ as $x\to-\infty$?", mcq(r, r"$y\to+\infty$", ms![r"$y\to-\infty$", r"$y\to 0$"]), ms![r"B1 The leading term is $x^4$, which is large and positive: $y\to+\infty$"])], { let f = |x: f64| (x - a) * (x - b) * (x - c) * (x - c); eq(f(0.0), y0) && f(c - 0.01) * f(c + 0.01) > 0.0 && f(a - 0.01) * f(a + 0.01) < 0.0 })
}
fn gra_int(r: &mut Rng) -> Q {
    let (k, p) = (r.int(1.0, 6.0), r.int(2.0, 4.0)); let sq = r.bool(); let s = if sq { t!("x^2(x-${p})") } else { t!("x(x-${p})(x+${p})") };
    let f = move |x: f64| if sq { x * x * (x - p) } else { x * (x - p) * (x + p) }; let g = move |x: f64| k / x; let n = roots(|x| x * f(x) - k, -9.0, 9.0).len() as f64; let y = p * p * p * 0.6;
    qs(t!(r"The diagram shows the curves $y=\frac{${k}}{x}$ and $y=${s}$.${dia::curve(&[&f, &g], Curve::new([-p - 1.0, p + 1.5], [-y, y]))}"), vec![
        p_(t!(r"Write down the $x$-coordinates of the points where $y=${s}$ meets the $x$-axis."), if sq { set(vals![0.0, p]) } else { set(vals![0.0, p, -p]) }, ms![if sq { t!(r"B1 $x=0$ and $x=${p}$") } else { t!(r"B1 $x=0$, $x=${p}$ and $x=-${p}$") }]),
        p_(t!(r"State the number of real solutions of the equation $\frac{${k}}{x}=${s}$."), num(n), ms![t!(r"B1 ${n}")]),
        p_("Give a reason for your answer.", written(), ms![t!(r"B1 The solutions are the $x$-coordinates of the points where the curves cross, and they cross ${n} times")])], n == 2.0)
}
fn gra_stretch(r: &mut Rng) -> Q {
    let [b, c] = [r.nz(-6.0, 6.0), r.nz(-6.0, 6.0)]; let k = r.int(2.0, 4.0); let (f, g, h) = (poly(&[1.0, b, c]), poly(&[k, k * b, k * c]), poly(&[k * k, k * b, c])); let n = poly(&[1.0, -b, c]);
    qs(t!(r"$f(x)=${f}$. Find, in its simplest form, the equation of each of these graphs."), vec![
        p_(t!(r"$y=${k}f(x)$"), expr(&g).pre("y="), ms![t!(r"B1 Multiplies every term by ${k}: $y=${g}$")]),
        p_(t!(r"$y=f(${k}x)$"), expr(&h).pre("y="), ms![t!(r"M1 Replaces $x$ by $${k}x$: $(${k}x)^2${sg(b)}(${k}x)${sg(c)}$"), t!(r"A1 $y=${h}$")]).traps(traps![(poly(&[k, k * b, c]), "Square the whole of the new x, including its coefficient.")]),
        p_(r"$y=f(-x)$", expr(&n).pre("y="), ms![t!(r"B1 $y=${n}$")])], eq(fn_of(&h)(1.4) + 40.0, fn_of(&f)(1.4 * k) + 40.0) && eq(fn_of(&n)(1.4) + 40.0, fn_of(&f)(-1.4) + 40.0))
}
// ================================================================ 5 Straight line graphs
fn lin_grad(r: &mut Rng) -> Q {
    let [x1, y1, p, q, n] = r.until(|r| [r.int(-5.0, 5.0), r.int(-6.0, 6.0), r.nz(-5.0, 5.0), r.int(1.0, 4.0), r.int(1.0, 3.0)], |&[x1, _, p, q, _]| gcd(p, q) == 1.0 && x1 != 0.0); let (x2, y2) = (x1 + q * n, y1 + p * n); let c = frs(y1 * q - p * x1, q);
    qs(t!(r"The line joining $A(${x1},\,${y1})$ to $B(k,\,${y2})$ has gradient $${fr(p, q)}$."), vec![
        p_(r"Find the value of $k$.", num(x2).pre("k="), ms![t!(r"M1 $\frac{${y2}-(${y1})}{k-(${x1})}=${fr(p, q)}$"), t!(r"A1 $k=${x2}$")]),
        p_(r"Find the $y$-coordinate of the point where the line crosses the $y$-axis.", num(&c), ms![t!(r"M1 Substitutes a point into $y=${if p == q { String::new() } else { fr(p, q) }}x+c$"), t!(r"A1 $${fr(y1 * q - p * x1, q)}$")])], eq((y2 - y1) / (x2 - x1), p / q) && eq(p / q * x2 + val(&c) + 50.0, y2 + 50.0))
}
fn lin_eqn(r: &mut Rng) -> Q {
    let [x1, y1, x2, y2] = r.until(|r| [r.int(-6.0, 6.0), r.int(-6.0, 6.0), r.int(-6.0, 6.0), r.int(-6.0, 6.0)], |&[x1, y1, x2, y2]| x1 != x2 && y1 != y2 && x1 * y2 != x2 * y1);
    let (a, b) = (y2 - y1, x1 - x2); let g = gcd(a, b) * if a < 0.0 { -1.0 } else { 1.0 }; let (a, b) = (a / g, b / g); let c = -(a * x1 + b * y1); let e = t!("${co(a)}x${sc(b)}y${sg(c)}");
    qs(t!(r"The line $l$ passes through the points $(${x1},\,${y1})$ and $(${x2},\,${y2})$."), vec![
        p_(r"Find an equation of $l$ in the form $ax+by+c=0$, where $a$, $b$ and $c$ are integers.", eqn(t!("${e}=0")), ms![t!(r"M1 Gradient $=${fr(y2 - y1, x2 - x1)}$"), t!(r"M1 Uses $y-y_1=m(x-x_1)$ with either point"), t!(r"A1 $${e}=0$")]),
        p_(r"Find the $x$-coordinate of the point where $l$ crosses the $x$-axis.", num(frs(-c, a)), ms![t!(r"B1 Sets $y=0$: $x=${fr(-c, a)}$")])], eq(a * x2 + b * y2 + c + 9.0, 9.0))
}
fn lin_pp(r: &mut Rng) -> Q {
    let [a, b, c, x, y] = r.until(|r| [r.int(1.0, 5.0), r.nz(-5.0, 5.0), r.nz(-12.0, 12.0), r.int(-5.0, 5.0), r.int(-5.0, 5.0)], |&[a, b, c, x, y]| gcd(a, b) == 1.0 && a * x + b * y != c && a * x + b * y != 0.0 && b * x - a * y != 0.0);
    let (d, e) = (a * x + b * y, b * x - a * y); let side = |a: f64, b: f64| t!("${co(a)}x${sc(b)}y"); let (f, g) = if b < 0.0 { (side(-b, a), -e) } else { (side(b, -a), e) };
    qs(t!(r"The line $l$ has equation $${side(a, b)}=${c}$. The point $P$ has coordinates $(${x},\,${y})$."), vec![
        p_(r"Find the gradient of $l$.", num(frs(-a, b)), ms![t!(r"B1 $${fr(-a, b)}$")]),
        p_(r"Find an equation of the line through $P$ parallel to $l$.", eqn(t!("${side(a, b)}=${d}")), ms![t!(r"M1 Uses gradient $${fr(-a, b)}$ with $P$"), t!(r"A1 $${side(a, b)}=${d}$, in any form")]),
        p_(r"Find an equation of the line through $P$ perpendicular to $l$.", eqn(t!("${f}=${g}")), ms![t!(r"M1 Uses gradient $${fr(b, a)}$ with $P$"), t!(r"A1 $${f}=${g}$, in any form")])], eq((-a / b) * (b / a), -1.0))
}
fn lin_mod(r: &mut Rng) -> Q {
    let (n, u, w, what) = r.pick(&[("A plumber's charge, £$C$, for a job lasting $h$ hours", "h", "hours", "hourly rate"), ("The cost, £$C$, of hiring a van and driving it $h$ miles", "h", "miles", "cost of each extra mile"), ("The monthly bill, £$C$, for using $h$ gigabytes of data", "h", "gigabytes", "cost of each extra gigabyte")]);
    let [a, m, h1, h2] = r.until(|r| [5.0 * r.int(3.0, 12.0), r.int(2.0, 18.0), r.int(2.0, 6.0), r.int(7.0, 15.0)], |&[a, m, _, _]| a != m); let h3 = h2 + r.int(2.0, 9.0); let f = |h: f64| a + m * h;
    qs(t!(r"${n}, is modelled by a linear equation. When $${u}=${h1}$, $C=${f(h1)}$. When $${u}=${h2}$, $C=${f(h2)}$."), vec![
        p_(r"The model is $C=ah+b$. Find $a$ and $b$. Enter $(a, b)$.", pt(vals![m, a]), ms![t!(r"M1 $a=\frac{${f(h2)}-${f(h1)}}{${h2}-${h1}}$"), t!(r"A1 $a=${m}$"), t!(r"A1 $b=${a}$")]),
        p_(r"What does $a$ represent?", mcq(r, t!("The ${what}, in pounds"), ms!["The fixed charge, in pounds", "The total cost, in pounds", t!("The greatest possible number of ${w}")]), ms![t!("B1 The ${what}, in pounds")]),
        p_(t!(r"Find the charge when $${u}=${h3}$."), num(f(h3)).pre("£"), ms![t!(r"B1 £${f(h3)}")])], eq((f(h2) - f(h1)) / (h2 - h1), m))
}
// ================================================================ 6 Circles
fn offsets(n: f64) -> Vec<[f64; 2]> { let mut v = vec![]; let m = n.sqrt() as i32; for x in -m..=m { for y in -m..=m { if (x * x + y * y) as f64 == n { v.push([x as f64, y as f64]); } } } v }
fn circ(a: f64, b: f64, r2: f64) -> String { let s = |v: &str, a: f64| if a == 0.0 { format!("{v}^2") } else { format!("({v}{})^2", sg(-a)) }; format!("{}+{}={}", s("x", a), s("y", b), js(r2)) }
fn cir_line(r: &mut Rng) -> Q {
    let n = r.pick(&[10.0, 13.0, 25.0, 50.0, 65.0]); let o = offsets(n); let [a, b] = [r.int(-4.0, 4.0), r.int(-4.0, 4.0)];
    let (p, q) = r.until(|r| (r.pick(&o), r.pick(&o)), |(p, q)| p[0] < q[0] && p[1] != q[1] && (p[0] + q[0] != 0.0 || p[1] + q[1] != 0.0) && is_int((q[1] - p[1]) / (q[0] - p[0])));
    let (x1, y1, x2, y2) = (p[0] + a, p[1] + b, q[0] + a, q[1] + b); let m = (y2 - y1) / (x2 - x1); let k = y1 - m * x1; let d2 = pw(x2 - x1, 2.0) + pw(y2 - y1, 2.0); let [s, t] = surd(d2);
    let quad = poly(&[1.0, -x1 - x2, x1 * x2]);
    qs(t!(r"The line $y=${poly(&[m, k])}$ meets the circle $${circ(a, b, n)}$ at the points $A$ and $B$."), vec![
        p_(r"Find the $x$-coordinates of $A$ and $B$.", set(vals![x1, x2]), ms![t!(r"M1 Substitutes $y=${poly(&[m, k])}$ into the equation of the circle"), t!(r"M1 Simplifies to $${quad}=0$"), t!(r"A1 $x=${x1}$, $x=${x2}$")]),
        p_(r"Find the exact length of the chord $AB$.", num(format!("{}*sqrt({})", js(s), js(t))).show(surdTex(d2)), ms![t!(r"M1 $\sqrt{(${x2 - x1})^2+(${y2 - y1})^2}$"), t!(r"A1 $${surdTex(d2)}$")])], eq(pw(x1 - a, 2.0) + pw(m * x1 + k - b, 2.0), n) && eq(s * t.sqrt(), d2.sqrt()))
}
fn cir_tri(r: &mut Rng) -> Q {
    let n = r.pick(&[25.0, 50.0, 65.0]); let o = offsets(n); let [a, b] = [r.int(-3.0, 4.0), r.int(-3.0, 4.0)]; let (u, w) = r.until(|r| (r.pick(&o), r.pick(&o)), |(u, w)| (u[0] * w[1] - u[1] * w[0]).abs() > 1.0 && u[0] != w[0] && u[0] != -w[0]);
    let (p, q, c) = ([a + u[0], b + u[1]], [a - u[0], b - u[1]], [a + w[0], b + w[1]]); let (m1, m2) = (fr(c[1] - p[1], c[0] - p[0]), fr(c[1] - q[1], c[0] - q[0])); let ar = (u[0] * w[1] - u[1] * w[0]).abs();
    let sq = |p: [f64; 2], q: [f64; 2]| pw(p[0] - q[0], 2.0) + pw(p[1] - q[1], 2.0);
    qs(t!(r"The points $A(${p[0]},\,${p[1]})$, $B(${q[0]},\,${q[1]})$ and $C(${c[0]},\,${c[1]})$ lie on a circle."), vec![
        p_(r"Show that angle $ACB$ is a right angle.", written(), ms![t!(r"M1 Finds $AC^2=${sq(p, c)}$, $BC^2=${sq(q, c)}$ and $AB^2=${sq(p, q)}$ (or the gradients $${m1}$ and $${m2}$)"), t!(r"A1 $${sq(p, c)}+${sq(q, c)}=${sq(p, q)}$ (or the gradients multiply to $-1$), so angle $ACB=90°$")]),
        p_("Find an equation of the circle.", eqn(circ(a, b, n)), ms![r"B1 States that $AB$ is a diameter, since the angle in a semicircle is $90°$", t!(r"M1 Centre is the midpoint of $AB$: $(${a},\,${b})$"), t!(r"A1 $${circ(a, b, n)}$")]),
        p_(r"Find the area of triangle $ABC$.", num(ar), ms![r"M1 $\frac{1}{2}\times AC\times BC$", t!(r"A1 ${ar}")])], eq(sq(p, c) + sq(q, c), sq(p, q)) && eq((sq(p, c) * sq(q, c)).sqrt() / 2.0, ar) && c[1] != p[1] && c[1] != q[1]).keep(c[1] != p[1] && c[1] != q[1])
}
// ================================================================ 7 Algebraic methods
fn prf_ded(r: &mut Rng) -> Q {
    let k = r.int(2.0, 5.0); let m = r.int(1.0, 6.0);
    let i = r.below(5); let (q, ms, v): (String, Vec<String>, Box<dyn Fn(f64) -> bool>) = match i {
        0 => ("Prove that the difference between the squares of two consecutive odd numbers is always a multiple of 8.".into(), ms![r"M1 Writes the numbers as $2n-1$ and $2n+1$, where $n$ is an integer", r"M1 $(2n+1)^2-(2n-1)^2=8n$", "A1 $8n$ is a multiple of 8, so the statement is true, with a clear conclusion"], Box::new(|n| ((2.0 * n + 1.0).powi(2) - (2.0 * n - 1.0).powi(2)) % 8.0 == 0.0)),
        1 => (t!(r"Prove that, for all integers $n$, $(${k}n+1)^2-(${k}n-1)^2$ is a multiple of ${4.0 * k}."), ms![t!(r"M1 Expands both: $${k * k}n^2+${2.0 * k}n+1$ and $${k * k}n^2-${2.0 * k}n+1$"), t!(r"A1 The difference is $${4.0 * k}n$"), t!(r"A1 $n$ is an integer, so this is a multiple of ${4.0 * k}")], Box::new(move |n| ((k * n + 1.0).powi(2) - (k * n - 1.0).powi(2)) % (4.0 * k) == 0.0)),
        2 => (t!(r"Prove that $x^2-${2.0 * k}x+${k * k + m}$ is positive for all real values of $x$."), ms![t!(r"M1 Completes the square: $(x-${k})^2+${m}$"), t!(r"M1 States that $(x-${k})^2\ge 0$ for all real $x$"), t!(r"A1 So the expression is at least ${m}, and is therefore always positive")], Box::new(move |x| x * x - 2.0 * k * x + k * k + m > 0.0)),
        3 => ("Prove that the sum of the squares of any two consecutive integers is always odd.".into(), ms![r"M1 Writes the integers as $n$ and $n+1$", r"M1 $n^2+(n+1)^2=2n^2+2n+1=2(n^2+n)+1$", "A1 $n^2+n$ is an integer, so this is one more than an even number and is odd"], Box::new(|n| (n * n + (n + 1.0) * (n + 1.0)) % 2.0 == 1.0)),
        _ => (t!(r"Prove that the sum of any ${2.0 * k - 1.0} consecutive integers is a multiple of ${2.0 * k - 1.0}."), ms![t!(r"M1 Writes the integers as $n-${k - 1.0},\,\ldots,\,n,\,\ldots,\,n+${k - 1.0}$, where $n$ is an integer"), t!(r"A1 The constants cancel in pairs, so the sum is $${2.0 * k - 1.0}n$"), t!(r"A1 $n$ is an integer, so this is a multiple of ${2.0 * k - 1.0}")], Box::new(move |n| { let c = 2.0 * k - 1.0; (0..c as i32).map(|j| n + j as f64).sum::<f64>() % c == 0.0 })),
    };
    one(q, written(), ms, (1..30).all(|n| v(n as f64)))
}
fn prf_exh(r: &mut Rng) -> Q {
    let p = r.pick(&[5.0, 7.0, 11.0, 13.0, 17.0, 19.0, 23.0]); let s = r.pick(&[1.0, -1.0]); let prime = |n: f64| n > 1.0 && (2..=(n.sqrt() as i64)).all(|d| n % d as f64 != 0.0);
    let f = |n: f64| n * n + s * n + p; let mut n = 1.0; while prime(f(n)) { n += 1.0; } let v = f(n); let d = (2..).find(|d| v % *d as f64 == 0.0).unwrap() as f64;
    let (q, ms) = r.pick(&[("Prove by exhaustion that the square of any integer is either a multiple of 3 or one more than a multiple of 3.", [r"M1 Considers the cases $n=3k$, $n=3k+1$ and $n=3k+2$", r"M1 $9k^2$; $9k^2+6k+1=3(3k^2+2k)+1$; $9k^2+12k+4=3(3k^2+4k+1)+1$", "A1 Every integer is one of these three types, so the statement is true for all integers"]),
        (r"Prove by exhaustion that $n^2+n$ is even for every integer $n$.", [r"M1 Considers the cases $n=2k$ and $n=2k+1$", r"M1 $4k^2+2k=2(2k^2+k)$ and $(2k+1)^2+(2k+1)=2(2k^2+3k+1)$", "A1 Every integer is even or odd, and the result is even in both cases"])]);
    qs("This question is about methods of proof.", vec![
        p_(t!(r"A student claims that $n^2${sc(s)}n+${p}$ is prime for every positive integer $n$. Find the smallest value of $n$ that is a counter-example."), num(n).pre("n="), ms!["M1 Tests values of $n$ in order", t!(r"A1 $n=${n}$ gives $${v}=${d}\times ${v / d}$, which is not prime")]),
        p_(q, written(), ms_of(&ms))], !prime(v) && (1..n as i32).all(|k| prime(f(k as f64))))
}
// ================================================================ 8 The binomial expansion
fn bin_pas(r: &mut Rng) -> Q {
    let [a, b, n] = r.until(|r| [r.int(1.0, 3.0), r.nz(-4.0, 4.0), r.int(3.0, 5.0)], |&[a, b, n]| pw(a.max(b.abs()), n) < 260.0 && b != 1.0); let c: Vec<f64> = (0..=n as i32).map(|k| nCr(n, k as f64) * pw(a, n - k as f64) * pw(b, k as f64)).collect();
    let up: Vec<f64> = c.iter().rev().cloned().collect(); let e = poly(&up); let rowp = (0..=n as i32).map(|k| js(nCr(n, k as f64))).collect::<Vec<_>>().join(", ");
    let s = c.iter().enumerate().map(|(k, &v)| match k { 0 => js(v), 1 => sc(v) + "x", k => sc(v) + &format!("x^{k}") }).collect::<String>();
    one(t!(r"Use Pascal's triangle to expand $(${a}${sc(b)}x)^${n}$, simplifying each term."), expr(&e).show(&s), ms![t!(r"B1 Uses the row $${rowp}$"), t!(r"M1 Multiplies each by the correct powers of $${a}$ and $(${co(b)}x)$"), "A1 At least three terms correct", t!(r"A1 $${s}$")], eq(fn_of(&e)(0.7) + 99.0, pw(a + b * 0.7, n) + 99.0))
}
fn bin_fact(r: &mut Rng) -> Q {
    let [n, k] = r.until(|r| [r.int(6.0, 12.0), r.int(2.0, 5.0)], |&[n, k]| k < n - 1.0); let m = r.int(6.0, 20.0); let v = m * (m - 1.0) / 2.0;
    qs("Answer these questions about factorials.", vec![
        p_(t!(r"Find the value of $\binom{${n}}{${k}}$."), num(nCr(n, k)), ms![t!(r"B1 $\frac{${n}!}{${k}!\,${n - k}!}=${nCr(n, k)}$")]),
        p_(t!(r"Given that $\binom{n}{2}=${v}$, find the value of $n$."), num(m).pre("n="), ms![t!(r"M1 $\frac{n(n-1)}{2}=${v}$"), t!(r"M1 $n^2-n-${2.0 * v}=0$, so $(n-${m})(n+${m - 1.0})=0$"), t!(r"A1 $n=${m}$, since $n$ must be positive")])], eq(nCr(m, 2.0), v) && eq(factorial(n) / factorial(k) / factorial(n - k), nCr(n, k)))
}
// ================================================================ 9 Trigonometric ratios
fn tri_sine(r: &mut Rng) -> Q {
    let [a, b, s] = r.until(|r| [r.int(35.0, 80.0), r.int(30.0, 75.0), r.int(5.0, 18.0)], |&[a, b, _]| a + b < 135.0 && a != b); let c = 180.0 - a - b; let y = s * dsin(b) / dsin(a); let ar = 0.5 * s * y * dsin(c); let z = s * dsin(c) / dsin(a);
    qs(t!(r#"In triangle $ABC$, angle $A=${a}°$, angle $B=${b}°$ and $BC=${s}$ cm.${dia::poly(&[[0.0, 0.0], [z, 0.0], [y * dcos(a), y * dsin(a)]], &['A'.to_string(), 'B'.to_string(), 'C'.to_string()], &[String::new(), t!(r"${s} cm")], Some((0, t!(r"${a}°"))))}"#), vec![
        p_(r"Find the length of $AC$, to 3 significant figures.", num(y).sf(3.0).unit("cm"), ms![t!(r"M1 $\frac{AC}{\sin ${b}°}=\frac{${s}}{\sin ${a}°}$"), t!(r"A1 $${sf(y, 3.0)}$ cm")]),
        p_("Find the area of the triangle, to 3 significant figures.", num(ar).tol(ar * 0.006).show(sf(ar, 3.0)).unit("cm²"), ms![t!(r"M1 $\frac{1}{2}\times ${s}\times AC\times\sin ${c}°$"), t!(r"A1 $${sf(ar, 3.0)}$ cm²")])], eq(hyp(&[y * dcos(a) - z, y * dsin(a)]), s))
}
fn tri_area(r: &mut Rng) -> Q {
    let [a, b, k] = r.until(|r| [r.int(5.0, 14.0), r.int(5.0, 14.0), r.int(15.0, 60.0)], |&[a, b, k]| { let s = 2.0 * k / (a * b); a != b && s > 0.4 && s < 0.96 }); let x = (2.0 * k / (a * b)).asin() * DEG; let c = (a * a + b * b - 2.0 * a * b * dcos(180.0 - x)).sqrt();
    qs(t!(r"In triangle $PQR$, $PQ=${a}$ cm, $PR=${b}$ cm and the area of the triangle is ${k} cm²."), vec![
        p_(r"Find the two possible sizes of angle $QPR$, to 1 decimal place.", set(vals![x, 180.0 - x]).dp(1.0).pre("P=").unit("°"), ms![t!(r"M1 $\frac{1}{2}\times ${a}\times ${b}\times\sin P=${k}$"), t!(r"A1 $${dp(x, 1.0)}°$"), t!(r"A1 $180°-${dp(x, 1.0)}°=${dp(180.0 - x, 1.0)}°$")]),
        p_(r"Given that angle $QPR$ is obtuse, find the length of $QR$, to 3 significant figures.", num(c).tol(c * 0.006).show(sf(c, 3.0)).unit("cm"), ms![t!(r"M1 $QR^2=${a}^2+${b}^2-2\times ${a}\times ${b}\cos ${dp(180.0 - x, 1.0)}°$"), t!(r"A1 $${sf(c, 3.0)}$ cm")])], eq(0.5 * a * b * dsin(180.0 - x), k))
}
fn tri_prob(r: &mut Rng) -> Q {
    let [d1, b1, d2, b2] = r.until(|r| [r.int(5.0, 20.0), 5.0 * r.int(4.0, 16.0), r.int(5.0, 20.0), 5.0 * r.int(20.0, 34.0)], |&[d1, b1, d2, b2]| { let t = b2 - b1; t > 30.0 && t < 120.0 && d1 != d2 });
    let (x, y) = (d1 * dsin(b1) + d2 * dsin(b2), d1 * dcos(b1) + d2 * dcos(b2)); let d = hyp(&[x, y]); let int = 180.0 - (b2 - b1); let br = (x.atan2(y) * DEG + 360.0) % 360.0; if (br - rnd(br)).abs() > 0.42 { return Q::retry(); } let ang = br - b1;
    qs(t!(r"A ship leaves a port $P$ and sails ${d1} km on a bearing of ${pad(&js(b1), 3, '0')}° to a buoy $Q$. It then sails ${d2} km on a bearing of ${b2}° to a harbour $R$."), vec![
        p_(r"Find the size of angle $PQR$.", num(int).unit("°"), ms![t!(r"B1 $180°-(${b2}°-${b1}°)=${int}°$")]),
        p_(r"Find the distance $PR$, to 3 significant figures.", num(d).tol(d * 0.006).show(sf(d, 3.0)).unit("km"), ms![t!(r"M1 $PR^2=${d1}^2+${d2}^2-2\times ${d1}\times ${d2}\cos ${int}°$"), t!(r"A1 $${sf(d, 3.0)}$ km")]),
        p_(r"Find the bearing of $R$ from $P$, to the nearest degree.", num(rnd(br)).tol(1.0).unit("°"), ms![t!(r"M1 $\frac{\sin QPR}{${d2}}=\frac{\sin ${int}°}{PR}$, or the cosine rule"), t!(r"A1 Angle $QPR=${dp(ang, 1.0)}°$"), t!(r#"A1 Bearing $${pad(&js(rnd(br)), 3, '0')}°$"#)])], eq(d * d, d1 * d1 + d2 * d2 - 2.0 * d1 * d2 * dcos(int)) && eq(d * d1 * dcos(ang), (d * d + d1 * d1 - d2 * d2) / 2.0))
}
fn tri_graph(r: &mut Rng) -> Q {
    let s = r.bool(); let f = if s { "sin" } else { "cos" }; let (lo, hi) = r.pick(&[(0.0, 360.0), (-180.0, 180.0), (-90.0, 270.0)]); let g = move |x: f64| if s { dsin(x) } else { dcos(x) };
    let at = |v: f64| -> Vec<f64> { (0..=((hi - lo) / 90.0) as i32).map(|i| lo + 90.0 * i as f64).filter(|&x| (g(x) - v).abs() < 1e-9).collect() }; let (z, m) = (at(0.0), at(-1.0)); if m.len() != 1 || z.is_empty() { return Q::retry(); }
    let l = |v: &[f64]| v.iter().map(|x| t!(r"$${x}°$")).collect::<Vec<_>>().join(", ");
    qs(t!(r"The graph of $y=\${f} x$ is drawn for $${lo}°\le x\le ${hi}°$."), vec![
        p_(r"Find the values of $x$ where the graph crosses or meets the $x$-axis.", set(vals_of(&z)).unit("°"), ms![t!(r"B1 ${l(&z)}")]),
        p_("Find the coordinates of the minimum point.", pt(vals![m[0], -1.0]), ms![t!(r"B1 $(${m[0]}°,\,-1)$")]),
        p_(r"What is the period of the graph of $y=\tan x$?", mcq(r, "$180°$", ms!["$360°$", "$90°$", "$270°$"]), ms!["B1 $180°$"])], eq(g(m[0]), -1.0) && (dtan(37.0) - dtan(217.0)).abs() < 1e-9)
}
fn tri_trans(r: &mut Rng) -> Q {
    let s = r.bool(); let (f, k, a, b) = (if s { "sin" } else { "cos" }, 10.0 * r.int(1.0, 7.0), r.int(2.0, 6.0), r.int(2.0, 4.0)); let mx = if s { 90.0 - k } else { 360.0 - k }; let z = if s { 180.0 - k } else { 90.0 - k };
    qs(t!(r"These questions are about transformations of $y=\${f} x$."), vec![
        p_(t!(r"For $0<x<360°$, find the coordinates of the maximum point of $y=\${f}(x+${k}°)$."), pt(vals![mx, 1.0]), ms![t!(r"M1 The graph moves ${k}° to the left"), t!(r"A1 $(${mx}°,\,1)$")]),
        p_(t!(r"Find the smallest positive value of $x$ for which $\${f}(x+${k}°)=0$."), num(z).unit("°").pre("x="), ms![t!(r"B1 $${z}°$")]),
        p_(t!(r"Write down the maximum value of $y=${a}\${f} ${b}x$."), num(a), ms![t!(r"B1 ${a}")]),
        p_(t!(r"Find the period of $y=${a}\${f} ${b}x$."), num(360.0 / b).unit("°"), ms![t!(r"B1 $\frac{360°}{${b}}=${360.0 / b}°$")]).traps(traps![(360.0 * b, "A stretch of scale factor one over b makes the period shorter.")])], { let g = |x: f64| if s { dsin(x + k) } else { dcos(x + k) }; eq(g(mx), 1.0) && g(z).abs() < 1e-9 && (1..z as i32).all(|x| g(x as f64).abs() > 1e-9) })
}
// ================================================================ 10 Trigonometric identities and equations
fn trg_quad(r: &mut Rng) -> Q {
    let (a, b, h) = r.pick(&[(3.0, 4.0, 5.0), (4.0, 3.0, 5.0), (5.0, 12.0, 13.0), (12.0, 5.0, 13.0), (8.0, 15.0, 17.0), (7.0, 24.0, 25.0)]); let i = r.below(3); // quadrants 2, 3, 4
    let (ss, cs) = [(1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)][i]; let rg = [r"90°<\theta<180°", r"180°<\theta<270°", r"270°<\theta<360°"][i]; let g = r.bool();
    let (k, kn, u, un, ks, us) = if g { (a, r"\sin", b, r"\cos", ss, cs) } else { (b, r"\cos", a, r"\sin", cs, ss) };
    qs(t!(r"Given that $${kn}\theta=${fr(ks * k, h)}$ and $${rg}$, find the exact value of:"), vec![
        p_(t!(r"$${un}\theta$"), num(frs(us * u, h)), ms![t!(r"M1 $${un}^2\theta=1-\left(${fr(ks * k, h)}\right)^2=${fr(u * u, h * h)}$"), t!(r#"A1 $${fr(us * u, h)}$, ${if us < 0.0 { "negative" } else { "positive" }} in this quadrant"#)]),
        p_(r"$\tan\theta$", num(frs(ss * a, cs * b)), ms![r"M1 $\tan\theta=\frac{\sin\theta}{\cos\theta}$", t!(r"A1 $${fr(ss * a, cs * b)}$")])], eq(a * a + b * b, h * h) && { let th = (ss * a).atan2(cs * b) * DEG; let th = (th + 360.0) % 360.0; th > 90.0 * (i + 1) as f64 && th < 90.0 * (i + 2) as f64 })
}
pub fn exact_trig(f: &str, x: f64) -> (String, String) {
    let v = match f { "sin" => dsin(x), "cos" => dcos(x), _ => dtan(x) }; let s = if v < 0.0 { "-" } else { "" }; let a = v.abs();
    let (t, l) = [(0.5, "1/2", r"\frac{1}{2}"), (0.5f64.sqrt(), "sqrt(2)/2", r"\frac{\sqrt{2}}{2}"), (0.75f64.sqrt(), "sqrt(3)/2", r"\frac{\sqrt{3}}{2}"), (1.0, "1", "1"), (3f64.sqrt(), "sqrt(3)", r"\sqrt{3}"), (1.0 / 3f64.sqrt(), "sqrt(3)/3", r"\frac{\sqrt{3}}{3}"), (0.0, "0", "0")].iter().find(|e| (e.0 - a).abs() < 1e-9).map(|e| (e.1, e.2)).unwrap();
    (format!("{s}{t}"), format!("{s}{l}"))
}
fn trg_exact(r: &mut Rng) -> Q {
    let [p, q] = [r.int(2.0, 8.0), r.int(2.0, 6.0)]; let [a, b] = [r.pick(&[30.0, 45.0, 60.0]), r.pick(&[30.0, 60.0])]; let (n, d) = if a == 30.0 { (1.0, 4.0) } else if a == 45.0 { (1.0, 2.0) } else { (3.0, 4.0) }; let (n2, d2) = if b == 30.0 { (1.0, 3.0) } else { (3.0, 1.0) };
    let (nn, dd) = (p * n * d2 + q * n2 * d, d * d2); let f = r.pick(&["sin", "cos"]); let x = r.pick(&[120.0, 135.0, 150.0, 210.0, 225.0, 240.0, 300.0, 315.0, 330.0]); let (s, l) = exact_trig(f, x); let g = r.pick(&[120.0, 135.0, 150.0, 225.0, 240.0, 300.0]); let (s2, l2) = exact_trig("tan", g);
    qs("Do not use a calculator for this question. Give exact answers.", vec![
        p_(t!(r"Find the value of $${p}\sin^{2}${a}°+${q}\tan^{2}${b}°$."), num(frs(nn, dd)), ms![t!(r"B1 $\sin^{2}${a}°=${fr(n, d)}$ and $\tan^{2}${b}°=${fr(n2, d2)}$"), t!(r"B1 $${fr(nn, dd)}$")]),
        p_(t!(r"Write down the value of $\${f} ${x}°$."), num(s).show(&l), ms![t!(r"B1 $${l}$")]),
        p_(t!(r"Write down the value of $\tan ${g}°$."), num(s2).show(&l2), ms![t!(r"B1 $${l2}$")])], eq(nn / dd, p * pw(dsin(a), 2.0) + q * pw(dtan(b), 2.0)))
}
fn trg_prove(r: &mut Rng) -> Q {
    type F = fn(f64) -> f64;
    let (q, ms, f, g): (&str, [&str; 3], F, F) = [
        (r"\frac{\sin^2\theta}{1-\cos\theta}\equiv 1+\cos\theta", [r"M1 Replaces $\sin^2\theta$ by $1-\cos^2\theta$", r"M1 Factorises: $\frac{(1-\cos\theta)(1+\cos\theta)}{1-\cos\theta}$", r"A1 Cancels to reach $1+\cos\theta$, with no errors"], (|x| x.sin().powi(2) / (1.0 - x.cos())) as F, (|x| 1.0 + x.cos()) as F),
        (r"\tan\theta+\frac{1}{\tan\theta}\equiv\frac{1}{\sin\theta\cos\theta}", [r"M1 Uses $\tan\theta=\frac{\sin\theta}{\cos\theta}$", r"M1 Common denominator: $\frac{\sin^2\theta+\cos^2\theta}{\sin\theta\cos\theta}$", r"A1 Uses $\sin^2\theta+\cos^2\theta=1$ to finish, with no errors"], |x| x.tan() + 1.0 / x.tan(), |x| 1.0 / (x.sin() * x.cos())),
        (r"(\sin\theta+\cos\theta)^2+(\sin\theta-\cos\theta)^2\equiv 2", [r"M1 Expands both brackets", r"M1 The $2\sin\theta\cos\theta$ terms cancel, leaving $2\sin^2\theta+2\cos^2\theta$", r"A1 Uses $\sin^2\theta+\cos^2\theta=1$ to reach 2"], |x| (x.sin() + x.cos()).powi(2) + (x.sin() - x.cos()).powi(2), |_| 2.0),
        (r"\cos^4\theta-\sin^4\theta\equiv 2\cos^2\theta-1", [r"M1 Difference of two squares: $(\cos^2\theta+\sin^2\theta)(\cos^2\theta-\sin^2\theta)$", r"M1 Uses $\cos^2\theta+\sin^2\theta=1$ to get $\cos^2\theta-\sin^2\theta$", r"A1 Replaces $\sin^2\theta$ by $1-\cos^2\theta$ to finish, with no errors"], |x| x.cos().powi(4) - x.sin().powi(4), |x| 2.0 * x.cos().powi(2) - 1.0)][r.below(4)];
    one(t!(r"Prove the identity $${q}$."), written(), ms_of(&ms), [0.3, 0.8, 1.1, 2.0].iter().all(|&x| eq(f(x), g(x))))
}
fn trg_simple(r: &mut Rng) -> Q {
    let i = r.below(3); let f = ["sin", "cos", "tan"][i]; let (a, b) = r.until(|r| (r.int(2.0, 9.0), r.nz(-8.0, 8.0)), |&(a, b)| b.abs() < a && gcd(a, b) == 1.0 && b.abs() * 2.0 != a); let k = b / a;
    let s = sorted(&match i { 0 => { let x = k.asin() * DEG; [(x + 360.0) % 360.0, 180.0 - x] } 1 => { let x = k.acos() * DEG; [x, 360.0 - x] } _ => { let x = (k.atan() * DEG + 180.0) % 180.0; [x, x + 180.0] } });
    let rule = [r"$180°-x$", r"$360°-x$", r"$x+180°$"][i];
    one(t!(r"Solve $${a}\${f} x=${b}$ for $0\le x<360°$, giving your answers to 1 decimal place."), set(vals_of(&s)).dp(1.0).unit("°"), ms![t!(r"M1 $\${f} x=${fr(b, a)}$ and uses the inverse function"), t!(r"A1 One correct value: $${dp(s[0], 1.0)}°$ or $${dp(s[1], 1.0)}°$"), t!(r"A1 Uses ${rule} to find the other: $${dp(s[0], 1.0)}°$ and $${dp(s[1], 1.0)}°$")], s.iter().all(|&x| eq(match i { 0 => dsin(x), 1 => dcos(x), _ => dtan(x) } + 2.0, k + 2.0) && x >= 0.0 && x < 360.0))
}
// ================================================================ 11 Vectors
fn vec_geo(r: &mut Rng) -> Q {
    let k = r.int(2.0, 4.0); let c = |x: f64| if x == 1.0 { String::new() } else { js(x) }; let (ab, om) = (t!("${js(k - 1.0)}a+c"), t!("(${js(k + 1.0)}a+c)/2"));
    qs(t!(r"$OABC$ is a trapezium with $\overrightarrow{OA}=\mathbf{a}$, $\overrightarrow{OC}=\mathbf{c}$ and $\overrightarrow{CB}=${k}\mathbf{a}$. $M$ is the midpoint of $AB$."), vec![
        p_(r"Find $\overrightarrow{AB}$ in terms of $\mathbf{a}$ and $\mathbf{c}$.", expr(&ab).vars(&["a", "c"]).show(t!(r"${c(k - 1.0)}\mathbf{a}+\mathbf{c}")), ms![r"M1 $\overrightarrow{AB}=\overrightarrow{AO}+\overrightarrow{OC}+\overrightarrow{CB}$", t!(r"A1 $${c(k - 1.0)}\mathbf{a}+\mathbf{c}$")]),
        p_(r"Find $\overrightarrow{OM}$ in terms of $\mathbf{a}$ and $\mathbf{c}$.", expr(&om).vars(&["a", "c"]).show(t!(r"\frac{${k + 1.0}}{2}\mathbf{a}+\frac{1}{2}\mathbf{c}")), ms![r"M1 $\overrightarrow{OM}=\overrightarrow{OA}+\frac{1}{2}\overrightarrow{AB}$", t!(r"A1 $\frac{${k + 1.0}}{2}\mathbf{a}+\frac{1}{2}\mathbf{c}$")]),
        p_(t!(r"The vector $${2.0 * (k + 1.0)}\mathbf{a}+\lambda\mathbf{c}$ is parallel to $\overrightarrow{OM}$. Find $\lambda$."), num(2.0).pre(r"\lambda="), ms![r"B1 $\lambda=2$"])], { let (a, c) = ([1.0, 0.0], [0.3, 2.0]); let b = [c[0] + k * a[0], c[1]]; eq((a[0] + b[0]) / 2.0, (k + 1.0) / 2.0 + 0.15) })
}
fn vec_unit(r: &mut Rng) -> Q {
    let (a, b, h) = r.pick(&[(3.0, 4.0, 5.0), (4.0, 3.0, 5.0), (5.0, 12.0, 13.0), (8.0, 15.0, 17.0), (7.0, 24.0, 25.0), (20.0, 21.0, 29.0)]); let (s, u) = (r.pick(&[1.0f64, -1.0]), r.pick(&[1.0f64, -1.0])); let (x, y) = (a * s, b * u); let th = y.atan2(x) * DEG; let m = r.int(2.0, 5.0);
    qs(t!(r"The vector $\mathbf{v}=${ijk(&[x, y])}$."), vec![
        p_(r"Find $|\mathbf{v}|$.", num(h), ms![t!(r"B1 $\sqrt{${a * a}+${b * b}}=${h}$")]),
        p_(r"Find a unit vector in the direction of $\mathbf{v}$.", vec_(&[x / h, y / h]).show(""), ms![r"M1 Divides $\mathbf{v}$ by its magnitude", t!(r"A1 $\frac{1}{${h}}(${ijk(&[x, y])})$")]),
        p_(t!(r"Find the vector of magnitude ${m * h} in the direction of $\mathbf{v}$."), vec_(&[m * x, m * y]), ms![t!(r"B1 $${ijk(&[m * x, m * y])}$")]),
        p_(r"Find the size of the angle between $\mathbf{v}$ and the positive $x$-axis, to 1 decimal place.", num(th.abs()).dp(1.0).unit("°"), ms![t!(r"M1 $\tan\alpha=\frac{${b}}{${a}}$"), t!(r"A1 $${dp(th.abs(), 1.0)}°$")])], eq(hyp(&[x, y]), h) && eq(h * dcos(th.abs()), x))
}
// ================================================================ 12 Differentiation
fn dif_chord(r: &mut Rng) -> Q {
    let [a, k] = [r.int(1.0, 5.0), r.int(1.0, 3.0)]; let f = move |x: f64| k * x * x; let g = |h: f64| (f(a + h) - f(a)) / h; let e = t!("${2.0 * k * a}+${k}h");
    qs(t!(r"The point $A$ on the curve $y=${co(k)}x^2$ has $x$-coordinate ${a}. The point $B$ on the curve has $x$-coordinate $${a}+h$."), vec![
        p_(r"Find the gradient of the chord $AB$ when $h=0.1$.", num(round(g(0.1), 6.0)).tol(0.0005), ms![t!(r"M1 $\frac{${nm(f(a + 0.1))}-${f(a)}}{0.1}$"), t!(r"A1 $${nm(round(g(0.1), 6.0))}$")]),
        p_(r"Find, in terms of $h$, the gradient of the chord $AB$, in its simplest form.", expr(&e).vars(&["h"]), ms![t!(r"M1 $\frac{${co(k)}(${a}+h)^2-${f(a)}}{h}$"), t!(r"A1 $${2.0 * k * a}+${co(k)}h$")]),
        p_(r"Hence state the gradient of the curve at $A$.", num(2.0 * k * a), ms![t!(r"B1 As $h\to 0$ the gradient tends to ${2.0 * k * a}")])], eq(deriv(f, a), 2.0 * k * a) && eq(g(0.1), 2.0 * k * a + k * 0.1))
}
fn dif_pow(r: &mut Rng) -> Q {
    let (n, d, x) = r.pick(&[(1.0f64, 2.0f64, 9.0f64), (1.0, 2.0, 16.0), (3.0, 2.0, 4.0), (3.0, 2.0, 25.0), (1.0, 3.0, 8.0), (2.0, 3.0, 27.0), (-1.0, 2.0, 4.0), (-2.0, 1.0, 2.0), (-3.0, 1.0, 2.0), (4.0, 1.0, 3.0), (-1.0, 1.0, 5.0)]); let p = n / d; let g = p * pw(x.powf(1.0 / d), n - d);
    let root = rnd(x.powf(1.0 / d)); let (a, b) = if n - d >= 0.0 { (n * pw(root, n - d), d) } else { (n, d * pw(root, d - n)) }; let e = t!("(${frs(n, d)})*x^(${frs(n - d, d)})");
    qs(t!(r"$f(x)=x^{${fr(n, d)}}$, $x>0$."), vec![
        p_(r"Find $f'(x)$.", expr(&e).pre("f'(x)=").show(t!(r"${fr(n, d)}x^{${fr(n - d, d)}}")), ms![t!(r"B1 $${fr(n, d)}x^{${fr(n - d, d)}}$")]),
        p_(t!(r"Find the exact value of $f'(${x})$."), num(frs(a, b)), ms![t!(r#"M1 Substitutes $x=${x}$ using $${if d == 1.0 { js(x) } else { t!(r"${x}^{${fr(1.0, d)}}=${root}") }}$"#), t!(r"A1 $${fr(a, b)}$")])], eq(deriv(|x| x.powf(p), x), g) && eq(a / b, g))
}
fn dif_quad(r: &mut Rng) -> Q {
    let [a, b, c, x0, x1] = r.until(|r| [r.nz(-4.0, 5.0), r.nz(-9.0, 9.0), r.nz(-9.0, 9.0), r.int(-3.0, 4.0), r.int(-3.0, 4.0)], |&[_, _, _, x0, x1]| x0 != x1); let d = poly(&[2.0 * a, b]); let y = |x: f64| a * x * x + b * x + c; let g = 2.0 * a * x1 + b;
    qs(t!(r"The curve $C$ has equation $y=${poly(&[a, b, c])}$."), vec![
        p_(r"Find $\frac{dy}{dx}$.", expr(&d).pre(r"\frac{dy}{dx}="), ms![t!(r"B1 $${d}$")]),
        p_(t!(r"Find the gradient of $C$ at the point where $x=${x0}$."), num(2.0 * a * x0 + b), ms![t!(r"B1 $${2.0 * a * x0 + b}$")]),
        p_(t!(r"Find the coordinates of the point on $C$ where the gradient is ${g}."), pt(vals![x1, y(x1)]), ms![t!(r"M1 $${d}=${g}$"), t!(r"A1 $x=${x1}$"), t!(r"A1 $(${x1},\,${y(x1)})$")])], eq(deriv(y, x1), g))
}
fn dif_inc(r: &mut Rng) -> Q {
    let [p, k, c] = [r.nz(-4.0, 4.0), r.int(1.0, 6.0), r.int(-8.0, 8.0)]; let f = poly(&[1.0, 3.0 * p, 3.0 * p * p + k, c]); let d = poly(&[3.0, 6.0 * p, 3.0 * p * p + k]); let g = fn_of(&f);
    qs(t!(r"$f(x)=${f}$"), vec![
        p_(r"Find $f'(x)$.", expr(&d).pre("f'(x)="), ms![t!(r"B1 $${d}$")]),
        p_(r"Write $f'(x)$ in the form $3(x+a)^2+b$. Enter $(a, b)$.", pt(vals![p, k]), ms![t!(r"M1 $3\left(x^2${sc(2.0 * p)}x\right)+${3.0 * p * p + k}$"), t!(r"A1 $3(x${sg(p)})^2+${k}$")]),
        p_(r"Hence explain why $f(x)$ is an increasing function for all real $x$.", written(), ms![t!(r"B1 $(x${sg(p)})^2\ge 0$, so $f'(x)\ge ${k}>0$ for all $x$, which means $f(x)$ is increasing")])], eq(deriv(&*g, 1.3), 3.0 * pw(1.3 + p, 2.0) + k))
}
fn dif_sec(r: &mut Rng) -> Q {
    let [a, b, n] = [r.int(1.0, 4.0), r.nz(-6.0, 6.0), r.int(3.0, 5.0)]; let x0 = r.pick(&[1.0, 2.0]); let (f, d1, d2) = (t!("${a}x^${n}+(${b})/x"), t!("${a * n}x^${n - 1.0}-(${b})/x^2"), t!("${a * n * (n - 1.0)}x^${n - 2.0}+(${2.0 * b})/x^3")); let at = fn_of(&d2)(x0);
    let t = |c: f64, b: f64, p: f64, q: &str| t!(r#"${co(c)}x^{${p}}${if b < 0.0 { "-" } else { "+" }}\frac{${b.abs()}}{${q}}"#).replace("x^{1}", "x");
    qs(t!(r#"$y=${t(a, b, n, "x")}$, $x\ne 0$."#), vec![
        p_(r"Find $\frac{dy}{dx}$.", expr(&d1).pre(r"\frac{dy}{dx}=").show(t(a * n, -b, n - 1.0, "x^2")), ms![t!(r"M1 Writes the second term as $${co(b)}x^{-1}$ and reduces a power by one"), t!(r#"A1 $${t(a * n, -b, n - 1.0, "x^2")}$"#)]),
        p_(r"Find $\frac{d^2y}{dx^2}$.", expr(&d2).pre(r"\frac{d^2y}{dx^2}=").show(t(a * n * (n - 1.0), 2.0 * b, n - 2.0, "x^3")), ms![t!(r#"B1 $${t(a * n * (n - 1.0), 2.0 * b, n - 2.0, "x^3")}$"#)]),
        p_(t!(r"Find the value of $\frac{d^2y}{dx^2}$ when $x=${x0}$."), num(at), ms![t!(r"B1 $${nm(at)}$")])], eq_tol(deriv2(&*fn_of(&f), x0), at, 1e-4) && eq(deriv(&*fn_of(&f), 1.4), fn_of(&d1)(1.4)))
}
fn dif_sketch(r: &mut Rng) -> Q {
    let [p, q] = r.until(|r| [r.int(-4.0, 1.0), r.int(0.0, 5.0)], |&[p, q]| q - p > 1.0 && q - p < 6.0); let s = r.pick(&[1.0, -1.0]); let f = move |x: f64| s * (x * x * x / 3.0 - (p + q) * x * x / 2.0 + p * q * x); let w = (f(p) - f(q)).abs(); let (lo, hi) = (f(p).min(f(q)) - w * 0.6, f(p).max(f(q)) + w * 0.6);
    let o = |a: &str, u: f64, v: f64| t!(r"A parabola with a ${a} point, crossing the $x$-axis at $x=${u}$ and $x=${v}$"); let (a, b) = if s > 0.0 { ("minimum", "maximum") } else { ("maximum", "minimum") }; let inc = if s > 0.0 { t!("x<${p} or x>${q}") } else { t!("${p}<x<${q}") };
    qs(t!(r"The diagram shows the curve $y=f(x)$, where $f(x)$ is a cubic. Its turning points have $x$-coordinates $${p}$ and $${q}$.${dia::curve(&[&f], Curve::new([p - 1.2, q + 1.2], [lo, hi]).marks(vec![(p, f(p), js(p)), (q, f(q), js(q))]))}"), vec![
        p_(r"Which describes the graph of the gradient function, $y=f'(x)$?", mcq(r, o(a, p, q), vec![o(b, p, q), o(a, -q, -p), "A straight line crossing the $x$-axis once".to_string()]), ms![t!(r"M1 $f'(x)=0$ at the turning points, $x=${p}$ and $x=${q}$"), t!(r#"A1 $f'(x)$ is ${if s > 0.0 { "negative" } else { "positive" }} between them, so the parabola has a ${a} point"#)]),
        p_(r"Find the values of $x$ for which $f'(x)>0$.", ineq(inc.clone(), "x"), ms![t!(r#"B1 $${inc.replace(" or ", "\\text{ or }")}$, where the curve slopes upwards"#)])], p + q != 0.0 && eq(deriv(f, p) + 1.0, 1.0)).keep(p + q != 0.0)
}
// ================================================================ 13 Integration
fn int_pow(r: &mut Rng) -> Q {
    let [a, b] = [r.int(1.0, 5.0), r.int(2.0, 6.0)]; let e = t!("${a * a}x^2/2+${frs(4.0 * a * b, 3.0)}*x^(3/2)+${b * b}x"); let sh = t!(r"${if a * a % 2.0 == 0.0 { co(a * a / 2.0) } else { fr(a * a, 2.0) }}x^2+${fr(4.0 * a * b, 3.0)}x^{\frac{3}{2}}+${b * b}x");
    one(t!(r"Find $\int(${co(a)}\sqrt{x}\left(${co(a)}\sqrt{x}+${2.0 * b}\right)+${b * b})\,dx$, $x>0$."), expr(&e).plus_c().show(&sh), ms![t!(r"M1 Expands to $${co(a * a)}x+${2.0 * a * b}x^{\frac{1}{2}}+${b * b}$"), "M1 Raises at least one power by one and divides by the new power", "A1 Two terms correct", t!(r"A1 $${sh}+c$")], eq(deriv(&*fn_of(&e), 1.7), pw(a * 1.7f64.sqrt() + b, 2.0)))
}
fn int_ev(r: &mut Rng) -> Q {
    let [p, q, s] = [r.int(1.0, 4.0), r.nz(-6.0, 6.0), r.nz(-5.0, 5.0)]; let k = r.pick(&[4.0f64, 9.0]); let m = k.sqrt(); let n = 2.0 * p * (k * k * k - 1.0) / 3.0 + 4.0 * q * (m - 1.0) + s * 2.0 * (k - 1.0); // twice the answer
    let f = move |x: f64| p * x * x + q / x.sqrt() + s; let i = t!(r"${if p == 3.0 { String::new() } else { fr(p, 3.0) }}x^3${sg(2.0 * q)}x^{\frac{1}{2}}${sc(s)}x");
    one(t!(r#"Evaluate $\int_1^{${k}}\left(${co(p)}x^2${if q < 0.0 { "-" } else { "+" }}\frac{${q.abs()}}{\sqrt{x}}${sg(s)}\right)dx$."#), num(n / 2.0), ms!["M1 Raises at least one power by one", t!(r"A1 $\left[${i}\right]_1^{${k}}$"), "M1 Substitutes both limits and subtracts the right way round", t!(r"A1 $${nm(n / 2.0)}$")], eq(integrate(f, 1.0, k) + 60.0, n / 2.0 + 60.0))
}
fn int_under(r: &mut Rng) -> Q {
    let [p, q, k] = [r.int(0.0, 3.0), r.int(4.0, 7.0), r.int(1.0, 2.0)]; let f = move |x: f64| k * (x - p) * (q - x); let w = q - p; let a = frs(k * w * w * w, 6.0); let top = f((p + q) / 2.0); let e = poly(&[-k, k * (p + q), -k * p * q]);
    qs(t!(r#"The diagram shows the curve $y=${e}$. The shaded region $R$ is bounded by the curve and the $x$-axis.${dia::curve(&[&f], Curve::new([-1.0, q + 1.5], [-top * 0.35, top * 1.25]).label("R", (p + q) / 2.0, top * 0.4).shade(&f, &|_| 0.0, p, q))}"#), vec![
        p_(r"Find the $x$-coordinates of the points where the curve meets the $x$-axis.", set(vals![p, q]), ms![t!(r"B1 $x=${p}$ and $x=${q}$")]),
        p_(r"Use calculus to find the exact area of $R$.", num(&a), ms!["M1 Integrates, raising at least one power by one", t!(r#"A1 $${fr(-k, 3.0)}x^3+${fr(k * (p + q), 2.0)}x^2${if p == 0.0 { String::new() } else { sg(-k * p * q) + "x" }}$"#), t!(r"M1 Uses the limits ${p} and ${q}"), t!(r"A1 $${fr(k * w * w * w, 6.0)}$")])], eq(integrate(f, p, q), val(&a)))
}
// ================================================================ 14 Exponentials and logarithms
fn exp_graph(r: &mut Rng) -> Q {
    let [b, k] = [r.int(2.0, 5.0), r.nz(-6.0, 6.0)]; let g = r.int(2.0, 3.0); let y = pw(b, g) + k;
    qs(t!(r"The curve $C$ has equation $y=${b}^x${sg(k)}$."), vec![
        p_(r"Find the $y$-coordinate of the point where $C$ crosses the $y$-axis.", num(1.0 + k), ms![t!(r"B1 $${b}^0${sg(k)}=${1.0 + k}$")]),
        p_(r"Write down the equation of the asymptote to $C$.", eqn(t!("y=${k}")), ms![t!(r"B1 $y=${k}$")]),
        p_(t!(r"The point $(p,\,${y})$ lies on $C$. Find the value of $p$."), num(g).pre("p="), ms![t!(r"M1 $${b}^p=${pw(b, g)}$"), t!(r"A1 $p=${g}$")]),
        p_(t!(r"How is the graph of $y=\left(\frac{1}{${b}}\right)^x$ related to the graph of $y=${b}^x$?"), mcq(r, "It is a reflection in the $y$-axis", ms!["It is a reflection in the $x$-axis", t!(r"It is a stretch, scale factor $\frac{1}{${b}}$, parallel to the $y$-axis"), "It is a translation to the left"]), ms![t!(r"B1 $\left(\frac{1}{${b}}\right)^x=${b}^{-x}$, so it is a reflection in the $y$-axis")])], eq(pw(b, g) + k, y))
}
fn exp_diff(r: &mut Rng) -> Q {
    let [a, k, m] = r.until(|r| [r.int(2.0, 6.0), r.pick(&[-3.0, -2.0, 2.0, 3.0, 4.0, 5.0]), r.int(2.0, 9.0)], |&[a, _, m]| a != m); let d = t!("${a * k}e^(${k}x)"); let g = a * k * m; let x = t!("ln(${m})/(${k})");
    qs(t!(r"$y=${a}e^{${k}x}$"), vec![
        p_(r"Find $\frac{dy}{dx}$.", expr(&d).pre(r"\frac{dy}{dx}=").show(t!(r"${a * k}e^{${k}x}")), ms![t!(r"B1 $${a * k}e^{${k}x}$")]),
        p_(r"Find the gradient of the curve where it crosses the $y$-axis.", num(a * k), ms![t!(r"B1 $${a * k}$")]),
        p_(t!(r"Find the exact value of $x$ at which the gradient is ${g}."), num(&x).pre("x=").show(t!(r#"${if k < 0.0 { "-" } else { "" }}\frac{1}{${k.abs()}}\ln ${m}"#)), ms![t!(r"M1 $e^{${k}x}=${m}$"), t!(r"A1 $x=${fr(1.0, k)}\ln ${m}$")])], eq(a * k * (k * val(&x)).exp(), g))
}
fn log_def(r: &mut Rng) -> Q {
    let (b, n) = r.until(|r| (r.int(2.0, 7.0), r.int(2.0, 5.0)), |&(b, n)| pw(b, n) < 700.0); let v = pw(b, n); let (c, m) = r.until(|r| (r.int(2.0, 9.0), r.int(1.0, 3.0)), |&(c, m)| pw(c, m) < 130.0 && c != b); let (s, u) = r.until(|r| (r.int(3.0, 9.0), r.int(2.0, 4.0)), |&(s, u)| pw(s, u) < 1000.0);
    let half = r.pick(&[4.0f64, 9.0, 16.0, 25.0, 49.0]);
    qs("Answer these without a calculator.", vec![
        p_(t!(r"Which statement is equivalent to $${b}^${n}=${v}$?"), mcq(r, t!(r"$\log_{${b}}${v}=${n}$"), vec![t!(r"$\log_{${n}}${v}=${b}$"), t!(r"$\log_{${b}}${n}=${v}$"), t!(r"$\log_{${v}}${b}=${n}$")]), ms![t!(r"B1 $\log_{${b}}${v}=${n}$")]),
        p_(t!(r"Find the value of $\log_{${c}}\frac{1}{${pw(c, m)}}$."), num(-m), ms![t!(r"B1 $${c}^{-${m}}=\frac{1}{${pw(c, m)}}$, so the value is $-${m}$")]),
        p_(t!(r"Find the value of $\log_{${half}}${half.sqrt()}$."), num("1/2"), ms![r"B1 $\frac{1}{2}$, because it is the square root"]),
        p_(t!(r"Given that $\log_x ${pw(s, u)}=${u}$ and $x>0$, find $x$."), num(s).pre("x="), ms![t!(r"M1 $x^{${u}}=${pw(s, u)}$"), t!(r"A1 $x=${s}$")])], b != n && eq(v.ln() / b.ln(), n)).keep(b != n)
}
fn log_laws(r: &mut Rng) -> Q {
    let [a, b, c] = r.until(|r| [r.int(0.0, 3.0), r.int(0.0, 2.0), r.int(0.0, 1.0)], |&[a, b, c]| a + b > 2.0 && a > 0.0 && b > 0.0 || (c > 0.0 && a + b > 1.0)); let up = c == 0.0; let n = pw(2.0, a) * pw(3.0, b); let k = r.int(2.0, 4.0);
    let e = if up { t!("${a}p+${b}q") } else { t!("${a}p+${b}q-1") }; let sh = t!(r#"${if a == 0.0 { String::new() } else { co(a) + "p" }}${if b == 0.0 { String::new() } else { (if a > 0.0 { "+" } else { "" }).to_string() + &co(b) + "q" }}${if up { "" } else { "-1" }}"#);
    qs(r"Given that $p=\log_a 2$ and $q=\log_a 3$, where $a>0$ and $a\ne 1$:", vec![
        p_(t!(r#"express $\log_a ${if up { js(n) } else { t!(r"\left(\frac{${n}}{a}\right)") }}$ in terms of $p$ and $q$."#), expr(&e).vars(&["p", "q"]).show(&sh), ms![t!(r"M1 Writes $${n}=2^{${a}}\times 3^{${b}}$"), t!(r"A1 $${sh}$")]),
        p_(t!(r"Write $${k}\log_a 5+\log_a 2$ as a single logarithm, $\log_a n$. Enter $n$."), num(2.0 * pw(5.0, k)), ms![t!(r"M1 $\log_a 5^${k}+\log_a 2$"), t!(r"A1 $\log_a ${2.0 * pw(5.0, k)}$")]).traps(traps![(5.0 * k + 2.0, "The multiplier becomes a power, and adding logs multiplies the numbers."), (10.0 * k, "The multiplier becomes a power: k log 5 is log of 5 to the power k.")])], { let l = |x: f64| x.ln() / 7f64.ln(); eq(a * l(2.0) + b * l(3.0) - c, l(n / pw(7.0, c))) })
}
fn log_ln(r: &mut Rng) -> Q {
    let [a, b, c, d, f, g] = r.until(|r| [r.int(2.0, 5.0), r.nz(-7.0, 7.0), r.int(2.0, 5.0), r.int(2.0, 5.0), r.nz(-5.0, 5.0), r.int(2.0, 12.0)], |_| true); let (x, y) = (t!("(e^${c}-(${b}))/${a}"), t!("(ln(${g})-(${f}))/${d}"));
    qs("Solve each equation, giving exact answers.", vec![
        p_(t!(r"$\ln(${poly(&[a, b])})=${c}$"), num(&x).pre("x=").show(t!(r"\frac{e^${c}${sg(-b)}}{${a}}")), ms![t!(r"M1 $${poly(&[a, b])}=e^${c}$"), t!(r"A1 $x=\frac{e^${c}${sg(-b)}}{${a}}$")]),
        p_(t!(r"$e^{${poly(&[d, f])}}=${g}$"), num(&y).pre("x=").show(t!(r"\frac{\ln ${g}${sg(-f)}}{${d}}")), ms![t!(r"M1 $${poly(&[d, f])}=\ln ${g}$"), t!(r"A1 $x=\frac{\ln ${g}${sg(-f)}}{${d}}$")])], eq((a * val(&x) + b).ln(), c) && eq((d * val(&y) + f).exp(), g))
}

pub const LIST: &[T] = &[
    T("ex-brk", 1, 'c', ex_brk), T("ex-fac", 1, 'c', ex_fac), T("idx-frac", 1, 'c', idx_frac), T("srd-simp", 1, 'c', srd_simp), T("qua-form", 1, 'c', qua_form), T("qua-fn", 1, 'e', qua_fn), T("qua-graph", 2, 'e', qua_graph), T("qua-mod", 2, 'e', qua_mod),
    T("sim-lin", 1, 'c', sim_lin), T("sim-graph", 2, 'e', sim_graph), T("inq-lin", 1, 'c', inq_lin), T("inq-graph", 2, 'e', inq_graph), T("inq-reg", 2, 'e', inq_reg), T("gra-quart", 2, 'e', gra_quart), T("gra-int", 2, 'e', gra_int), T("gra-stretch", 1, 'c', gra_stretch),
    T("lin-grad", 1, 'c', lin_grad), T("lin-eqn", 1, 'c', lin_eqn), T("lin-pp", 1, 'e', lin_pp), T("lin-mod", 1, 'e', lin_mod), T("cir-line", 2, 'e', cir_line), T("cir-tri", 3, 'e', cir_tri), T("prf-ded", 2, 'c', prf_ded), T("prf-exh", 2, 'e', prf_exh), T("bin-pas", 1, 'c', bin_pas), T("bin-fact", 1, 'c', bin_fact),
    T("tri-sine", 1, 'c', tri_sine), T("tri-area", 2, 'e', tri_area), T("tri-prob", 3, 'e', tri_prob), T("tri-graph", 1, 'c', tri_graph), T("tri-trans", 2, 'e', tri_trans), T("trg-quad", 2, 'c', trg_quad), T("trg-exact", 1, 'c', trg_exact), T("trg-prove", 2, 'c', trg_prove), T("trg-simple", 1, 'c', trg_simple),
    T("vec-geo", 2, 'e', vec_geo), T("vec-unit", 1, 'e', vec_unit), T("dif-chord", 1, 'e', dif_chord), T("dif-pow", 1, 'c', dif_pow), T("dif-quad", 1, 'c', dif_quad), T("dif-inc", 2, 'e', dif_inc), T("dif-sec", 1, 'c', dif_sec), T("dif-sketch", 2, 'e', dif_sketch),
    T("int-pow", 2, 'c', int_pow), T("int-ev", 1, 'c', int_ev), T("int-under", 2, 'e', int_under), T("exp-graph", 1, 'e', exp_graph), T("exp-diff", 1, 'e', exp_diff), T("log-def", 1, 'c', log_def), T("log-laws", 2, 'c', log_laws), T("log-ln", 1, 'c', log_ln)];
