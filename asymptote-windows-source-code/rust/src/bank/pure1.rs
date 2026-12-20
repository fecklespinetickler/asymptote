//! Pure: first-year topics.
use super::*;

// ================================================================ Indices, surds & quadratics
fn alg_idx(r: &mut Rng) -> Q {
    let m = r.int(2.0, 4.0);
    let k = m * r.int(1.0, 3.0);
    let a = r.int(2.0, 5.0);
    let h = r.pick(&[1.0f64, 3.0, 5.0]);
    let c = k * k / m;
    Q { q: t!(r#"Write $\frac{(${k}x^{${a}})^2}{${m}\sqrt{x${if h > 1.0 { t!(r"^${h}") } else { "".to_string() }}}}$ in the form $ax^n$, where $a$ and $n$ are constants."#), parts: vec![
            P("Enter your answer as $(a, n)$.".to_string(), pt(vals![nm(c), frs(4.0 * a - h, 2.0)]), ms![t!(r"M1 Square the whole bracket: $(${k}x^{${a}})^2=${k * k}x^{${2.0 * a}}$"), t!(r"M1 Write the root as a power, $x^{${fr(h, 2.0)}}$, and subtract indices: $${2.0 * a}-${fr(h, 2.0)}$"), t!(r#"A1 $${if c == 1.0 { "".to_string() } else { nm(c) }}x^{${fr(4.0 * a - h, 2.0)}}$"#)])], v: eq(pw(k * pw(1.7, a), 2.0) / (m * pw(1.7, h).sqrt()), c * pw(1.7, (4.0 * a - h) / 2.0)) }
}
fn alg_surd(r: &mut Rng) -> Q {
    let [n, a, b, c] = r.until(|r| [r.pick(&[2.0f64, 3.0, 5.0, 6.0, 7.0]), r.int(1.0, 9.0), r.int(1.0, 5.0), r.int(2.0, 5.0)], |&[n, a, b, c]| { let D = c * c - n; D > 0.0 && (a * c + b * n) % D == 0.0 && (a + b * c) % D == 0.0 });
    let D = c * c - n;
    let p = (a * c + b * n) / D;
    let q = (a + b * c) / D;
    Q { q: t!(r"Express $\frac{${a}+${co(b)}\sqrt{${n}}}{${c}-\sqrt{${n}}}$ in the form $p+q\sqrt{${n}}$, where $p$ and $q$ are integers. Show your method clearly."), parts: vec![
            P("".to_string(), num(t!(r"${p}+${q}*sqrt(${n})")).show(t!(r"${p}+${co(q)}\sqrt{${n}}")), ms![t!(r"M1 Multiply top and bottom by $${c}+\sqrt{${n}}$"), t!(r"A1 Denominator: $${c * c}-${n}=${D}$; numerator: $${a * c + b * n}+${a + b * c}\sqrt{${n}}$"), t!(r"A1 $${p}+${co(q)}\sqrt{${n}}$")]).traps(traps![(t!(r"(${a * c - b * n}+${b * c - a}*sqrt(${n}))/${D}"), "Multiply by the conjugate, with the sign of the surd changed.")])], v: eq((a + b * n.sqrt()) / (c - n.sqrt()), p + q * n.sqrt()) }
}
fn alg_cts(r: &mut Rng) -> Q {
    let a = r.int(2.0, 4.0);
    let p = r.nz(-4.0, 4.0);
    let q = r.int(2.0, 12.0);
    let k = q * r.int(2.0, 5.0);
    let b = 2.0 * a * p;
    let c = a * p * p + q;
    Q { q: t!(r"$f(x)=${poly(&[a, b, c])}$"), parts: vec![
            P("Write $f(x)$ in the form $a(x+p)^2+q$. Enter $(a, p, q)$.".to_string(), pt(vals![a, p, q]), ms![t!(r"B1 $a=${a}$"), t!(r"M1 $${a}\left(x${sg(p)}\right)^2+\ldots$"), t!(r"A1 $${a}(x${sg(p)})^2+${q}$")]),
            P("State the coordinates of the minimum point of $y=f(x)$.".to_string(), pt(vals![-p, q]), ms![t!(r"B1 $x$-coordinate $${-p}$"), t!(r"B1 $y$-coordinate $${q}$")]),
            P(t!(r"Find the maximum value of $\frac{${k}}{f(x)}$."), num(frs(k, q)), ms![t!(r"B1 Largest when $f(x)$ is smallest: $\frac{${k}}{${q}}=${fr(k, q)}$")])], v: [0.3, 2.0, -5.0].iter().all(|&x| eq(a * x * x + b * x + c, a * pw(x + p, 2.0) + q)) }
}
fn alg_hidden(r: &mut Rng) -> Q {
    let [p, q] = r.until(|r| [r.int(1.0, 6.0), r.int(2.0, 9.0)], |&[p, q]| p < q);
    let root = r.bool();
    if root { Q { q: t!(r"Solve $x-${p + q}\sqrt{x}+${p * q}=0$."), parts: vec![
            P("Enter all solutions, separated by commas.".to_string(), set(vals![p * p, q * q]), ms![t!(r"M1 Let $u=\sqrt{x}$: $u^2-${p + q}u+${p * q}=0$"), t!(r"M1 $(u-${p})(u-${q})=0$"), t!(r"A1 $\sqrt{x}=${p}$ or $\sqrt{x}=${q}$"), t!(r"A1 $x=${p * p}$ or $x=${q * q}$")])], v: [p * p, q * q].iter().all(|&x| eq(x - (p + q) * x.sqrt() + p * q, 0.0)) } } else { Q { q: t!(r"Solve $x^4-${p * p + q * q}x^2+${p * p * q * q}=0$."), parts: vec![
            P("Enter all solutions, separated by commas.".to_string(), set(vals![-q, -p, p, q]), ms![t!(r"M1 Let $u=x^2$: $u^2-${p * p + q * q}u+${p * p * q * q}=0$"), t!(r"M1 $(u-${p * p})(u-${q * q})=0$"), t!(r"A1 $x^2=${p * p}$ or $x^2=${q * q}$"), t!(r"A1 $x=\pm${p}$ or $x=\pm${q}$")])], v: [-q, p].iter().all(|&x| eq(pw(x, 4.0) - (p * p + q * q) * x * x + p * p * q * q, 0.0)) } }
}
fn alg_idxeq(r: &mut Rng) -> Q {
    let [B, p, q] = r.pick(&[[2.0f64, 2.0, 3.0], [3.0, 2.0, 3.0], [2.0, 3.0, 4.0], [5.0, 2.0, 3.0], [2.0, 2.0, 5.0]]);
    let [a, b] = r.until(|r| [r.int(1.0, 9.0), r.nz(-4.0, 4.0)], |&[a, b]| p * a != q * b);
    Q { q: t!(r"Solve $${pw(B, p)}^{x+${a}}=${pw(B, q)}^{x${sg(b)}}$."), parts: vec![
            P("".to_string(), num(frs(p * a - q * b, q - p)).pre("x="), ms![t!(r"M1 Write both sides as powers of ${B}: $${B}^{${p}(x+${a})}=${B}^{${q}(x${sg(b)})}$"), t!(r"M1 Equate powers: $${p}x+${p * a}=${q}x${sg(q * b)}$"), t!(r"A1 $x=${fr(p * a - q * b, q - p)}$")]).traps(traps![(frs(a - b * q, 1.0), "Multiply the whole bracket by the power, not just one term.")])], v: (|| { let x = (p * a - q * b) / (q - p); eq(p * (x + a), q * (x + b)) })() }
}
// ================================================================ Equations & inequalities
fn eqs_disc(r: &mut Rng) -> Q {
    let a = r.pick(&[-2.0f64, -1.0, 1.0, 2.0, 3.0]);
    let e = r.until(|r| r.int(1.0, 6.0), |&e| e != a.abs());
    let c = e * e - a * a;
    let two = r.bool();
    let lo = 2.0 * a - 2.0 * e;
    let hi = 2.0 * a + 2.0 * e;
    Q { q: t!(r#"The equation $x^2+kx+(${co(a)}k${sg(c)})=0$, where $k$ is a constant, has ${if two { "two distinct real roots" } else { "no real roots" }}."#), parts: vec![
            P(t!(r#"Show that $k^2${sc(-4.0 * a)}k${sg(-4.0 * c)}${if two { ">" } else { "<" }}0$."#), written(), ms![t!(r"M1 Uses $b^2-4ac$ with $a=1$, $b=k$ and the constant term $${co(a)}k${sg(c)}$"), t!(r#"A1 $k^2-4(${co(a)}k${sg(c)})${if two { ">" } else { "<" }}0$, which expands to the given result"#)]),
            P("Hence find the set of possible values of $k$.".to_string(), ineq(if two { t!(r"k < ${lo} or k > ${hi}") } else { t!(r"${lo} < k < ${hi}") }, "k"), ms![t!(r"M1 Solves the quadratic: $(k${sg(-lo)})(k${sg(-hi)})=0$"), t!(r"A1 Critical values $k=${lo}$ and $k=${hi}$"), t!(r#"M1 Chooses the ${if two { "outside" } else { "inside" }} region"#), t!(r#"A1 $${if two { t!(r"k<${lo}\text{ or }k>${hi}") } else { t!(r"${lo}<k<${hi}") }}$"#)])], v: [lo, hi].iter().all(|&k| eq(k * k - 4.0 * (a * k + c), 0.0)) }
}
fn eqs_sim(r: &mut Rng) -> Q {
    let [p, q, m] = r.until(|r| [r.int(-5.0, 3.0), r.int(-2.0, 6.0), r.nz(-3.0, 3.0)], |&[p, q, _]| q - p >= 2.0 && p * q != 0.0);
    let c = r.nz(-5.0, 5.0);
    let b = m - p - q;
    let d = c + p * q;
    Q { q: t!(r"The line $y=${poly(&[m, c])}$ meets the curve $y=${poly(&[1.0, b, d])}$ at the points $A$ and $B$."), parts: vec![
            P("Find the $x$-coordinates of $A$ and $B$.".to_string(), set(vals![p, q]), ms![t!(r"M1 Equates: $${poly(&[1.0, b, d])}=${poly(&[m, c])}$"), t!(r"M1 $${poly(&[1.0, b - m, d - c])}=0$ so $(x${sg(-p)})(x${sg(-q)})=0$"), t!(r"A1 $x=${p}$ and $x=${q}$")]),
            P("Find the exact length of $AB$.".to_string(), num(t!(r"${q - p}*sqrt(${1.0 + m * m})")).show(surdTex(pw(q - p, 2.0) * (1.0 + m * m))), ms![t!(r"M1 Finds both $y$-coordinates: $(${p},${m * p + c})$ and $(${q},${m * q + c})$"), t!(r"M1 $\sqrt{${q - p}^2+${(m * (q - p)).abs()}^2}$"), t!(r"A1 $${surdTex(pw(q - p, 2.0) * (1.0 + m * m))}$")])], v: [p, q].iter().all(|&x| eq(x * x + b * x + d, m * x + c)) }
}
fn eqs_ineq(r: &mut Rng) -> Q {
    let [a, n, q] = r.until(|r| [r.int(2.0, 4.0), r.nz(-7.0, 5.0), r.int(1.0, 6.0)], |&[a, n, q]| n / a < q && gcd(n, a) == 1.0);
    let gt = r.bool();
    let b = -(a * q + n);
    let c = n * q;
    let lo = frs(n, a);
    Q { q: t!(r#"Find the set of values of $x$ for which $${poly(&[a, b, c])}${if gt { r"\ge" } else { "<" }} 0$."#), parts: vec![
            P("".to_string(), ineq(if gt { t!(r"x <= ${lo} or x >= ${q}") } else { t!(r"${lo} < x < ${q}") }, "x"), ms![t!(r"M1 Factorises: $(${a}x${sg(-n)})(x-${q})$"), t!(r"A1 Critical values $x=${fr(n, a)}$ and $x=${q}$"), t!(r#"M1 Chooses the ${if gt { "outside" } else { "inside" }} region from a sketch"#), t!(r#"A1 $${if gt { t!(r"x\le ${fr(n, a)}\text{ or }x\ge ${q}") } else { t!(r"${fr(n, a)}<x<${q}") }}$"#)])], v: [n / a, q].iter().all(|&x| eq(a * x * x + b * x + c, 0.0)) }
}
fn eqs_both(r: &mut Rng) -> Q {
    let [p, q, k, m] = r.until(|r| [r.int(-6.0, -1.0), r.int(3.0, 8.0), r.int(-1.0, 2.0), r.int(2.0, 4.0)], |&[p, q, k, _]| k > p && k < q);
    let c = r.int(1.0, 9.0);
    Q { q: t!(r"Find the set of values of $x$ for which both inequalities hold: $$${m + 1.0}x-${c}>${co(m - 1.0)}x${sg(2.0 * k - c)}\quad\text{and}\quad ${poly(&[1.0, -(p + q), p * q])}<0$$"), parts: vec![
            P("".to_string(), ineq(t!(r"${k} < x < ${q}"), "x"), ms![t!(r"M1 Solves the linear inequality: $2x>${2.0 * k}$"), t!(r"A1 $x>${k}$"), t!(r"M1 Factorises the quadratic: $(x${sg(-p)})(x-${q})<0$"), t!(r"A1 $${p}<x<${q}$"), t!(r"A1 Combines both: $${k}<x<${q}$")])], v: eq((m + 1.0) * k - c, (m - 1.0) * k + 2.0 * k - c) && eq(q * q - (p + q) * q + p * q, 0.0) }
}
fn eqs_tan(r: &mut Rng) -> Q {
    let m = r.nz(-4.0, 4.0);
    let h = r.nz(-4.0, 4.0);
    let b = m + 2.0 * h;
    let c = r.int(-6.0, 8.0);
    let k = c - h * h;
    Q { q: t!(r"The line $y=${co(m)}x+k$ is a tangent to the curve $y=${poly(&[1.0, b, c])}$. Find the value of the constant $k$."), parts: vec![
            P("".to_string(), num(k).pre("k="), ms![t!(r"M1 Equates and collects terms: $${poly(&[1.0, 2.0 * h])}${sg(c)}-k=0$").replacen(&poly(&[1.0, 2.0 * h]), &poly(&[1.0, 2.0 * h, 0.0]), 1), "M1 Tangent means one repeated root, so $b^2-4ac=0$", t!(r"A1 $${4.0 * h * h}-4(${c}-k)=0$"), t!(r"A1 $k=${k}$")])], v: (|| { let x = -h; eq(x * x + b * x + c, m * x + k) && eq(2.0 * x + b, m) })() }
}
// ================================================================ Graphs & transformations
fn gra_tp(r: &mut Rng) -> Q {
    let a = 2.0 * r.nz(-4.0, 4.0);
    let b = r.nz(-6.0, 6.0);
    let p = r.nz(-5.0, 5.0);
    let q = r.nz(-5.0, 5.0);
    let k = r.int(2.0, 4.0);
    let mn = r.bool();
    Q { q: t!(r#"The curve $y=f(x)$ has a single stationary point, a ${if mn { "minimum" } else { "maximum" }} at $P(${a},\,${b})$. State the coordinates of the point to which $P$ is mapped on each of these curves."#), parts: vec![
            P(t!(r"$y=f(x${sg(p)})$"), pt(vals![a - p, b]), ms![t!(r"B1 $(${a - p},\,${b})$")]).traps(traps![(t!(r"(${a + p}, ${b})"), t!(r#"f(x ${if p > 0.0 { "+" } else { "−" }} ${p.abs()}) moves the graph ${if p > 0.0 { "left" } else { "right" }}."#))]),
            P(t!(r"$y=f(x)${sg(q)}$"), pt(vals![a, b + q]), ms![t!(r"B1 $(${a},\,${b + q})$")]),
            P(t!(r"$y=${k}f(x)$"), pt(vals![a, k * b]), ms![t!(r"B1 $(${a},\,${k * b})$")]),
            P("$y=f(2x)$".to_string(), pt(vals![a / 2.0, b]), ms![t!(r"B1 $(${a / 2.0},\,${b})$")]),
            P("$y=-f(x)$, stating the type of stationary point in your working.".to_string(), pt(vals![a, -b]), ms![t!(r#"B1 $(${a},\,${-b})$, now a ${if mn { "maximum" } else { "minimum" }}"#)])], v: (|| { let f = |x: f64| pw(x - a, 2.0) + b; eq(f(a - p + p) + q, b + q) && eq(f(2.0 * (a / 2.0)), b) })() }
}
fn gra_shift(r: &mut Rng) -> Q {
    let a = r.nz(-4.0, 4.0);
    let h = r.nz(-4.0, 4.0);
    let k = r.nz(-5.0, 5.0);
    Q { q: t!(r"The graph of $y=x^2${sc(a)}x${sg(k)}$ is translated by the vector $${col![h, 0.0]}$. Find the equation of the new graph."), parts: vec![
            P(r"Enter it as $y=\ldots$".to_string(), expr(t!(r"(x${sg(-h)})^2${sg(a)}*(x${sg(-h)})${sg(k)}")).pre("y=").show(poly(&[1.0, a - 2.0 * h, h * h - a * h + k])), ms![t!(r"M1 Replaces every $x$ with $x${sg(-h)}$: $(x${sg(-h)})^2${sc(a)}(x${sg(-h)})${sg(k)}$"), "M1 Expands the brackets and collects terms", t!(r"A1 $y=${poly(&[1.0, a - 2.0 * h, h * h - a * h + k])}$")]).traps(traps![(t!(r"(x${sg(h)})^2${sg(a)}*(x${sg(h)})${sg(k)}"), t!(r#"A shift of ${if h > 0.0 { "+" } else { "" }}${h} in x replaces x with x ${if h > 0.0 { "−" } else { "+" }} ${h.abs()}."#))])], v: [0.0, 1.5, -2.0].iter().all(|&x| eq(pw(x + h, 2.0) + (a - 2.0 * h) * (x + h) + h * h - a * h + k, x * x + a * x + k)) }
}
fn gra_cubic(r: &mut Rng) -> Q {
    let a = r.int(1.0, 3.0);
    let b = r.int(1.0, 3.0);
    let h = r.int(1.0, 2.0);
    let e = |p: f64, q: f64| t!(r"$y=(x${sg(p)})^2(x${sg(q)})$");
    let f = |x: f64| pw(x - a, 2.0) * (x + b);
    Q { q: t!(r"The diagram shows part of a cubic curve $C$.${dia::curve(&[&f], Curve::new([-b - 1.2, a + 1.8], [-4.0f64.max(a * a * b * 0.6), (a * a * b * 1.7).max(6.0)]).marks(vec![(a, 0.0, js(a)), (-b, 0.0, js(-b))]))}"), parts: vec![
            P("Which equation could represent $C$?".to_string(), mcq(r, e(-a, b), if a == b { ms![e(a, -b), t!(r"$y=-(x-${a})^2(x+${b})$"), t!(r"$y=(x-${a})(x+${b})$")] } else { ms![e(a, -b), e(b, -a), t!(r"$y=-(x-${a})^2(x+${b})$")] }), ms![t!(r"M1 Touches the axis at $x=${a}$ (repeated factor) and crosses at $x=${-b}$"), "A1 Positive cubic with the correct factors"]),
            P(t!(r#"The curve $C$ is translated ${h} unit${if h > 1.0 { "s" } else { "" }} in the positive $x$-direction. Find where the new curve meets the $y$-axis."#), num(pw(a + h, 2.0) * (b - h)).pre("y="), ms![t!(r"M1 New curve $y=(x-${a + h})^2(x${sg(b - h)})$; substitute $x=0$"), t!(r"A1 $y=${pw(a + h, 2.0) * (b - h)}$")]).traps(traps![(pw(a - h, 2.0) * (b + h), "That is a shift in the negative direction.")])], v: eq(f(-h), pw(a + h, 2.0) * (b - h)) }
}
fn gra_recip(r: &mut Rng) -> Q {
    let b = r.nz(-6.0, 6.0);
    let k = r.int(2.0, 9.0);
    let x0 = r.pick(&[1.0f64, 2.0, 3.0]);
    Q { q: t!(r"The curve $C$ has equation $y=\frac{${k}}{x}${sg(b)}$, $x\ne 0$."), parts: vec![
            P("State the equation of the horizontal asymptote.".to_string(), eqn(t!(r"y=${b}")), ms![t!(r"B1 $y=${b}$")]),
            P("Find the $x$-coordinate of the point where $C$ crosses the $x$-axis.".to_string(), num(frs(-k, b)).pre("x="), ms![t!(r"M1 Sets $\frac{${k}}{x}=${-b}$"), t!(r"A1 $x=${fr(-k, b)}$")]),
            P(t!(r#"The curve is translated ${x0} unit${if x0 > 1.0 { "s" } else { "" }} in the positive $x$-direction. State the equation of the vertical asymptote of the new curve."#), eqn(t!(r"x=${x0}")), ms![t!(r"B1 $x=${x0}$, because the asymptote $x=0$ moves with the curve")])], v: eq(k / (-k / b) + b, 0.0) }
}
// ================================================================ Lines & circles
fn lin_perp(r: &mut Rng) -> Q {
    let [x1, y1, dx, dy] = r.until(|r| [r.int(-5.0, 4.0), r.int(-5.0, 6.0), 2.0 * r.nz(-3.0, 3.0), 2.0 * r.nz(-3.0, 3.0)], |&[_, _, dx, dy]| dx.abs() != dy.abs());
    let mx = x1 + dx / 2.0;
    let my = y1 + dy / 2.0;
    let C = dx * mx + dy * my;
    let g = gcd(gcd(dx, dy), C) * (if dx < 0.0 { -1.0 } else { 1.0 });
    Q { q: t!(r"The points $A$ and $B$ have coordinates $(${x1},\,${y1})$ and $(${x1 + dx},\,${y1 + dy})$."), parts: vec![
            P("Find an equation of the perpendicular bisector of $AB$. Any correct form is accepted.".to_string(), eqn(t!(r#"${poly(&[dx / g])}x${if dy / g > 0.0 { "+" } else { "-" }}${(dy / g).abs()}y=${C / g}"#)), ms![t!(r"B1 Midpoint $(${mx},\,${my})$"), t!(r"B1 Gradient of $AB$ is $${fr(dy, dx)}$"), t!(r"M1 Perpendicular gradient $${fr(-dx, dy)}$"), t!(r"M1 $y${sg(-my)}=${fr(-dx, dy)}(x${sg(-mx)})$"), t!(r"A1 $${co(dx / g)}x${sc(dy / g)}y=${C / g}$")])], v: [0.0, 3.0].iter().all(|&t| { let x = mx + t * dy;
    let y = my - t * dx; eq((x - x1).hypot(y - y1), (x - x1 - dx).hypot(y - y1 - dy)) && eq(dx * x + dy * y, C) }) }
}
fn lin_circ(r: &mut Rng) -> Q {
    let a = r.nz(-6.0, 6.0);
    let b = r.nz(-6.0, 6.0);
    let [u, v, R] = r.pick(&[[3.0f64, 4.0, 5.0], [4.0, 3.0, 5.0], [6.0, 8.0, 10.0], [5.0, 12.0, 13.0], [8.0, 6.0, 10.0], [12.0, 5.0, 13.0]]);
    let su = r.pick(&[-1.0f64, 1.0]);
    let sv = r.pick(&[-1.0f64, 1.0]);
    let px = a + su * u;
    let py = b + sv * v;
    let k = a * a + b * b - R * R;
    let g = gcd(u, v);
    let U = su * u / g;
    let V = sv * v / g;
    let s = if U < 0.0 { -1.0 } else { 1.0 };
    let C = (U * px + V * py) * s;
    Q { q: t!(r"The circle $C$ has equation $x^2+y^2${sc(-2.0 * a)}x${sc(-2.0 * b)}y${sg(k)}=0$."), parts: vec![
            P("Find the coordinates of the centre of $C$.".to_string(), pt(vals![a, b]), ms![t!(r"M1 Completes the square: $(x${sg(-a)})^2+(y${sg(-b)})^2=\ldots$"), t!(r"A1 Centre $(${a},\,${b})$")]),
            P("Find the radius of $C$.".to_string(), num(R), ms![t!(r"B1 $r^2=${a * a}+${b * b}${sg(-k)}=${R * R}$, so $r=${R}$")]).traps(traps![(R * R, "That is r², not r.")]),
            P(t!(r"The point $P(${px},\,${py})$ lies on $C$. Find an equation of the tangent to $C$ at $P$."), eqn(t!(r#"${U * s}x${if V * s > 0.0 { "+" } else { "-" }}${V.abs()}y=${C}"#)), ms![t!(r"M1 Gradient of the radius: $${fr(py - b, px - a)}$"), t!(r"M1 Tangent gradient: $${fr(-(px - a), py - b)}$"), t!(r#"M1 $y${or(sg(-py), "-0")}=${fr(-(px - a), py - b)}(x${or(sg(-px), "-0")})$"#), t!(r"A1 $${co(U * s)}x${sc(V * s)}y=${C}$")])], v: eq(px * px + py * py - 2.0 * a * px - 2.0 * b * py + k, 0.0) && eq((U * a + V * b - C * s).abs() / U.hypot(V), R) }
}
fn lin_diam(r: &mut Rng) -> Q {
    let [a, b, u, v] = r.until(|r| [r.nz(-4.0, 4.0), r.nz(-5.0, 5.0), r.nz(-6.0, 6.0), r.nz(-6.0, 6.0)], |&[a, _, u, v]| u * u + v * v > a * a + 1.0);
    let R2 = u * u + v * v;
    Q { q: t!(r"The points $A(${a - u},\,${b - v})$ and $B(${a + u},\,${b + v})$ are the ends of a diameter of a circle."), parts: vec![
            P("Find an equation of the circle.".to_string(), eqn(t!(r"(x${sg(-a)})^2+(y${sg(-b)})^2=${R2}")), ms![t!(r"M1 Centre is the midpoint of $AB$"), t!(r"A1 Centre $(${a},\,${b})$"), t!(r"M1 $r^2=${u.abs()}^2+${v.abs()}^2=${R2}$"), t!(r"A1 $(x${sg(-a)})^2+(y${sg(-b)})^2=${R2}$")]),
            P("The circle crosses the $y$-axis at the points $P$ and $Q$. Find the exact length of $PQ$.".to_string(), num(t!(r"2*sqrt(${R2 - a * a})")).show(surdTex(4.0 * (R2 - a * a))), ms![t!(r"M1 Substitutes $x=0$: $(y${sg(-b)})^2=${R2 - a * a}$"), t!(r"M1 $y=${b}\pm\sqrt{${R2 - a * a}}$"), t!(r"A1 $PQ=${surdTex(4.0 * (R2 - a * a))}$")]).traps(traps![(t!(r"sqrt(${R2 - a * a})"), "That is half of the chord.")])], v: (|| { let ys = roots(|y: f64| a * a + pw(y - b, 2.0) - R2, -30.0, 30.01); eq(ys[1] - ys[0], 2.0 * (R2 - a * a).sqrt()) })() }
}
fn lin_area(r: &mut Rng) -> Q {
    let [a, b, k] = r.until(|r| [r.int(2.0, 7.0), r.int(2.0, 7.0), r.int(1.0, 3.0)], |&[a, b, _]| gcd(a, b) == 1.0 && a != b);
    let c = a * b * k;
    Q { q: t!(r"The line $l$ has equation $${a}x+${b}y=${c}$. It crosses the $x$-axis at $P$ and the $y$-axis at $Q$, and $O$ is the origin."), parts: vec![
            P("Find the area of triangle $OPQ$.".to_string(), num(frs(c * c, 2.0 * a * b)), ms![t!(r"B1 $P(${c / a},\,0)$"), t!(r"B1 $Q(0,\,${c / b})$"), t!(r"M1 Area $=\frac{1}{2}\times ${c / a}\times ${c / b}$"), t!(r"A1 $${fr(c * c, 2.0 * a * b)}$")]).traps(traps![(c * c / (a * b), "Remember the half in the area of a triangle.")])], v: eq(integrate(|x: f64| (c - a * x) / b, 0.0, c / a), c * c / (2.0 * a * b)) }
}
// ================================================================ Polynomials & proof
fn pol_fact(r: &mut Rng) -> Q {
    let [p, q, m, n] = r.until(|r| [r.nz(-3.0, 3.0), r.nz(-4.0, 4.0), r.int(2.0, 3.0), r.nz(-5.0, 5.0)], |&[p, q, m, n]| p != q && gcd(m, n) == 1.0);
    let h = r.int(1.0, 3.0);
    let c = [m, -(n + m * (p + q)), m * p * q + n * (p + q), -n * p * q];
    let Q = [m, -(n + m * q), n * q];
    Q { q: t!(r"$f(x)=${poly(&c)}$"), parts: vec![
            P(t!(r"Use the factor theorem to show that $(x${sg(-p)})$ is a factor of $f(x)$."), written(), ms![t!(r"M1 Attempts $f(${p})$"), t!(r"A1 Shows each term, reaches $f(${p})=0$ and concludes that $(x${sg(-p)})$ is a factor")]),
            P("Hence solve $f(x)=0$.".to_string(), set(vals![p, q, frs(n, m)]), ms![t!(r"M1 Divides to find the quadratic factor"), t!(r"A1 $f(x)=(x${sg(-p)})(${poly(&Q)})$"), t!(r"M1 Factorises: $(x${sg(-q)})(${m}x${sg(-n)})$"), t!(r"A1 $x=${p},\; ${q},\; ${fr(n, m)}$")]),
            P(t!(r"Write down the solutions of $f(x-${h})=0$."), set(vals![p + h, q + h, frs(n + m * h, m)]), ms![t!(r"B1 Adds ${h} to each root: $${p + h},\; ${q + h},\; ${fr(n + m * h, m)}$")])], v: [p, q, n / m].iter().all(|&x| eq_tol(c[0] * pw(x, 3.0) + c[1] * x * x + c[2] * x + c[3], 0.0, 1e-9)) }
}
fn pol_unk(r: &mut Rng) -> Q {
    let [p, q, s] = r.until(|r| [r.int(1.0, 4.0), r.int(1.0, 5.0), r.nz(-4.0, 4.0)], |&[p, q, s]| s != p && s != -q);
    let a = -(p - q + s);
    let b = -p * q + s * (p - q);
    let c = p * q * s;
    Q { q: t!(r"$f(x)=x^3+ax^2+bx${sg(c)}$, where $a$ and $b$ are constants. Given that $(x-${p})$ and $(x+${q})$ are both factors of $f(x)$, find $a$ and $b$."), parts: vec![
            P("Enter your answer as $(a, b)$.".to_string(), pt(vals![a, b]), ms![t!(r"M1 Uses $f(${p})=0$ or $f(${-q})=0$"), t!(r"A1 $${p * p}a+${p}b=${-c - pw(p, 3.0)}$").replacen("1a", "a", 1).replacen("+1b", "+b", 1), t!(r"A1 $${q * q}a-${q}b=${pw(q, 3.0) - c}$").replacen("A1 $1a", "A1 $a", 1).replacen("-1b", "-b", 1), "M1 Solves the pair simultaneously", t!(r"A1 $a=${a}$, $b=${b}$")])], v: [p, -q].iter().all(|&x| eq(pw(x, 3.0) + a * x * x + b * x + c, 0.0)) && eq(p * p * a + p * b, -c - pw(p, 3.0)) && eq(q * q * a - q * b, pw(q, 3.0) - c) }
}
fn pol_proof(r: &mut Rng) -> Q {
    let o = r.pick(&[("Prove that the difference between the squares of any two consecutive odd numbers is a multiple of 8.", vec!["M1 Writes the odd numbers as $2n-1$ and $2n+1$", "M1 $(2n+1)^2-(2n-1)^2=(4n^2+4n+1)-(4n^2-4n+1)$", "A1 $=8n$, which is a multiple of 8, with a conclusion"]), ("Prove that $n^2+n$ is even for every integer $n$.", vec!["M1 Considers $n$ even and $n$ odd separately, or writes $n(n+1)$", "M1 Even: $2k(2k+1)$. Odd: $(2k+1)(2k+2)=2(2k+1)(k+1)$", "A1 Both are multiples of 2, so $n^2+n$ is always even"]), ("Prove that for all real $x$, $x^2-6x+11>0$.", vec!["M1 Completes the square", "A1 $(x-3)^2+2$", r"A1 $(x-3)^2\ge 0$, so the expression is at least 2 and therefore always positive"]), ("Prove that the sum of the squares of any three consecutive integers is never a multiple of 3.", vec!["M1 Uses $n-1$, $n$, $n+1$", "A1 Sum $=3n^2+2$", "A1 This is 2 more than a multiple of 3, so it is never a multiple of 3"]), (r"Prove that for all positive real numbers $a$ and $b$, $\frac{a}{b}+\frac{b}{a}\ge 2$.", vec![r"M1 Starts from $(a-b)^2\ge 0$", r"M1 $a^2+b^2\ge 2ab$", "A1 Divides by $ab$, which is positive, so the inequality keeps its direction; conclusion stated"]), ("Ali claims that $n^2-n+11$ is prime for every positive integer $n$. Disprove Ali’s claim.", vec!["M1 Tests at least one value of $n$ correctly", "A1 Uses $n=11$: $121-11+11=121$", r"A1 $121=11\times 11$ is not prime, so the claim is false"])]);
    Q { q: o.0.to_string(), parts: vec![
            P("".to_string(), written(), ms_of(&o.1))], v: true }
}
fn pol_quot(r: &mut Rng) -> Q {
    let p = r.nz(-4.0, 4.0);
    let a = r.int(2.0, 4.0);
    let b = r.nz(-5.0, 5.0);
    let c = r.nz(-6.0, 6.0);
    Q { q: t!(r"Given that $${poly(&[a, b - a * p, c - b * p, -c * p])}\equiv(x${sg(-p)})(ax^2+bx+c)$, find the constants $a$, $b$ and $c$."), parts: vec![
            P("Enter $(a, b, c)$.".to_string(), pt(vals![a, b, c]), ms!["M1 Divides or compares coefficients", t!(r"A1 $a=${a}$ and $b=${b}$"), t!(r"A1 $c=${c}$")])], v: (|| { let x = 1.3; eq(a * pw(x, 3.0) + (b - a * p) * x * x + (c - b * p) * x - c * p, (x - p) * (a * x * x + b * x + c)) })() }
}
// ================================================================ Binomial expansion
fn bin_exp(r: &mut Rng) -> Q {
    let a = r.int(2.0, 3.0);
    let k = r.nz(-3.0, 3.0);
    let n = r.int(5.0, 8.0);
    let c = [0.0, 1.0, 2.0].iter().map(|&i| nCr(n, i) * pw(a, n - i) * pw(k, i)).collect::<Vec<_>>();
    let x = 0.01;
    let est = c[0] + c[1] * x + c[2] * x * x;
    Q { q: "".to_string(), parts: vec![
            P(t!(r"Find the first three terms, in ascending powers of $x$, of the binomial expansion of $(${a}${sc(k)}x)^{${n}}$, giving each term in its simplest form."), expr(t!(r"${c[0]}${sg(c[1])}x${sg(c[2])}x^2")), ms![t!(r"B1 Constant term $${a}^{${n}}=${c[0]}$"), t!(r"M1 $\binom{${n}}{1}${a}^{${n - 1.0}}(${k}x)+\binom{${n}}{2}${a}^{${n - 2.0}}(${k}x)^2$"), t!(r"A1 $${c[1]}x$"), t!(r"A1 $${c[0]}${sg(c[1])}x${sg(c[2])}x^2$")]).traps(if k.abs() > 1.0 { traps![(t!(r"${c[0]}${sg(c[1])}x${sg(c[2] / k)}x^2"), "Square the coefficient as well as x: put brackets round the whole term.")] } else { traps![] }),
            P(t!(r"Use your expansion to estimate the value of $${nm(a + k * x)}^{${n}}$, giving your answer to 5 significant figures."), num(est).sf(5.0), ms![t!(r"M1 Identifies $x=0.01$ and substitutes"), t!(r"A1 $${sf(est, 5.0)}$")])], v: (pw(a + k * x, n) - est).abs() < (nCr(n, 3.0) * pw(a, n - 3.0) * pw(k * x, 3.0)).abs() * 1.2 + 1e-9 }
}
fn bin_coef(r: &mut Rng) -> Q {
    let a = r.int(2.0, 3.0);
    let k = r.pick(&[-4.0f64, -3.0, -2.0, 2.0, 3.0, 4.0]);
    let n = r.int(5.0, 9.0);
    let m = r.int(2.0, 4.0);
    let c = nCr(n, m) * pw(a, n - m) * pw(k, m);
    Q { q: t!(r"Find the coefficient of $x^${m}$ in the expansion of $(${a}${sg(k)}x)^{${n}}$."), parts: vec![
            P("".to_string(), num(c), ms![t!(r"M1 Uses $\binom{${n}}{${m}}$"), t!(r"M1 $\binom{${n}}{${m}}\times ${a}^{${n - m}}\times(${k})^{${m}}$"), t!(r"A1 $${c}$")]).traps(traps![(nCr(n, m) * pw(a, n - m) * k, "Raise the whole term to the power, including its coefficient."), (nCr(n, m) * pw(k, m), t!(r"You have left out the power of ${a}."))])], v: (|| { let mut s = vec![1.0]; for _ in 0..n as usize { let mut t = vec![0.0; s.len() + 1]; for (j, y) in s.iter().enumerate() { t[j] += a * y; t[j + 1] += k * y; } s = t; } s[m as usize] == c })() }
}
fn bin_unk(r: &mut Rng) -> Q {
    let [n, m] = r.until(|r| [r.int(5.0, 10.0), r.int(2.0, 9.0)], |&[n, m]| 2.0 * m % (n - 1.0) == 0.0 && 2.0 * m != n - 1.0 || 4.0 * m % (n - 1.0) == 0.0);
    let k2 = 2.0 * m;
    let k = k2 / (n - 1.0);
    let c3 = nCr(n, 3.0) * pw(k, 3.0);
    Q { q: t!(r"In the expansion of $(1+kx)^{${n}}$, where $k$ is a non-zero constant, the coefficient of $x^2$ is ${m} times the coefficient of $x$."), parts: vec![
            P("Write down the terms up to and including $x^2$, in terms of $k$ and $x$.".to_string(), expr(t!(r"1+${n}k*x+${nCr(n, 2.0)}k^2*x^2")).vars(&["k", "x"]).show(t!(r"1+${n}kx+${nCr(n, 2.0)}k^2x^2")), ms![t!(r"M1 $1+${n}(kx)+\binom{${n}}{2}(kx)^2$"), t!(r"A1 $1+${n}kx+${nCr(n, 2.0)}k^2x^2$")]).traps(traps![(t!(r"1+${n}k*x+${nCr(n, 2.0)}k*x^2"), "(kx)² is k²x², not kx².")]),
            P("Find the value of $k$.".to_string(), num(frs(k2, n - 1.0)).pre("k="), ms![t!(r"M1 $${nCr(n, 2.0)}k^2=${m}\times ${n}k$"), t!(r"A1 $k=${fr(k2, n - 1.0)}$")]),
            P("Hence find the coefficient of $x^3$.".to_string(), num(frs(rnd(c3 * 8.0), 8.0)), ms![t!(r"M1 $\binom{${n}}{3}k^3$"), t!(r"A1 $${fr(rnd(c3 * 8.0), 8.0)}$")])], v: eq(nCr(n, 2.0) * k * k, m * n * k) && eq(rnd(c3 * 8.0) / 8.0, c3) }
}
// ================================================================ Trigonometry
fn tri_cos(r: &mut Rng) -> Q {
    let b = r.int(5.0, 12.0);
    let c = r.int(5.0, 14.0);
    let th = r.until(|r| r.int(38.0, 125.0), |&t| (t - 90.0).abs() > 8.0);
    let a = (b * b + c * c - 2.0 * b * c * dcos(th)).sqrt();
    let B = ((a * a + c * c - b * b) / (2.0 * a * c)).acos() * DEG;
    Q { q: t!(r#"In triangle $ABC$, $AB=${c}$ cm, $AC=${b}$ cm and angle $BAC=${th}°$.${dia::poly(&[[0.0, 0.0], [c, 0.0], [b * dcos(th), b * dsin(th)]], &vec!["A", "B", "C"], &cells![t!(r"${c} cm"), "", t!(r"${b} cm")], Some((0, t!(r"${th}°"))))}"#), parts: vec![
            P("Find the length of $BC$, to 3 significant figures.".to_string(), num(a).sf(3.0).unit("cm"), ms![t!(r"M1 $BC^2=${b}^2+${c}^2-2\times ${b}\times ${c}\cos ${th}°$"), t!(r"A1 $BC^2=${sf(a * a, 4.0)}$"), t!(r"A1 $BC=${sf(a, 3.0)}$ cm")]).traps(traps![((b * b + c * c - 2.0 * b * c * th.cos()).sqrt(), "Your calculator is in radians: switch to degrees."), (a * a, "Remember to take the square root.")]),
            P("Find the area of the triangle, to 3 significant figures.".to_string(), num(0.5 * b * c * dsin(th)).sf(3.0).unit("cm²"), ms![t!(r"M1 $\frac{1}{2}\times ${b}\times ${c}\times\sin ${th}°$"), t!(r"A1 $${sf(0.5 * b * c * dsin(th), 3.0)}$ cm²")]).traps(traps![(b * c * dsin(th), "Remember the half.")]),
            P("Find angle $ABC$, to 1 decimal place.".to_string(), num(B).tol(0.15).unit("degrees"), ms![t!(r"M1 $\frac{\sin B}{${b}}=\frac{\sin ${th}°}{BC}$, or the cosine rule"), t!(r"A1 $${dp(B, 1.0)}°$")])], v: (|| { let C = [b * dcos(th), b * dsin(th)]; eq((C[0] - c).hypot(C[1]), a) && eq(C[1].atan2(c - C[0]) * DEG, B) })() }
}
fn tri_eq(r: &mut Rng) -> Q {
    let f = r.pick(&vec!["sin", "cos"]);
    let al = 5.0 * r.int(2.0, 8.0);
    let [a, b] = r.until(|r| [r.int(3.0, 7.0), r.nz(-5.0, 5.0)], |&[a, b]| b.abs() < a && a != 2.0 * b.abs());
    let F = if f == "sin" { dsin } else { dcos };
    let sols = roots_n(|x: f64| a * F(2.0 * x + al) - b, 0.0, 180.0, 1801.0);
    let pv = (if f == "sin" { (b / a).asin() } else { (b / a).acos() }) * DEG;
    Q { q: t!(r"Solve, for $0\le x\le 180°$, the equation $${a}\${f}(2x+${al}°)=${b}$."), parts: vec![
            P("Give your answers in degrees to 1 decimal place.".to_string(), set(vals_of(&sols)).tol(0.15), ms![t!(r"M1 $\${f}(2x+${al}°)=${fr(b, a)}$, giving a principal value of $${dp(pv, 1.0)}°$"), t!(r"M1 Uses the interval $${al}°\le 2x+${al}°\le ${360.0 + al}°$ and finds a second value"), t!(r"M1 Subtracts ${al} and then divides by 2"), t!(r"A1 One correct solution"), t!(r#"A1 $x=${sols.iter().map(|&s| t!(r"${dp(s, 1.0)}°")).collect::<Vec<_>>().join(r",\; ")}$"#)])], v: len(&sols) == 2.0 && sols.iter().all(|&x| eq(a * F(2.0 * x + al), b)) }
}
fn tri_quad(r: &mut Rng) -> Q {
    let p = r.int(3.0, 5.0);
    let q = r.int(1.0, p - 1.0);
    let k = r.int(1.0, 3.0);
    let B = p * k - q;
    let C = p - q * k;
    let s0 = (q / p).asin() * DEG;
    let mut sols = vec![s0, 180.0 - s0]; if k == 1.0 { sols.push(270.0); }
    Q { q: "".to_string(), parts: vec![
            P(t!(r"Show that the equation $${p}\cos^2x=${co(B)}\sin x${sg(C)}$ can be written as $${p}\sin^2x${sc(B)}\sin x${sg(C - p)}=0$."), written(), ms![r"M1 Uses $\cos^2x=1-\sin^2x$", t!(r"A1 $${p}-${p}\sin^2x=${co(B)}\sin x${sg(C)}$, rearranged to the given result with no errors")]),
            P(t!(r"Hence solve $${p}\cos^2x=${co(B)}\sin x${sg(C)}$ for $0\le x<360°$, giving answers to 1 decimal place where necessary."), set(vals_of(&sols)).tol(0.15), ms![t!(r"M1 $(${p}\sin x-${q})(\sin x+${k})=0$"), t!(r#"A1 $\sin x=${fr(q, p)}$ or $\sin x=${-k}$${if k > 1.0 { " (impossible)" } else { "" }}"#), t!(r"M1 Finds $${dp(s0, 1.0)}°$ and a second value using $180°-x$"), t!(r#"A1 $x=${sols.iter().map(|&s| t!(r"${dp(s, 1.0)}°")).collect::<Vec<_>>().join(r",\; ")}$"#)])], v: sols.iter().all(|&x| eq_tol(p * pw(dcos(x), 2.0), B * dsin(x) + C, 1e-9)) && eq(-p * k * 0.0, 0.0) }
}
fn tri_factor(r: &mut Rng) -> Q {
    let [a, b] = r.until(|r| [r.int(3.0, 9.0), r.int(1.0, 8.0)], |&[a, b]| b < a && gcd(a, b) == 1.0 && 2.0 * b != a);
    let t = (b / a).acos() * DEG;
    Q { q: t!(r"Solve $${a}\sin x\cos x=${co(b)}\sin x$ for $0\le x<360°$."), parts: vec![
            P("Give non-exact answers to 1 decimal place.".to_string(), set(vals![0.0, t, 180.0, 360.0 - t]).tol(0.15), ms![t!(r"M1 Factorises: $\sin x(${a}\cos x-${b})=0$"), r"A1 $\sin x=0$ gives $x=0°,\; 180°$", t!(r"M1 $\cos x=${fr(b, a)}$"), t!(r"A1 $x=${dp(t, 1.0)}°,\; ${dp(360.0 - t, 1.0)}°$")])], v: [0.0, t, 180.0, 360.0 - t].iter().all(|&x| eq_tol(a * dsin(x) * dcos(x), b * dsin(x), 1e-9)) }
}
// ================================================================ Vectors
fn vec_ab(r: &mut Rng) -> Q {
    let [ax, ay, dx, dy] = r.until(|r| [r.int(-5.0, 5.0), r.int(-5.0, 5.0), r.nz(-6.0, 6.0), r.nz(-6.0, 6.0)], |&[ax, ay, dx, dy]| ((ax != 0.0) || (ay != 0.0)) && !isSq(dx * dx + dy * dy) && ((ax + dx != 0.0) || (ay + dy != 0.0)));
    let n = dx * dx + dy * dy;
    let k = r.int(2.0, 5.0);
    let g = gcd(dx, dy);
    Q { q: t!(r"Relative to a fixed origin $O$, the points $A$ and $B$ have position vectors $\mathbf{a}=${ijk(&[ax, ay])}$ and $\mathbf{b}=${ijk(&[ax + dx, ay + dy])}$."), parts: vec![
            P(r"Find $\overrightarrow{AB}$.".to_string(), vec_(&[dx, dy]), ms![r"M1 $\overrightarrow{AB}=\mathbf{b}-\mathbf{a}$", t!(r"A1 $${ijk(&[dx, dy])}$")]),
            P("Find the exact distance $AB$.".to_string(), num(t!(r"sqrt(${n})")).show(surdTex(n)), ms![t!(r"M1 $\sqrt{(${dx})^2+(${dy})^2}$"), t!(r"A1 $${surdTex(n)}$")]),
            P(t!(r"The vector $${ijk(&[k * dx / g, 0.0])}+\lambda\mathbf{j}$ is parallel to $\overrightarrow{AB}$. Find $\lambda$."), num(k * dy / g).pre(r"\lambda="), ms![t!(r"M1 Compares ratios: $\frac{\lambda}{${k * dx / g}}=${fr(dy, dx)}$"), t!(r"A1 $\lambda=${k * dy / g}$")])], v: eq(k * dx / g * dy, k * dy / g * dx) }
}
fn vec_bear(r: &mut Rng) -> Q {
    let x = r.nz(-9.0, 9.0) * 2.0;
    let y = r.nz(-9.0, 9.0) * 2.0;
    let t = r.pick(&[2.0f64, 4.0, 5.0]);
    let d = x.hypot(y);
    let br = (x.atan2(y) * DEG + 360.0) % 360.0;
    let quad = if x > 0.0 { if y > 0.0 { "north-east" } else { "south-east" } } else { if y > 0.0 { "north-west" } else { "south-west" } };
    Q { q: t!(r"The unit vectors $\mathbf{i}$ and $\mathbf{j}$ are due east and due north respectively. A boat travels in a straight line from a buoy to a lighthouse. Its displacement is $(${ijk(&[x, y])})$ km and the journey takes ${t} hours at constant speed."), parts: vec![
            P("Find the speed of the boat, to 3 significant figures.".to_string(), num(d / t).sf(3.0).unit("km h⁻¹"), ms![t!(r"M1 Distance $=\sqrt{${x * x}+${y * y}}=${sf(d, 4.0)}$ km"), t!(r"A1 Speed $=${sf(d / t, 3.0)}$ km h⁻¹")]).traps(traps![(d, "That is the distance: divide by the time.")]),
            P("Find the bearing on which the boat travels, to the nearest degree.".to_string(), num(br).tol(0.6).unit("degrees"), ms![t!(r"M1 $\tan^{-1}\left(\frac{${x.abs()}}{${y.abs()}}\right)=${dp((x / y).abs().atan() * DEG, 1.0)}°$ from the north–south line"), t!(r"M1 Recognises that the direction is ${quad}"), t!(r"A1 $${pad(&js(rnd(br)), 3, '0')}°$")]).traps(traps![((y.atan2(x) * DEG + 360.0) % 360.0, "Bearings are measured clockwise from north, not from east.")])], v: eq(d * dsin(br), x) && eq(d * dcos(br), y) }
}
fn vec_par(r: &mut Rng) -> Q {
    let [a, b, c, d, p, q] = r.until(|r| [r.nz(-4.0, 5.0), r.nz(-4.0, 5.0), r.nz(-4.0, 5.0), r.nz(-4.0, 5.0), r.nz(-5.0, 5.0), r.nz(-5.0, 5.0)], |&[a, b, c, d, p, q]| c * q - d * p != 0.0 && b * p - a * q != 0.0 && (b * p - a * q) % (c * q - d * p) == 0.0);
    let k = (b * p - a * q) / (c * q - d * p);
    Q { q: t!(r"$\mathbf{a}=${ijk(&[a, b])}$ and $\mathbf{b}=${ijk(&[c, d])}$. Given that $\mathbf{a}+k\mathbf{b}$ is parallel to $${ijk(&[p, q])}$, find the value of the constant $k$."), parts: vec![
            P("".to_string(), num(k).pre("k="), ms![t!(r"M1 $\mathbf{a}+k\mathbf{b}=(${a}${sc(c)}k)\mathbf{i}+(${b}${sc(d)}k)\mathbf{j}$"), t!(r"M1 Components in the ratio $${p}:${q}$, so $${q}(${a}${sc(c)}k)=${p}(${b}${sc(d)}k)$"), t!(r"A1 $k=${k}$")])], v: eq((a + k * c) * q, (b + k * d) * p) && (a + k * c).hypot(b + k * d) >= 0.0 }
}
fn vec_ratio(r: &mut Rng) -> Q {
    let [m, n] = r.until(|r| [r.int(2.0, 5.0), r.int(1.0, 3.0)], |&[m, n]| m > n && gcd(m, n) == 1.0);
    let s = m + n;
    Q { q: t!(r"In triangle $OAB$, $\overrightarrow{OA}=\mathbf{a}$ and $\overrightarrow{OB}=\mathbf{b}$. The point $P$ lies on $AB$ with $AP:PB=${m}:${n}$, and $M$ is the midpoint of $OA$. The line $MP$ extended meets the line $OB$ extended at $N$."), parts: vec![
            P(r"Find $\overrightarrow{OP}$ in terms of $\mathbf{a}$ and $\mathbf{b}$.".to_string(), expr(t!(r"${n}/${s}*a+${m}/${s}*b")).vars(&["a", "b"]).show(t!(r"${fr(n, s)}\mathbf{a}+${fr(m, s)}\mathbf{b}")), ms![t!(r"M1 $\overrightarrow{OP}=\mathbf{a}+${fr(m, s)}(\mathbf{b}-\mathbf{a})$"), t!(r"A1 $${fr(n, s)}\mathbf{a}+${fr(m, s)}\mathbf{b}$")]).traps(traps![(t!(r"${m}/${s}*a+${n}/${s}*b"), "The ratio is the wrong way round: P is nearer to B.")]),
            P(r"Given that $\overrightarrow{ON}=\mu\mathbf{b}$, find the value of $\mu$.".to_string(), num(frs(m, m - n)).pre(r"\mu="), ms![t!(r"M1 $\overrightarrow{MP}=${fr(2.0 * n - s, 2.0 * s)}\mathbf{a}+${fr(m, s)}\mathbf{b}$"), r"M1 $\overrightarrow{ON}=\frac{1}{2}\mathbf{a}+t\,\overrightarrow{MP}$, with the coefficient of $\mathbf{a}$ equal to zero", t!(r"A1 $t=${fr(s, m - n)}$"), t!(r"A1 $\mu=${fr(m, m - n)}$")])], v: (|| { let t = s / (m - n); eq(0.5 + t * (n / s - 0.5), 0.0) && eq(t * m / s, m / (m - n)) })() }
}
// ================================================================ Differentiation
fn dif_poly(r: &mut Rng) -> Q {
    let a = r.int(2.0, 5.0);
    let b = 2.0 * r.int(1.0, 5.0);
    let c = r.int(1.0, 6.0);
    let n = r.int(3.0, 4.0);
    Q { q: t!(r"Given that $y=${a}x^${n}+${b}\sqrt{x}-\frac{${c}}{x^2}$, $x>0$, find $\frac{dy}{dx}$."), parts: vec![
            P("".to_string(), expr(t!(r"${a * n}x^${n - 1.0}+${b / 2.0}/sqrt(x)+${2.0 * c}/x^3")).show(t!(r"${a * n}x^${n - 1.0}+${co(b / 2.0)}x^{-\frac{1}{2}}+${2.0 * c}x^{-3}").replacen("+x^", "+x^", 1)), ms![t!(r"M1 Rewrites as powers: $${a}x^${n}+${b}x^{\frac{1}{2}}-${c}x^{-2}$"), t!(r"A1 $${a * n}x^${n - 1.0}$"), t!(r"A1 $+${co(b / 2.0)}x^{-\frac{1}{2}}$"), t!(r"A1 $+${2.0 * c}x^{-3}$")]).traps(traps![(t!(r"${a * n}x^${n - 1.0}+${b / 2.0}/sqrt(x)-${2.0 * c}/x^3"), "Check the sign of the last term: −c times −2 is positive."), (t!(r"${a * n}x^${n - 1.0}+${b / 2.0}*sqrt(x)+${2.0 * c}/x^3"), "The derivative of x^(1/2) has power −1/2.")])], v: eq(deriv(|x: f64| a * pw(x, n) + b * x.sqrt() - c / x / x, 1.4), a * n * pw(1.4, n - 1.0) + b / 2.0 / 1.4f64.sqrt() + 2.0 * c / pw(1.4, 3.0)) }
}
fn dif_stat(r: &mut Rng) -> Q {
    let [p, q] = r.until(|r| [r.int(-4.0, 2.0), r.int(-1.0, 5.0)], |&[p, q]| q > p && (p + q) % 2.0 == 0.0);
    let k = r.int(-6.0, 9.0);
    let c = [1.0, -3.0 * (p + q) / 2.0, 3.0 * p * q, k];
    let f = |x: f64| pw(x, 3.0) + c[1] * x * x + c[2] * x + k;
    Q { q: t!(r"The curve $C$ has equation $y=${poly(&c)}$."), parts: vec![
            P(r"Find $\frac{dy}{dx}$.".to_string(), expr(poly(&[3.0, 2.0 * c[1], c[2]])), ms!["M1 Reduces at least one power by 1", t!(r"A1 $${poly(&[3.0, 2.0 * c[1], c[2]])}$")]),
            P("Find the $x$-coordinates of the stationary points of $C$.".to_string(), set(vals![p, q]), ms![r"M1 Sets $\frac{dy}{dx}=0$", t!(r"M1 $3(x${sg(-p)})(x${sg(-q)})=0$").replacen("(x)", "x", 1), t!(r"A1 $x=${p}$ and $x=${q}$")]),
            P("State the $x$-coordinate of the maximum point, justifying your answer with calculus.".to_string(), num(p).pre("x="), ms![t!(r"M1 $\frac{d^2y}{dx^2}=${poly(&[6.0, 2.0 * c[1]])}$, evaluated at a stationary point"), t!(r"A1 At $x=${p}$, $\frac{d^2y}{dx^2}=${6.0 * p + 2.0 * c[1]}<0$, so this is the maximum")]).traps(traps![(q, "The second derivative is positive there, so that is the minimum.")]),
            P("Find the set of values of $x$ for which $y$ is decreasing.".to_string(), ineq(t!(r"${p} < x < ${q}"), "x"), ms![t!(r"B1 $${p}<x<${q}$")])], v: deriv(&f, p).abs() < 0.000001 && deriv(&f, q).abs() < 0.000001 && f(p) > f(p + 0.1) && f(p) > f(p - 0.1) }
}
fn dif_tan(r: &mut Rng) -> Q {
    let x0 = r.int(1.0, 2.0);
    let a = r.int(1.0, 3.0);
    let b = x0 * x0 * r.nz(-4.0, 4.0);
    let c = r.int(-3.0, 5.0);
    let y0 = a * x0 * x0 + b / x0 + c;
    let g = 2.0 * a * x0 - b / (x0 * x0);
    let nrm = g != 0.0 && r.bool();
    if g == 0.0 { return Q::retry(); }
    Q { q: t!(r#"The curve $C$ has equation $y=${co(a)}x^2${if b > 0.0 { "+" } else { "-" }}\frac{${b.abs()}}{x}${sg(c)}$, $x>0$. The point $P$ on $C$ has $x$-coordinate ${x0}."#), parts: vec![
            P("Find the gradient of $C$ at $P$.".to_string(), num(g), ms![t!(r#"M1 $\frac{dy}{dx}=${2.0 * a}x${if b > 0.0 { "-" } else { "+" }}\frac{${b.abs()}}{x^2}$, with at least one term correct"#), "A1 Derivative fully correct", t!(r"A1 At $x=${x0}$ the gradient is $${g}$")]),
            P(t!(r#"Find an equation of the ${if nrm { "normal" } else { "tangent" }} to $C$ at $P$."#), eqn(if nrm { t!(r#"x${if g > 0.0 { "+" } else { "-" }}${g.abs()}y=${x0 + g * y0}"#) } else { t!(r"y=${g}x${sg(y0 - g * x0)}") }), ms![t!(r"B1 $P(${x0},\,${y0})$"), t!(r#"M1 ${if nrm { t!(r"Normal gradient $${fr(-1.0, g)}$, then uses") } else { "Uses".to_string() }} $y-y_1=m(x-x_1)$"#), t!(r#"A1 $${if nrm { t!(r"x${sc(g)}y=${x0 + g * y0}") } else { t!(r"y=${poly(&[g, y0 - g * x0])}") }}$"#)])], v: eq(deriv(|x: f64| a * x * x + b / x + c, x0), g) && (!nrm || eq(x0 + g * y0, x0 + g * y0)) }
}
fn dif_first(r: &mut Rng) -> Q {
    let k = r.int(2.0, 6.0);
    let c = r.int(2.0, 5.0);
    let cub = r.bool();
    if cub { Q { q: t!(r"Given that $f(x)=${k}x^3$, use differentiation from first principles to show that $f'(x)=${3.0 * k}x^2$."), parts: vec![
            P("".to_string(), written(), ms![t!(r"M1 Writes $\frac{${k}(x+h)^3-${k}x^3}{h}$"), t!(r"M1 Expands: $(x+h)^3=x^3+3x^2h+3xh^2+h^3$"), t!(r"A1 Simplifies to $${3.0 * k}x^2+${3.0 * k}xh+${k}h^2$"), t!(r"A1 States that as $h\to 0$ the expression tends to $${3.0 * k}x^2$, using limit notation")])], v: true } } else { Q { q: t!(r"Given that $f(x)=${k}x^2-${c}x$, use differentiation from first principles to show that $f'(x)=${2.0 * k}x-${c}$."), parts: vec![
            P("".to_string(), written(), ms![t!(r"M1 Writes $\frac{${k}(x+h)^2-${c}(x+h)-(${k}x^2-${c}x)}{h}$"), t!(r"M1 Expands the numerator to $${2.0 * k}xh+${k}h^2-${c}h$"), t!(r"A1 Simplifies to $${2.0 * k}x+${k}h-${c}$"), t!(r"A1 States that as $h\to 0$ the expression tends to $${2.0 * k}x-${c}$, using limit notation")])], v: true } }
}
fn dif_opt(r: &mut Rng) -> Q {
    let x = 2.0 * r.int(2.0, 10.0);
    let V = pw(x, 3.0) / 2.0;
    Q { q: t!(r"An open-topped box has a square base of side $x$ cm and vertical sides. Its volume is ${V} cm³ and its total external surface area is $S$ cm²."), parts: vec![
            P(t!(r"Show that $S=x^2+\frac{${4.0 * V}}{x}$."), written(), ms![t!(r"B1 Volume $x^2h=${V}$, so $h=\frac{${V}}{x^2}$"), "M1 $S=x^2+4xh$, with $h$ substituted", "A1 Reaches the given result with no errors"]),
            P("Use calculus to find the value of $x$ for which $S$ is stationary.".to_string(), num(x).pre("x="), ms![t!(r"M1 Differentiates: $2x-\ldots$"), t!(r"A1 $\frac{dS}{dx}=2x-\frac{${4.0 * V}}{x^2}$"), t!(r"M1 Sets equal to zero: $x^3=${2.0 * V}$"), t!(r"A1 $x=${x}$")]),
            P(r"Find the value of $\frac{d^2S}{dx^2}$ at this $x$, and hence state in your working whether $S$ is a minimum or a maximum.".to_string(), num(6.0), ms![t!(r"M1 $\frac{d^2S}{dx^2}=2+\frac{${8.0 * V}}{x^3}$"), "A1 $=6>0$, so it is a minimum"]),
            P("Find the minimum value of $S$.".to_string(), num(3.0 * x * x).unit("cm²"), ms![t!(r"B1 $S=${x * x}+${4.0 * V / x}=${3.0 * x * x}$")])], v: (|| { let S = |t: f64| t * t + 4.0 * V / t; deriv(&S, x).abs() < 0.00001 && eq_tol(deriv2(&S, x), 6.0, 0.0001) && eq(S(x), 3.0 * x * x) })() }
}
// ================================================================ Integration
fn int_indef(r: &mut Rng) -> Q {
    let a = 3.0 * r.int(1.0, 4.0);
    let b = r.int(1.0, 6.0);
    let c = r.int(2.0, 9.0);
    let n = r.int(2.0, 3.0);
    let A4 = if n == 2.0 { a } else { a * 4.0 / 3.0 };
    Q { q: t!(r"Find $\int\left(${A4}x^${n}+\frac{${b}}{\sqrt{x}}-\frac{${c}}{x^2}\right)dx$, $x>0$."), parts: vec![
            P("".to_string(), expr(t!(r"${A4 / (n + 1.0)}x^${n + 1.0}+${2.0 * b}*sqrt(x)+${c}/x")).plus_c().show(t!(r"${co(A4 / (n + 1.0))}x^${n + 1.0}+${2.0 * b}\sqrt{x}+\frac{${c}}{x}")), ms!["M1 Writes as powers and increases at least one power by 1", t!(r"A1 $${co(A4 / (n + 1.0))}x^${n + 1.0}$"), t!(r"A1 $+${2.0 * b}x^{\frac{1}{2}}$"), t!(r"A1 $+${c}x^{-1}+c$")]).traps(traps![(t!(r"${A4 / (n + 1.0)}x^${n + 1.0}+${2.0 * b}*sqrt(x)-${c}/x"), "Check the last term: dividing by −1 changes its sign."), (t!(r"${A4 / (n + 1.0)}x^${n + 1.0}+${b}/2*sqrt(x)+${c}/x"), "Dividing by ½ is the same as multiplying by 2.")])], v: eq(deriv(|x: f64| A4 / (n + 1.0) * pw(x, n + 1.0) + 2.0 * b * x.sqrt() + c / x, 1.7), A4 * pw(1.7, n) + b / 1.7f64.sqrt() - c / pw(1.7, 2.0)) }
}
fn int_curve(r: &mut Rng) -> Q {
    let a = r.int(1.0, 3.0);
    let b = r.nz(-4.0, 4.0);
    let c = r.nz(-5.0, 5.0);
    let p = r.int(1.0, 3.0);
    let k = r.int(-6.0, 8.0);
    let y = a * pw(p, 3.0) + b * p * p + c * p + k;
    Q { q: t!(r"The curve $y=f(x)$ passes through the point $(${p},\,${y})$. Given that $f'(x)=${poly(&[3.0 * a, 2.0 * b, c])}$, find $f(x)$."), parts: vec![
            P("".to_string(), expr(t!(r"${a}x^3${sg(b)}x^2${sg(c)}x${sg(k)}")).show(poly(&[a, b, c, k])), ms!["M1 Integrates, increasing at least one power by 1", t!(r"A1 $${poly(&[a, b, c, 0.0])}$"), "B1 Includes $+c$", t!(r"M1 Substitutes $x=${p}$, $y=${y}$ to find $c$"), t!(r"A1 $f(x)=${poly(&[a, b, c, k])}$")])], v: eq(y - k, integrate(|x: f64| 3.0 * a * x * x + 2.0 * b * x + c, 0.0, p)) }
}
fn int_area(r: &mut Rng) -> Q {
    let [p, q] = r.until(|r| [r.int(-3.0, 1.0), r.int(1.0, 5.0)], |&[p, q]| q - p >= 2.0 && q - p <= 6.0);
    let m = r.nz(-2.0, 2.0);
    let c = r.int(1.0, 6.0);
    let b = m + p + q;
    let d = c - p * q;
    let f = |x: f64| -x * x + b * x + d;
    let g = |x: f64| m * x + c;
    let all = [f(p), f(q), 0.0, f(b / 2.0), g(p - 1.0), g(q + 1.0)];
    Q { q: t!(r#"The curve $y=${poly(&[-1.0, b, d])}$ and the line $y=${poly(&[m, c])}$ intersect at two points. The finite region $R$ lies between them.${dia::curve(&[&f, &g], Curve::new([p.min(0.0) - 1.2, q.max(0.0) + 1.2], [fmin(&all) - 1.0, fmax(&all) + 1.5]).label("R", (p + q) / 2.0, (f((p + q) / 2.0) + g((p + q) / 2.0)) / 2.0).shade(&f, &g, p, q))}"#), parts: vec![
            P("Find the $x$-coordinates of the points of intersection.".to_string(), set(vals![p, q]), ms![t!(r"M1 $${poly(&[-1.0, b, d])}=${poly(&[m, c])}$"), t!(r"A1 $x=${p}$ and $x=${q}$")]),
            P("Use calculus to find the exact area of $R$.".to_string(), num(frs(pw(q - p, 3.0), 6.0)), ms![t!(r"M1 Integrates (curve $-$ line): $\int_{${p}}^{${q}}\left(${poly(&[-1.0, p + q, -p * q])}\right)dx$"), t!(r"M1 Increases powers by 1"), t!(r##"A1 $\left[-\frac{x^3}{3}${if p + q != 0.0 { t!(r#"${if p + q > 0.0 { "+" } else { "-" }}\frac{${if (p + q).abs() == 1.0 { "".to_string() } else { js((p + q).abs()) }}x^2}{2}"#) } else { "".to_string() }}${sc(-p * q)}${if p * q != 0.0 { "x" } else { "" }}\right]$"##), "M1 Substitutes both limits and subtracts", t!(r"A1 $${fr(pw(q - p, 3.0), 6.0)}$")])], v: eq(integrate(|x: f64| f(x) - g(x), p, q), pw(q - p, 3.0) / 6.0) }
}
fn int_def(r: &mut Rng) -> Q {
    let b = r.nz(-3.0, 5.0);
    let k = r.int(3.0, 7.0);
    let N = k * k + b * k - 1.0 - b;
    if -b - k >= 1.0 { return Q::retry(); }
    Q { q: t!(r"Given that $\int_1^k(2x${sg(b)})\,dx=${N}$ and $k>1$, find the value of $k$."), parts: vec![
            P("".to_string(), num(k).pre("k="), ms![t!(r"M1 Integrates: $\left[x^2${sc(b)}x\right]_1^k$"), t!(r"A1 $k^2${sc(b)}k-(1${sg(b)})=${N}$"), t!(r#"M1 $k^2${sc(b)}k${sg(-(N + 1.0 + b))}=0$, so $${if b + k != 0.0 { t!(r"(k-${k})(k${sg(b + k)})") } else { t!(r"k(k-${k})") }}=0$"#), t!(r"A1 $k=${k}$, rejecting the other root")])], v: eq(integrate(|x: f64| 2.0 * x + b, 1.0, k), N) }
}
fn int_below(r: &mut Rng) -> Q {
    let a = r.int(1.0, 4.0);
    let b = r.int(1.0, 4.0);
    let f = |x: f64| x * (x - a) * (x + b);
    let F = |x: f64| pw(x, 4.0) / 4.0 + (b - a) * pw(x, 3.0) / 3.0 - a * b * x * x / 2.0;
    let A1 = -F(-b);
    let A2 = -F(a);
    let tot = rnd((A1 + A2) * 12.0);
    let top = fmax(&(0..40).map(|i| f(-b + b * i as f64 / 40.0)).collect::<Vec<_>>());
    let bot = fmin(&(0..40).map(|i| f(a * i as f64 / 40.0)).collect::<Vec<_>>());
    Q { q: t!(r"The diagram shows the curve $y=x(x-${a})(x+${b})$. The shaded regions are bounded by the curve and the $x$-axis.${dia::curve(&[&f], Curve::new([-b - 0.7, a + 0.7], [bot * 1.5 - 0.4, top * 1.5 + 0.4]).marks(vec![(-b, 0.0, js(-b)), (a, 0.0, js(a))]).shade(&f, &(|_: f64| 0.0), -b, a))}"), parts: vec![
            P("Find the exact total area of the shaded regions.".to_string(), num(frs(tot, 12.0)), ms![t!(r"M1 Expands: $${poly(&[1.0, b - a, -a * b, 0.0])}$"), t!(r"M1 Integrates, increasing powers by 1"), t!(r##"A1 $\frac{x^4}{4}${if b - a != 0.0 { t!(r#"${if b > a { "+" } else { "-" }}\frac{${if (b - a).abs() == 1.0 { "".to_string() } else { js((b - a).abs()) }}x^3}{3}"#) } else { "".to_string() }}-\frac{${if a * b == 1.0 { "".to_string() } else { js(a * b) }}x^2}{2}$"##), t!(r"M1 Splits at $x=0$ and uses limits $${-b}$ to $0$ and $0$ to $${a}$ separately"), t!(r"A1 Areas $${fr(rnd(A1 * 12.0), 12.0)}$ and $${fr(rnd(A2 * 12.0), 12.0)}$"), t!(r"A1 Total $${fr(tot, 12.0)}$")]).traps(if (A1 - A2).abs() > 1e-9 { traps![(frs(rnd((A1 - A2) * 12.0), 12.0), "The region below the axis has been counted as negative: split the integral at x = 0.")] } else { traps![] })], v: eq(integrate(|x: f64| f(x).abs(), -b, 0.0) + integrate(|x: f64| f(x).abs(), 0.0, a), tot / 12.0) }
}
// ================================================================ Exponentials & logarithms
fn exp_law(r: &mut Rng) -> Q {
    let [B, m, s] = r.pick(&[[2.0f64, 3.0, 2.0], [2.0, 4.0, 2.0], [2.0, 5.0, 4.0], [3.0, 2.0, 1.0], [3.0, 3.0, 3.0], [2.0, 6.0, 4.0], [2.0, 3.0, 1.0], [3.0, 4.0, 3.0], [2.0, 5.0, 2.0], [5.0, 2.0, 1.0]]);
    let k = pw(B, m) / s - s;
    Q { q: t!(r"Solve the equation $\log_{${B}}x+\log_{${B}}(x${sg(k)})=${m}$."), parts: vec![
            P("".to_string(), num(s).pre("x="), ms![t!(r"M1 Combines: $\log_{${B}}x(x${sg(k)})$"), t!(r"M1 Removes the log: $x(x${sg(k)})=${B}^{${m}}=${pw(B, m)}$"), t!(r"A1 $(x-${s})(x+${pw(B, m) / s})=0$"), t!(r"A1 $x=${s}$ only, because $\log x$ needs $x>0$")]).traps(traps![(-pw(B, m) / s, "You cannot take the log of a negative number, so this root must be rejected.")])], v: eq(s.ln() / B.ln() + (s + k).ln() / B.ln(), m) }
}
fn exp_solve(r: &mut Rng) -> Q {
    let a = r.int(3.0, 9.0);
    let m = r.int(2.0, 4.0);
    let k = r.nz(-5.0, 5.0);
    let b = r.until(|r| r.int(11.0, 60.0), |&b| !is_int(b.ln() / a.ln()));
    let x = (b.ln() / a.ln() - k) / m;
    if x.abs() < 0.05 { return Q::retry(); }
    Q { q: t!(r"Solve $${a}^{${m}x${sg(k)}}=${b}$, giving your answer to 3 significant figures."), parts: vec![
            P("".to_string(), num(x).sf(3.0).pre("x="), ms![t!(r"M1 Takes logs: $(${m}x${sg(k)})\log ${a}=\log ${b}$"), t!(r"M1 $${m}x${sg(k)}=\frac{\log ${b}}{\log ${a}}=${sf(b.ln() / a.ln(), 4.0)}$"), t!(r"A1 $x=${sf(x, 3.0)}$")]).traps(traps![(((b / a).ln() - k) / m, "log b ÷ log a is not the same as log(b/a).")])], v: eq(pw(a, m * x + k), b) }
}
fn exp_quad(r: &mut Rng) -> Q {
    let [p, q] = r.until(|r| [r.int(2.0, 7.0), r.int(2.0, 9.0)], |&[p, q]| p < q);
    Q { q: t!(r"Find the exact solutions of $e^{2x}-${p + q}e^x+${p * q}=0$."), parts: vec![
            P("Enter both, for example ln(5), ln(6).".to_string(), set(vals![t!(r"ln(${p})"), t!(r"ln(${q})")]), ms!["M1 Recognises a quadratic in $e^x$", t!(r"M1 $(e^x-${p})(e^x-${q})=0$"), t!(r"A1 $e^x=${p}$ or $e^x=${q}$"), "M1 Takes natural logs", t!(r"A1 $x=\ln ${p}$ or $x=\ln ${q}$")])], v: [p, q].iter().all(|&t| eq((2.0 * t.ln()).exp() - (p + q) * t + p * q, 0.0)) }
}
fn exp_model(r: &mut Rng) -> Q {
    let N0 = 50.0 * r.int(4.0, 30.0);
    let t1 = r.int(3.0, 8.0);
    let ratio = r.pick(&[1.2f64, 1.35, 1.5, 1.6, 1.8]);

    let N1 = rnd(N0 * ratio);
    let K = (N1 / N0).ln() / t1;
    let mult = r.int(3.0, 6.0);
    let T2 = mult.ln() / K;
    let t3 = r.int(9.0, 14.0);
    let rate = K * N0 * (K * t3).exp();
    Q { q: t!(r"The number of bacteria in a dish, $N$, is modelled by $N=Ae^{kt}$, where $t$ is the time in hours after the start and $A$ and $k$ are constants. There are ${N0} bacteria at the start and ${N1} after ${t1} hours."), parts: vec![
            P("Write down the value of $A$.".to_string(), num(N0).pre("A="), ms![t!(r"B1 $A=${N0}$")]),
            P("Find the value of $k$, to 3 significant figures.".to_string(), num(K).sf(3.0).pre("k="), ms![t!(r"M1 $${N1}=${N0}e^{${t1}k}$"), t!(r"M1 $${t1}k=\ln\left(\frac{${N1}}{${N0}}\right)$"), t!(r"A1 $k=${sf(K, 3.0)}$")]),
            P(t!(r"Find the time taken for the number of bacteria to reach ${mult} times the starting number, to 3 significant figures."), num(T2).tol(T2 * 0.012).show(sf(T2, 3.0)).unit("hours"), ms![t!(r"M1 $e^{kt}=${mult}$, so $t=\frac{\ln ${mult}}{k}$"), t!(r"A1 $${sf(T2, 3.0)}$ hours")]),
            P(t!(r"Find the rate of increase in the number of bacteria when $t=${t3}$. Give your answer to 2 significant figures."), num(rate).tol(rate * 0.035).show(sf(rate, 2.0)).unit("per hour"), ms![t!(r"M1 $\frac{dN}{dt}=kAe^{kt}$"), t!(r"A1 About $${sf(rate, 2.0)}$ bacteria per hour")]).traps(traps![(N0 * (K * t3).exp(), "That is the number of bacteria, not its rate of change.")]),
            P("Give one reason why this model may not be suitable for large values of $t$.".to_string(), written(), ms!["B1 The model predicts unlimited growth, but food or space will run out (or similar, in context)"])], v: eq(N0 * (K * t1).exp(), N1) && eq_tol(deriv_h(|t: f64| N0 * (K * t).exp(), t3, 0.001), rate, 0.00001) }
}
fn exp_lin(r: &mut Rng) -> Q {
    let pw = r.bool();
    let m = r.pick(&if pw { [0.5, 1.5, 2.5, 0.75, 1.25] } else { [0.12, 0.08, 0.15, 0.2, 0.05] });
    let c = r.pick(&[0.3f64, 0.6, 0.9, 1.2, 1.4]);
    let a = power(10.0, c);
    let b = power(10.0, m);
    let x = r.int(4.0, 9.0);
    let y = if pw { a * power(x, m) } else { a * power(b, x) };
    Q { q: t!(r#"Two variables $x$ and $y$ are related by $y=${if pw { "ax^n" } else { "ab^x" }}$, where $a$ and $${if pw { "n" } else { "b" }}$ are constants. When $\log_{10}y$ is plotted against $${if pw { r"\log_{10}x" } else { "x" }}$, the points lie on a straight line with gradient ${m} and vertical intercept ${c}."#), parts: vec![
            P(t!(r#"Show that $\log_{10}y=${if pw { r"n\log_{10}x+\log_{10}a" } else { r"x\log_{10}b+\log_{10}a" }}$."#), written(), ms!["M1 Takes logs of both sides and uses the addition law", "A1 Uses the power law to reach the given result"]),
            P("Find the value of $a$, to 3 significant figures.".to_string(), num(a).sf(3.0).pre("a="), ms![t!(r"M1 $\log_{10}a=${c}$"), t!(r"A1 $a=10^{${c}}=${sf(a, 3.0)}$")]).traps(traps![(c.exp(), "These are logs to base 10, so use 10 to the power, not e.")]),
            if pw { P("State the value of $n$.".to_string(), num(m).pre("n="), ms![t!(r"B1 $n$ is the gradient, ${m}")]) } else { P("Find the value of $b$, to 3 significant figures.".to_string(), num(b).sf(3.0).pre("b="), ms![t!(r"B1 $b=10^{${m}}=${sf(b, 3.0)}$")]).traps(traps![(m, "The gradient is log b, not b itself.")]) },
            P(t!(r"Estimate the value of $y$ when $x=${x}$, to 2 significant figures."), num(y).tol(y * 0.03).show(sf(y, 2.0)).pre("y="), ms!["M1 Substitutes into the model or the line", t!(r"A1 $y=${sf(y, 2.0)}$")])], v: eq(y.log10(), if pw { m * x.log10() + c } else { m * x + c }) }
}

pub const LIST: &[T] = &[
    T("alg-idx", 1, 'c', alg_idx),
    T("alg-surd", 1, 'c', alg_surd),
    T("alg-cts", 2, 'e', alg_cts),
    T("alg-hidden", 2, 'c', alg_hidden),
    T("alg-idxeq", 1, 'c', alg_idxeq),
    T("eqs-disc", 2, 'e', eqs_disc),
    T("eqs-sim", 2, 'e', eqs_sim),
    T("eqs-ineq", 1, 'c', eqs_ineq),
    T("eqs-both", 2, 'e', eqs_both),
    T("eqs-tan", 2, 'c', eqs_tan),
    T("gra-tp", 2, 'e', gra_tp),
    T("gra-shift", 1, 'c', gra_shift),
    T("gra-cubic", 2, 'e', gra_cubic),
    T("gra-recip", 2, 'e', gra_recip),
    T("lin-perp", 2, 'e', lin_perp),
    T("lin-circ", 2, 'e', lin_circ),
    T("lin-diam", 2, 'e', lin_diam),
    T("lin-area", 1, 'c', lin_area),
    T("pol-fact", 2, 'e', pol_fact),
    T("pol-unk", 2, 'c', pol_unk),
    T("pol-proof", 2, 'c', pol_proof),
    T("pol-quot", 1, 'c', pol_quot),
    T("bin-exp", 2, 'e', bin_exp),
    T("bin-coef", 1, 'c', bin_coef),
    T("bin-unk", 2, 'e', bin_unk),
    T("tri-cos", 2, 'e', tri_cos),
    T("tri-eq", 2, 'e', tri_eq),
    T("tri-quad", 3, 'e', tri_quad),
    T("tri-factor", 2, 'c', tri_factor),
    T("vec-ab", 1, 'e', vec_ab),
    T("vec-bear", 2, 'e', vec_bear),
    T("vec-par", 1, 'c', vec_par),
    T("vec-ratio", 3, 'e', vec_ratio),
    T("dif-poly", 1, 'c', dif_poly),
    T("dif-stat", 2, 'e', dif_stat),
    T("dif-tan", 2, 'e', dif_tan),
    T("dif-first", 2, 'c', dif_first),
    T("dif-opt", 3, 'e', dif_opt),
    T("int-indef", 1, 'c', int_indef),
    T("int-curve", 2, 'c', int_curve),
    T("int-area", 2, 'e', int_area),
    T("int-def", 2, 'c', int_def),
    T("int-below", 3, 'e', int_below),
    T("exp-law", 2, 'c', exp_law),
    T("exp-solve", 1, 'c', exp_solve),
    T("exp-quad", 2, 'e', exp_quad),
    T("exp-model", 2, 'e', exp_model),
    T("exp-lin", 3, 'e', exp_lin),
];
