//! Pure Mathematics Year 2: questions for textbook sections the first bank missed.
use super::*;

// ================================================================ 1 Algebraic methods
fn afr_mul(r: &mut Rng) -> Q {
    let [p, q, s, t] = r.until(|r| [r.int(2.0, 6.0), r.nz(-6.0, 6.0), r.nz(-6.0, 6.0), r.nz(-6.0, 6.0)], |&[p, q, s, t]| q.abs() != p && s != t && s != q && t != q && t.abs() != p && s.abs() != p);
    let (n1, d1, n2, d2) = (poly(&[1.0, 0.0, -p * p]), poly(&[1.0, p + q, p * q]), poly(&[1.0, t - p, -p * t]), poly(&[1.0, q + s, q * s])); let e = |x: f64| (x * x - p * p) / ((x + p) * (x + q)) / ((x - p) * (x + t) / ((x + q) * (x + s)));
    one(t!(r"Simplify $$\frac{${n1}}{${d1}}\div\frac{${n2}}{${d2}}$$ giving your answer in the form $\frac{x+a}{x+b}$. Enter $(a, b)$."), pt(vals![s, t]),
        ms!["M1 Turns the second fraction over and multiplies", "M1 Factorises at least two of the quadratics", t!(r"A1 $\frac{(${poly(&[1.0, -p])})(${poly(&[1.0, p])})(${poly(&[1.0, q])})(${poly(&[1.0, s])})}{(${poly(&[1.0, p])})(${poly(&[1.0, q])})(${poly(&[1.0, -p])})(${poly(&[1.0, t])})}$"), t!(r"A1 $\frac{${poly(&[1.0, s])}}{${poly(&[1.0, t])}}$")], eq(e(9.3), (9.3 + s) / (9.3 + t)))
}
fn afr_add(r: &mut Rng) -> Q {
    let [a, b, p, q] = r.until(|r| [r.int(1.0, 7.0), r.nz(-7.0, 7.0), r.nz(-6.0, 6.0), r.nz(-6.0, 6.0)], |&[a, b, p, q]| p != q && a + b != 0.0 && a * q + b * p != 0.0); let (m, n) = (a + b, a * q + b * p);
    one(t!(r#"Write $$\frac{${a}}{${poly(&[1.0, p])}}${if b < 0.0 { "-" } else { "+" }}\frac{${b.abs()}}{${poly(&[1.0, q])}}$$ as a single fraction in the form $\frac{Ax+B}{(${poly(&[1.0, p])})(${poly(&[1.0, q])})}$. Enter $(A, B)$."#), pt(vals![m, n]),
        ms![t!(r"M1 $\frac{${a}(${poly(&[1.0, q])})${sg(b)}(${poly(&[1.0, p])})}{(${poly(&[1.0, p])})(${poly(&[1.0, q])})}$"), t!("A1 One of $A=${m}$, $B=${n}$"), "A1 Both correct"], eq(a / (9.3 + p) + b / (9.3 + q), (m * 9.3 + n) / ((9.3 + p) * (9.3 + q))))
}
fn afr_div(r: &mut Rng) -> Q {
    let [a, b, c, d] = r.until(|r| [r.int(1.0, 4.0), r.nz(-6.0, 6.0), r.nz(-9.0, 9.0), r.nz(-4.0, 4.0)], |&[a, b, _, d]| b + a * d != 0.0); let top = poly(&[a, b + a * d, c + b * d]); let f = fn_of(&top);
    one(t!(r"Given that $$\frac{${top}}{${poly(&[1.0, d])}}\equiv Ax+B+\frac{C}{${poly(&[1.0, d])}}$$ find the values of $A$, $B$ and $C$. Enter $(A, B, C)$."), pt(vals![a, b, c]), ms!["M1 Uses algebraic division, or multiplies through and compares coefficients", t!("A1 $A=${a}$"), t!("A1 $B=${b}$"), t!(r"A1 $C=${c}$, the remainder")], eq(f(7.3) / (7.3 + d), a * 7.3 + b + c / (7.3 + d)))
}
// ================================================================ 2 Functions and graphs
fn mod_graph(r: &mut Rng) -> Q {
    let [a, b, k] = r.until(|r| [r.int(2.0, 5.0), r.nz(-9.0, 9.0), r.int(2.0, 12.0)], |&[a, b, k]| b % a != 0.0 && k != b.abs()); let f = move |x: f64| (a * x + b).abs(); let v = -b / a;
    qs(t!(r"The diagram shows the graph of $y=|${poly(&[a, b])}|$.${dia::curve(&[&f], Curve::new([v - 4.0, v + 4.0], [-a * 0.8, a * 4.2]))}"), vec![
        p_(r"Find the $x$-coordinate of the point where the graph meets the $x$-axis.", num(frs(-b, a)).pre("x="), ms![t!("B1 $x=${fr(-b, a)}$")]),
        p_(r"Find the $y$-coordinate of the point where the graph crosses the $y$-axis.", num(b.abs()).pre("y="), ms![t!("B1 $|${b}|=${b.abs()}$")]),
        p_(t!("Solve $|${poly(&[a, b])}|=${k}$."), set(vals![frs(k - b, a), frs(-k - b, a)]), ms![t!("M1 $${poly(&[a, b])}=${k}$ or $${poly(&[a, b])}=-${k}$"), t!("A1 $x=${fr(k - b, a)}$"), t!("A1 $x=${fr(-k - b, a)}$")])], eq(f((k - b) / a), k) && eq(f((-k - b) / a), k))
}
fn fun_map(r: &mut Rng) -> Q {
    let [a, b] = [r.nz(-5.0, 5.0), r.int(2.0, 6.0)]; let i = r.below(4); let sq = poly(&[1.0, 0.0, a]);
    let (f, dom, ty, rg, y, sol): (String, String, usize, String, f64, Vec<Val>) = match i { 0 => (sq.clone(), r"x\in\mathbb{R}".into(), 1, t!("y>=${a}"), b * b + a, vals![b, -b]), 1 => (sq.clone(), r"x\ge 0".into(), 0, t!("y>=${a}"), b * b + a, vals![b]), 2 => (t!("e^x${sg(a)}"), r"x\in\mathbb{R}".into(), 0, t!("y>${a}"), 1.0 + a, vals![0.0]), _ => (poly(&[-1.0, 0.0, a]), r"x\in\mathbb{R}".into(), 1, t!("y<=${a}"), a - b * b, vals![b, -b]) };
    qs(t!(r"The function $f$ is defined by $f(x)=${f}$, $${dom}$."), vec![
        p_("Which describes $f$?", mc(ms!["One-to-one", "Many-to-one", "Not a function"], ty as f64), ms![if ty == 0 { "B1 One-to-one: each value of $f(x)$ comes from only one value of $x$" } else { "B1 Many-to-one: for example, $x=1$ and $x=-1$ give the same value" }]),
        p_("Find the range of $f$. Write it as an inequality in $y$.", ineq(&rg, "y"), ms![t!(r#"B1 $${rg.replace(">=", r"\ge ").replace("<=", r"\le ")}$"#)]),
        p_(t!("Solve $f(x)=${y}$."), set(sol), ms![if i == 2 { t!("B1 $e^x=1$, so $x=0$") } else if i == 1 { t!(r"B1 $x=${b}$ only, since $x\ge 0$") } else { t!(r"B1 $x=\pm ${b}$") }]),
        p_("Does $f$ have an inverse function?", mcq(r, if ty == 0 { "Yes, because it is one-to-one" } else { "No, because it is many-to-one" }, ms![if ty == 0 { "No, because its range is restricted" } else { "Yes, because every function has an inverse" }]), ms!["B1 Only one-to-one functions have an inverse function"])], true)
}
fn mod_sk(r: &mut Rng) -> Q {
    let [p, q] = r.until(|r| [r.int(2.0, 6.0), r.int(1.0, 5.0)], |&[p, q]| p > q); let c = p * p - q * q; let k = if q > 1.0 { r.int(1.0, q * q - 1.0) } else { 0.5 }; let f = move |x: f64| x * x - 2.0 * p * x + c; let n = roots(|x| f(x).abs() - k, -20.0, 25.0).len() as f64;
    qs(t!(r"$f(x)=${poly(&[1.0, -2.0 * p, c])}$. The graph of $y=f(x)$ has a minimum point at $(${p},\,-${q * q})$ and crosses the $x$-axis at $x=${p - q}$ and $x=${p + q}$."), vec![
        p_(r"Find the coordinates of the local maximum point of $y=|f(x)|$.", pt(vals![p, q * q]), ms![t!(r"B1 $(${p},\,${q * q})$: the part below the $x$-axis is reflected")]),
        p_(t!("State the number of solutions of the equation $|f(x)|=${k}$."), num(n), ms![t!("B1 ${n}, since $0<${k}<${q * q}$")]),
        p_(r"Find the $x$-coordinates of the minimum points of $y=f(|x|)$.", set(vals![p, -p]), ms![t!(r"B1 $x=${p}$"), t!(r"B1 $x=-${p}$, since the graph is symmetrical about the $y$-axis")]),
        p_(r"Find the $y$-coordinate of the point where $y=f(|x|)$ crosses the $y$-axis.", num(c), ms![t!("B1 ${c}")])], n == 4.0 && eq(f(p), -q * q))
}
fn mod_k(r: &mut Rng) -> Q {
    let [a, b, c, m] = r.until(|r| [r.int(3.0, 12.0), r.int(2.0, 4.0), r.nz(-5.0, 5.0), r.int(1.0, 5.0)], |&[a, b, _, m]| a != b * m); let w = a - b * m; let f = move |x: f64| a - b * (x - c).abs();
    qs(t!(r"The function $f$ is defined by $f(x)=${a}-${b}|${poly(&[1.0, -c])}|$, $x\in\mathbb{R}$."), vec![
        p_("Find the coordinates of the vertex of the graph of $y=f(x)$.", pt(vals![c, a]), ms![t!(r"B1 $(${c},\,${a})$")]),
        p_("State the range of $f$ as an inequality in $y$.", ineq(t!("y<=${a}"), "y"), ms![t!(r"B1 $y\le ${a}$")]),
        p_("Find the set of values of $k$ for which $f(x)=k$ has two distinct solutions.", ineq(t!("k<${a}"), "k"), ms![t!("B1 $k<${a}$")]),
        p_(t!("Solve the inequality $f(x)>${w}$."), ineq(t!("${c - m}<x<${c + m}"), "x"), ms![t!("M1 $|${poly(&[1.0, -c])}|<${m}$"), t!("M1 Finds the critical values $${c - m}$ and $${c + m}$"), t!("A1 $${c - m}<x<${c + m}$")])], eq(f(c + m) + 40.0, w + 40.0) && f(c) > w)
}
// ================================================================ 3 Sequences and series
fn seq_nth(r: &mut Rng) -> Q {
    let [a, d, n, k] = r.until(|r| [r.int(-9.0, 30.0), r.nz(-7.0, 9.0), r.int(12.0, 40.0), r.int(8.0, 30.0)], |&[a, d, n, k]| d.abs() > 1.0 && n != k && a != d && a != 0.0); let u = |n: f64| a + (n - 1.0) * d; let e = poly_in(&[d, a - d], "n");
    qs(t!(r"An arithmetic sequence begins $${u(1.0)},\,${u(2.0)},\,${u(3.0)},\,${u(4.0)},\,\ldots$"), vec![
        p_(r"Find an expression for the $n$th term, $u_n$.", expr(&e).vars(&["n"]).pre("u_n="), ms![t!("M1 Common difference $${d}$"), t!("A1 $u_n=${e}$")]),
        p_(t!("Find the ${n}th term."), num(u(n)), ms![t!("B1 $${u(n)}$")]).traps(traps![(a + n * d, "Add the common difference n − 1 times, not n times.")]),
        p_(t!("Which term of the sequence is equal to $${u(k)}$?"), num(k).pre("n="), ms![t!("M1 $${e}=${u(k)}$"), t!("A1 $n=${k}$")])], eq(fn_of(e.replace('n', "x"))(k) + 999.0, u(k) + 999.0))
}
fn geo_nth(r: &mut Rng) -> Q {
    let (a, p, q) = r.until(|r| (r.int(2.0, 20.0), r.int(2.0, 7.0), r.int(1.0, 5.0)), |&(_, p, q)| p > q && gcd(p, q) == 1.0); let a = a * q * q; let k = p / q; let (u2, u3) = (rnd(a * k), rnd(a * k * k)); let (n, big) = (r.int(8.0, 15.0), r.pick(&[10.0, 50.0, 100.0]) * a * r.int(2.0, 9.0)); let m = (big / a).ln() / k.ln(); let least = m.floor() + 2.0; let un = a * k.powf(n - 1.0); if (m - rnd(m)).abs() < 1e-6 { return Q::retry(); }
    qs(t!(r"The first three terms of a geometric sequence are $${a}$, $${u2}$ and $${u3}$."), vec![
        p_("Find the common ratio.", num(frs(p, q)).pre("r="), ms![t!(r"B1 $\frac{${u2}}{${a}}=${fr(p, q)}$")]),
        p_(t!("Find the ${n}th term, to 3 significant figures."), num(un).tol(un * 0.006).show(sf(un, 3.0)), ms![t!(r"M1 $${a}\times\left(${fr(p, q)}\right)^{${n - 1.0}}$"), t!("A1 $${sf(un, 3.0)}$")]).traps(traps![(a * k.powf(n), "The power is one less than the number of the term.")]),
        p_(t!("Find the number of the first term that is greater than ${big}."), num(least).pre("n="), ms![t!(r"M1 $${a}\times\left(${fr(p, q)}\right)^{n-1}>${big}$"), t!(r"M1 Takes logs: $n-1>${sf(m, 4.0)}$"), t!("A1 $n=${least}$")])], a * k.powf(least - 1.0) > big && a * k.powf(least - 2.0) < big)
}
fn geo_sum(r: &mut Rng) -> Q {
    let (a, k) = (r.int(2.0, 12.0), r.pick(&[2.0, 3.0, 1.5, 1.2, 1.1])); let n = r.int(8.0, 14.0); let s = |n: f64| a * (pw(k, n) - 1.0) / (k - 1.0); let big = 1000.0 * r.int(5.0, 60.0); let m = (big * (k - 1.0) / a + 1.0).ln() / k.ln(); let least = m.ceil(); if (m - rnd(m)).abs() < 0.001 { return Q::retry(); }
    qs(t!("A geometric series has first term ${a} and common ratio ${k}."), vec![
        p_(t!("Find the sum of the first ${n} terms, to 4 significant figures where necessary."), num(s(n)).tol(s(n) * 0.0006).show(if is_int(s(n)) { js(s(n)) } else { sf(s(n), 4.0) }), ms![t!(r"M1 $\frac{${a}(${k}^{${n}}-1)}{${k}-1}$"), t!("A1 $${if is_int(s(n)) { js(s(n)) } else { sf(s(n), 4.0) }}$")]),
        p_(t!("Find the least number of terms for which the sum exceeds ${big}."), num(least).pre("n="), ms![t!(r"M1 $\frac{${a}(${k}^n-1)}{${nm(k - 1.0)}}>${big}$"), t!(r"M1 $n>\frac{\ln ${sf(big * (k - 1.0) / a + 1.0, 6.0)}}{\ln ${k}}=${sf(m, 4.0)}$"), t!("A1 $n=${least}$")])], s(least) > big && s(least - 1.0) < big && eq((0..n as i32).map(|i| a * pw(k, i as f64)).sum::<f64>(), s(n)))
}
fn sig_geo(r: &mut Rng) -> Q {
    let (a, b, n) = (r.int(2.0, 9.0), r.int(2.0, 4.0), r.int(5.0, 8.0)); let s = a * b * (pw(b, n) - 1.0) / (b - 1.0); let (c, p, q) = r.until(|r| (r.int(2.0, 12.0), r.int(1.0, 4.0), r.int(2.0, 7.0)), |&(_, p, q)| p < q && gcd(p, q) == 1.0); let inf = frs(c * p, q - p);
    qs("Evaluate these geometric series.", vec![
        p_(t!(r"Find the value of $\sum_{r=1}^{${n}}${a}\times ${b}^r$."), num(s), ms![t!("M1 Geometric with first term ${a * b}, common ratio ${b} and ${n} terms"), t!(r"M1 $\frac{${a * b}(${b}^${n}-1)}{${b}-1}$"), t!("A1 ${s}")]).traps(traps![(s / b, "The first term is found by putting r = 1, which already includes one factor.")]),
        p_(t!(r"Find the exact value of $\sum_{r=1}^{\infty}${c}\left(${fr(p, q)}\right)^r$."), num(&inf), ms![t!(r"M1 First term $${fr(c * p, q)}$, common ratio $${fr(p, q)}$, and $|r|<1$"), t!(r"A1 $\frac{${fr(c * p, q)}}{1-${fr(p, q)}}=${fr(c * p, q - p)}$")])], eq((1..=n as i32).map(|i| a * pw(b, i as f64)).sum::<f64>(), s) && eq((1..400).map(|i| c * (p / q).powi(i)).sum::<f64>(), val(&inf)))
}
fn bi2_unk(r: &mut Rng) -> Q {
    let (nn, nd) = r.pick(&[(-1.0, 1.0), (-2.0, 1.0), (-3.0, 1.0), (1.0, 2.0), (-1.0, 2.0)]); let n = nn / nd; let a = nd * r.nz(-4.0, 4.0); let (p, q) = (n * a, n * (n - 1.0) / 2.0 * a * a); let c3 = n * (n - 1.0) * (n - 2.0) / 6.0 * a * a * a;
    if a.abs() == 1.0 { return Q::retry(); }
    qs(t!(r"The expansion of $(1+ax)^n$ in ascending powers of $x$ begins $1${sg(p)}x${sg(q)}x^2+\ldots$, where $a$ and $n$ are constants and $n$ is not a positive integer."), vec![
        p_("Find the values of $a$ and $n$. Enter $(a, n)$.", pt(vals![a, frs(nn, nd)]), ms![t!("M1 $na=${p}$"), t!(r"M1 $\frac{n(n-1)}{2}a^2=${q}$"), t!(r"M1 Eliminates one unknown, for example $\frac{n-1}{2n}=\frac{${q}}{${p * p}}$"), t!("A1 $a=${a}$, $n=${fr(nn, nd)}$")]),
        p_(r"Find the coefficient of $x^3$.", num(c3), ms![t!(r"M1 $\frac{n(n-1)(n-2)}{3!}a^3$"), t!("A1 $${c3}$")]),
        p_(r"State the set of values of $x$ for which the expansion is valid.", ineq(t!("-${frs(1.0, a.abs())}<x<${frs(1.0, a.abs())}"), "x"), ms![t!(r"B1 $|x|<\frac{1}{${a.abs()}}$")])], { let x = 0.001 / a; eq_tol(((1.0 + a * x).powf(n) - 1.0 - p * x - q * x * x) / (x * x * x), c3, 0.02) })
}
// ================================================================ 5, 6, 7 Radians and trigonometry
fn rad_conv(r: &mut Rng) -> Q {
    let d = r.pick(&[15.0, 36.0, 40.0, 72.0, 75.0, 105.0, 108.0, 140.0, 150.0, 210.0, 225.0, 240.0, 300.0]); let (p, q) = r.pick(&[(2.0, 9.0), (5.0, 12.0), (3.0, 5.0), (7.0, 6.0), (4.0, 15.0), (11.0, 12.0)]); let (n, m) = r.pick(&[(2.0, 3.0), (3.0, 4.0), (5.0, 6.0), (7.0, 6.0), (5.0, 4.0), (4.0, 3.0), (5.0, 3.0), (7.0, 4.0), (11.0, 6.0)]); let f = r.pick(&["sin", "cos", "tan"]); let (s, l) = y1pure::exact_trig(f, n * 180.0 / m);
    qs("Do not use a calculator for this question.", vec![
        p_(t!(r"Write ${d}° in radians, as a multiple of $\pi$."), num(pis(d, 180.0)), ms![t!("B1 $${pit(d, 180.0)}$")]),
        p_(t!("Convert $${pit(p, q)}$ radians to degrees."), num(p * 180.0 / q).unit("°"), ms![t!("B1 $${p * 180.0 / q}°$")]),
        p_(t!(r"Find the exact value of $\${f}${pit(n, m)}$."), num(&s).show(&l), ms!["M1 Uses the related acute angle and the correct quadrant", t!("A1 $${l}$")])], eq(val(&pis(d, 180.0)) * DEG, d))
}
fn rad_arc(r: &mut Rng) -> Q {
    let (rr, th) = (r.int(4.0, 15.0), r.int(3.0, 28.0) / 10.0); let l = rr * th; let (r2, l2) = (r.int(5.0, 12.0), r.int(3.0, 20.0)); let maj = rr * (2.0 * PI - th);
    qs(t!(r#"The points $A$ and $B$ lie on a circle with centre $O$ and radius ${rr} cm. Angle $AOB=${th}$ radians.${dia::sector(th, &t!("${rr} cm"), &js(th))}"#), vec![
        p_(r"Find the length of the minor arc $AB$.", num(round(l, 6.0)).unit("cm"), ms![t!(r"B1 $${rr}\times ${th}=${nm(l)}$ cm")]),
        p_(r"Find the length of the major arc $AB$, to 3 significant figures.", num(maj).sf(3.0).unit("cm"), ms![t!(r"M1 $${rr}(2\pi-${th})$"), t!("A1 $${sf(maj, 3.0)}$ cm")]),
        p_(t!("An arc of length ${l2} cm is cut from a circle of radius ${r2} cm. Find, in radians, the angle it subtends at the centre."), num(frs(l2, r2)), ms![t!(r"B1 $\frac{${l2}}{${r2}}$ radians")])], eq(l + maj, 2.0 * PI * rr))
}
fn sec_val(r: &mut Rng) -> Q {
    let (a, b, h) = r.pick(&[(3.0, 4.0, 5.0), (4.0, 3.0, 5.0), (5.0, 12.0, 13.0), (12.0, 5.0, 13.0), (8.0, 15.0, 17.0), (7.0, 24.0, 25.0)]); let x = r.int(10.0, 80.0); let g = r.pick(&["sec", "cosec", "cot"]); let v = match g { "sec" => 1.0 / dcos(x), "cosec" => 1.0 / dsin(x), _ => 1.0 / dtan(x) }; let under = match g { "sec" => r"\cos", "cosec" => r"\sin", _ => r"\tan" }; let y = r.pick(&[(30.0, "2", "2"), (45.0, "sqrt(2)", r"\sqrt{2}"), (60.0, "2*sqrt(3)/3", r"\frac{2\sqrt{3}}{3}")]);
    qs(t!(r"The acute angle $\theta$ is such that $\sin\theta=${fr(a, h)}$."), vec![
        p_(r"Find the exact value of $\cosec\theta$.", num(frs(h, a)), ms![t!("B1 $${fr(h, a)}$")]),
        p_(r"Find the exact value of $\sec\theta$.", num(frs(h, b)), ms![t!(r"M1 $\cos\theta=${fr(b, h)}$"), t!("A1 $${fr(h, b)}$")]),
        p_(r"Find the exact value of $\cot\theta$.", num(frs(b, a)), ms![t!("B1 $${fr(b, a)}$")]),
        p_(t!(r"Find the value of $\${g} ${x}°$, to 3 significant figures."), num(v).sf(3.0), ms![t!(r"B1 $\frac{1}{${under} ${x}°}=${sf(v, 3.0)}$")]),
        p_(t!(r"Write down the exact value of $\cosec ${y.0}°$."), num(y.1).show(y.2), ms![t!("B1 $${y.2}$")])], eq(a * a + b * b, h * h) && eq(val(y.1), 1.0 / dsin(y.0)))
}
fn sec_graph(r: &mut Rng) -> Q {
    let [a, b] = [r.nz(-5.0, 6.0), r.int(2.0, 5.0)]; let s = r.bool(); let (f, asy, tp) = if s { (r"\sec", vals![90.0, 270.0], [360.0, 180.0]) } else { (r"\cosec", vals![180.0], [90.0, 270.0]) }; let rg = |lo: f64, hi: f64| t!(r"$y\le ${lo}$ or $y\ge ${hi}$");
    qs(t!("The curve $C$ has equation $y=${a}+${b}${f} x$."), vec![
        p_(t!("Write down the values of $x$, for $0<x<360°$, at which $C$ has a vertical asymptote."), set(asy).unit("°"), ms![if s { r"B1 Where $\cos x=0$: $90°$ and $270°$" } else { r"B1 Where $\sin x=0$: $180°$" }]),
        p_(t!("Find the $y$-coordinates of the turning points of $C$."), set(vals![a + b, a - b]).pre("y="), ms![t!(r"M1 Uses $${f} x=\pm 1$"), t!("A1 $${a + b}$ and $${a - b}$")]),
        p_("State the range.", mcq(r, rg(a - b, a + b), vec![t!(r"$${a - b}\le y\le ${a + b}$"), rg(-b, b), r"$y\in\mathbb{R}$".to_string()]), ms![t!("B1 ${rg(a - b, a + b)}")])], { let g = |x: f64| a + b / if s { dcos(x) } else { dsin(x) }; eq(g(tp[0]), a + b) && eq(g(tp[1]) + 50.0, a - b + 50.0) })
}
fn sec_eq(r: &mut Rng) -> Q {
    let i = r.below(3); let f = ["sec", "cosec", "cot"][i]; let k = r.int(11.0, 45.0) / 10.0 * r.pick(&[1.0, -1.0]); let s = sorted(&match i { 0 => { let x = (1.0 / k).acos() * DEG; [x, 360.0 - x] } 1 => { let x = (1.0f64 / k).asin() * DEG; [(x + 360.0) % 360.0, 180.0 - x] } _ => { let x = ((1.0f64 / k).atan() * DEG + 180.0) % 180.0; [x, x + 180.0] } }); let under = [r"\cos", r"\sin", r"\tan"][i];
    let (e, a, w) = r.pick(&[(r"\sin\theta\cot\theta", r"$\cos\theta$", [r"$\sin\theta$", r"$\tan\theta$", r"$\sec\theta$"]), (r"\tan\theta\cosec\theta", r"$\sec\theta$", [r"$\cos\theta$", r"$\sin\theta$", r"$\cot\theta$"]), (r"\cos\theta\tan\theta\cosec\theta", "$1$", [r"$\cot\theta$", r"$\sin^2\theta$", r"$\sec\theta$"]), (r"\sec\theta-\cos\theta", r"$\sin\theta\tan\theta$", [r"$\cos\theta\cot\theta$", r"$\sin^2\theta$", r"$1$"])]);
    qs("This question is about the reciprocal trigonometric functions.", vec![
        p_(t!(r"Solve $\${f} x=${k}$ for $0\le x<360°$, giving your answers to 1 decimal place."), set(vals_of(&s)).dp(1.0).unit("°"), ms![t!(r"M1 $${under} x=\frac{1}{${k}}$"), t!("A1 One correct value"), t!("A1 $${dp(s[0], 1.0)}°$ and $${dp(s[1], 1.0)}°$")]),
        p_(t!("Simplify $${e}$."), mcq(r, a, ms_of(&w)), ms![r"M1 Writes each function in terms of $\sin\theta$ and $\cos\theta$", t!("A1 ${a}")])], s.iter().all(|&x| { let c = match i { 0 => dcos(x), 1 => dsin(x), _ => dtan(x) }; eq(1.0 / c + 9.0, k + 9.0) && (0.0..360.0).contains(&x) }))
}
fn add_ex(r: &mut Rng) -> Q {
    let (f, x, s, l, e) = r.pick(&[("sin", 75.0, "(sqrt(6)+sqrt(2))/4", r"\frac{\sqrt{6}+\sqrt{2}}{4}", r"\sin(45°+30°)"), ("cos", 75.0, "(sqrt(6)-sqrt(2))/4", r"\frac{\sqrt{6}-\sqrt{2}}{4}", r"\cos(45°+30°)"), ("sin", 15.0, "(sqrt(6)-sqrt(2))/4", r"\frac{\sqrt{6}-\sqrt{2}}{4}", r"\sin(45°-30°)"), ("cos", 15.0, "(sqrt(6)+sqrt(2))/4", r"\frac{\sqrt{6}+\sqrt{2}}{4}", r"\cos(45°-30°)"), ("tan", 75.0, "2+sqrt(3)", r"2+\sqrt{3}", r"\tan(45°+30°)"), ("tan", 15.0, "2-sqrt(3)", r"2-\sqrt{3}", r"\tan(45°-30°)"), ("sin", 105.0, "(sqrt(6)+sqrt(2))/4", r"\frac{\sqrt{6}+\sqrt{2}}{4}", r"\sin(60°+45°)"), ("cos", 105.0, "(sqrt(2)-sqrt(6))/4", r"\frac{\sqrt{2}-\sqrt{6}}{4}", r"\cos(60°+45°)")]);
    let [a, b] = r.until(|r| [r.int(12.0, 70.0), r.int(12.0, 70.0)], |&[a, b]| [30.0, 45.0, 60.0].contains(&(a + b))); let (g, u) = if r.bool() { (t!(r"\sin ${a}°\cos ${b}°+\cos ${a}°\sin ${b}°"), "sin") } else { (t!(r"\cos ${a}°\cos ${b}°-\sin ${a}°\sin ${b}°"), "cos") }; let (s2, l2) = y1pure::exact_trig(u, a + b); let v = match f { "sin" => dsin(x), "cos" => dcos(x), _ => dtan(x) };
    qs("Do not use a calculator for this question.", vec![
        p_(t!(r"Find the exact value of $\${f} ${x}°$."), num(s).show(l), ms![t!("M1 Writes it as $${e}$"), "M1 Uses the addition formula with exact values", t!("A1 $${l}$")]),
        p_(t!("Find the exact value of $${g}$."), num(&s2).show(&l2), ms![t!(r"M1 Recognises $\${u}(${a}°+${b}°)=\${u} ${a + b}°$"), t!("A1 $${l2}$")])], eq(val(s), v) && eq(val(&s2), if u == "sin" { dsin(a) * dcos(b) + dcos(a) * dsin(b) } else { dcos(a) * dcos(b) - dsin(a) * dsin(b) }))
}
fn dbl_val(r: &mut Rng) -> Q {
    let (a, b, h) = r.pick(&[(3.0, 4.0, 5.0), (4.0, 3.0, 5.0), (5.0, 12.0, 13.0), (12.0, 5.0, 13.0), (8.0, 15.0, 17.0), (7.0, 24.0, 25.0)]); let o = r.bool(); let c = if o { -b } else { b };
    qs(t!(r#"The angle $x$ is ${if o { "obtuse" } else { "acute" }} and $\sin x=${fr(a, h)}$. Find the exact value of:"#), vec![
        p_(r"$\cos 2x$", num(frs(h * h - 2.0 * a * a, h * h)), ms![r"M1 Uses $\cos 2x=1-2\sin^2x$", t!("A1 $${fr(h * h - 2.0 * a * a, h * h)}$")]),
        p_(r"$\sin 2x$", num(frs(2.0 * a * c, h * h)), ms![t!(r"B1 $\cos x=${fr(c, h)}$"), r"M1 Uses $\sin 2x=2\sin x\cos x$", t!("A1 $${fr(2.0 * a * c, h * h)}$")]).traps(traps![(frs(2.0 * a, h), "Use sin 2x = 2 sin x cos x: it is not the same as 2 sin x.")]),
        p_(r"$\tan 2x$", num(frs(2.0 * a * c, h * h - 2.0 * a * a)), ms![t!("B1 $${fr(2.0 * a * c, h * h - 2.0 * a * a)}$")])], { let x = a.atan2(c); eq((2.0 * x).sin(), 2.0 * a * c / h / h) && eq((2.0 * x).cos(), 1.0 - 2.0 * a * a / h / h) })
}
fn trg_mod(r: &mut Rng) -> Q {
    let (a, b, k) = r.until(|r| (r.int(5.0, 12.0), r.int(4.0, 9.0) / 2.0, r.int(10.0, 30.0) / 2.0), |&(a, b, k)| k > a && k < a + b && (k - a) / b < 0.93); let t1 = ((k - a) / b as f64).asin() * DEG / 30.0; let t2 = 6.0 - t1;
    qs(t!(r"The depth of water in a harbour, $D$ metres, $t$ hours after midnight is modelled by $D=${a}+${b}\sin(30t)°$, $0\le t<24$."), vec![
        p_("Find the greatest depth of water.", num(a + b).unit("m"), ms![t!("B1 $${a}+${b}=${a + b}$ m")]),
        p_("Find the first time after midnight at which the depth is greatest. Give the value of $t$.", num(3.0).pre("t="), ms![r"B1 $30t=90$, so $t=3$"]),
        p_(t!("A boat needs a depth of at least ${k} m. Find the first value of $t$ at which it can enter, to 3 significant figures."), num(t1).tol(0.006).show(sf(t1, 3.0)).pre("t="), ms![t!(r"M1 $\sin(30t)°=\frac{${nm(k - a)}}{${b}}$"), t!("A1 $t=${sf(t1, 3.0)}$")]),
        p_("For how many hours can the boat stay before the depth falls too low, to 3 significant figures?", num(t2 - t1).tol(0.012).show(sf(t2 - t1, 3.0)).unit("hours"), ms![t!("M1 Uses the symmetry of the curve about $t=3$: the depth is next ${k} m when $t=${sf(t2, 3.0)}$"), t!("A1 $${sf(t2 - t1, 3.0)}$ hours")])], eq(a + b * dsin(30.0 * t1), k) && eq(a + b * dsin(30.0 * t2), k))
}
// ================================================================ 8 Parametric equations
fn prm_dom(r: &mut Rng) -> Q {
    let [a, b, c, m, n] = r.until(|r| [r.int(1.0, 3.0), r.nz(-5.0, 5.0), r.nz(-6.0, 6.0), r.int(1.0, 4.0), r.int(1.0, 5.0)], |&[_, _, _, m, n]| m != n); let e = if a == 1.0 { t!("(x-(${b}))^2+(${c})") } else { t!("((x-(${b}))/${a})^2+(${c})") }; let sh = if a == 1.0 { t!("(x${sg(-b)})^2${sg(c)}") } else { t!(r"\left(\frac{x${sg(-b)}}{${a}}\right)^2${sg(c)}") }; let top = m.max(n) * m.max(n) + c;
    qs(t!(r#"A curve has parametric equations $x=${poly_in(&[a, b], "t")}$, $y=${poly_in(&[1.0, 0.0, c], "t")}$, $-${m}\le t\le ${n}$."#), vec![
        p_("Find a Cartesian equation of the curve in the form $y=f(x)$.", expr(&e).pre("y=").show(&sh), ms![t!(r#"M1 $t=${if a == 1.0 { t!("x${sg(-b)}") } else { t!(r"\frac{x${sg(-b)}}{${a}}") }}$"#), t!("A1 $y=${sh}$")]),
        p_("State the domain of $f$ as an inequality in $x$.", ineq(t!("${b - a * m}<=x<=${a * n + b}"), "x"), ms![t!(r"B1 $${b - a * m}\le x\le ${a * n + b}$")]),
        p_("State the range of $f$ as an inequality in $y$.", ineq(t!("${c}<=y<=${top}"), "y"), ms![t!("M1 The least value is ${c}, when $t=0$"), t!(r"A1 $${c}\le y\le ${top}$")])], eq(fn_of(&e)(a * 0.7 + b) + 20.0, 0.49 + c + 20.0))
}
fn prm_sk(r: &mut Rng) -> Q {
    let [a, k, t0] = r.until(|r| [r.int(1.0, 4.0), r.int(1.0, 4.0), r.nz(-5.0, 5.0)], |&[a, k, t]| t.abs() != a && k != 0.0); let (x, y) = (move |t: f64| t * t - a * a, move |t: f64| k * t);
    qs(t!(r"A curve has parametric equations $x=t^2-${a * a}$, $y=${co(k)}t$, $t\in\mathbb{R}$."), vec![
        p_(t!("Find the coordinates of the point where $t=${t0}$."), pt(vals![x(t0), y(t0)]), ms![t!(r"B1 $(${x(t0)},\,${y(t0)})$")]),
        p_("Find the $y$-coordinates of the points where the curve crosses the $y$-axis.", set(vals![y(a), y(-a)]).pre("y="), ms![t!(r"M1 $t^2=${a * a}$, so $t=\pm ${a}$"), t!("A1 $y=${y(a)}$, $y=${y(-a)}$")]),
        p_("Find the $x$-coordinate of the point where the curve crosses the $x$-axis.", num(-a * a), ms![t!("B1 $t=0$ gives $x=-${a * a}$")]),
        p_("Which describes the curve?", mcq(r, "A parabola opening to the right, symmetrical about the $x$-axis", ms!["A parabola opening upwards, symmetrical about the $y$-axis", "A circle with its centre at the origin", "A straight line through the origin"]), ms![t!(r"B1 $x=\frac{y^2}{${k * k}}-${a * a}$: a parabola on its side").replace(r"\frac{y^2}{1}", "y^2")])], eq(x(a) + 1.0, 1.0))
}
fn prm_int(r: &mut Rng) -> Q {
    let [a, m, b, t1] = r.until(|r| [r.int(1.0, 3.0), r.nz(-3.0, 3.0), r.nz(-6.0, 6.0), r.int(-4.0, 4.0)], |&[a, m, b, t]| { let u = a * m - t; u != t && b - t * u != 0.0 }); let t2 = a * m - t1; let c = b - t1 * t2; let p = |t: f64| (a * t, t * t + b); let (lo, hi) = (t1.min(t2), t1.max(t2)); let d2 = pw(p(hi).0 - p(lo).0, 2.0) + pw(p(hi).1 - p(lo).1, 2.0); let [s, w] = surd(d2);
    qs(t!(r"The curve $C$ has parametric equations $x=${co(a)}t$, $y=t^2${sg(b)}$. The line $y=${poly(&[m, c])}$ meets $C$ at the points $A$ and $B$."), vec![
        p_("Find the values of $t$ at $A$ and $B$.", set(vals![t1, t2]).pre("t="), ms![t!(r"M1 $t^2${sg(b)}=${co(m * a)}t${sg(c)}$"), t!("A1 $t=${lo}$, $t=${hi}$")]),
        p_("Find the coordinates of the point with the larger value of $t$.", pt(vals![p(hi).0, p(hi).1]), ms![t!(r"B1 $(${p(hi).0},\,${p(hi).1})$")]),
        p_("Find the exact length of $AB$.", num(format!("{}*sqrt({})", js(s), js(w))).show(surdTex(d2)), ms![t!(r"M1 Uses $(${p(lo).0},\,${p(lo).1})$ and $(${p(hi).0},\,${p(hi).1})$"), t!("A1 $${surdTex(d2)}$")])], [t1, t2].iter().all(|&t| eq(p(t).1 + 99.0, m * p(t).0 + c + 99.0)) && eq(s * w.sqrt(), d2.sqrt()))
}
// ================================================================ 9, 10, 11 Calculus and numerical methods
fn df9_sin(r: &mut Rng) -> Q {
    let [a, b, c, d] = [r.int(2.0, 6.0), r.int(2.0, 5.0), r.nz(-5.0, 5.0), r.int(2.0, 6.0)]; let y = t!("${a}sin(${b}x)+(${c})cos(${d}x)"); let e = t!("${a * b}cos(${b}x)-(${c * d})sin(${d}x)"); let sh = t!(r"${a * b}\cos ${b}x${sg(-c * d)}\sin ${d}x"); let at = a * b * if b % 2.0 == 0.0 { 1.0 } else { -1.0 };
    qs(t!(r"$y=${a}\sin ${b}x${sc(c)}\cos ${d}x$, where $x$ is in radians."), vec![
        p_(r"Find $\frac{dy}{dx}$.", expr(&e).pre(r"\frac{dy}{dx}=").show(&sh), ms![t!(r"B1 $${a * b}\cos ${b}x$"), t!(r"B1 $${-c * d}\sin ${d}x$")]).traps(traps![(t!("${a}cos(${b}x)-(${c})sin(${d}x)"), "Multiply by the number in front of x inside each function.")]),
        p_(r"Find the gradient of the curve at the point where $x=\pi$.", num(at), ms![t!(r"M1 $${a * b}\cos ${b}\pi${sg(-c * d)}\sin ${d}\pi$"), t!("A1 $${at}$")])], eq(deriv(&*fn_of(&y), 0.9) + 60.0, fn_of(&e)(0.9) + 60.0) && eq(deriv(&*fn_of(&y), PI) + 60.0, at + 60.0))
}
fn df9_trig(r: &mut Rng) -> Q {
    let k = r.int(2.0, 6.0); let a = r.int(2.0, 5.0); let ks = js(k); let n = js(a * k);
    let (q, y, d, l) = match r.below(6) { 0 => (t!(r"${a}\tan ${k}x"), t!("${a}tan(${k}x)"), t!("${n}/cos(${k}x)^2"), t!(r"${n}\sec^2${k}x")), 1 => (t!(r"${a}\sec ${k}x"), t!("${a}/cos(${k}x)"), t!("${n}sin(${k}x)/cos(${k}x)^2"), t!(r"${n}\sec ${k}x\tan ${k}x")), 2 => (t!(r"${a}\cosec ${k}x"), t!("${a}/sin(${k}x)"), t!("-${n}cos(${k}x)/sin(${k}x)^2"), t!(r"-${n}\cosec ${k}x\cot ${k}x")), 3 => (t!(r"${a}\cot ${k}x"), t!("${a}/tan(${k}x)"), t!("-${n}/sin(${k}x)^2"), t!(r"-${n}\cosec^2${k}x")), 4 => (t!(r"x\tan ${k}x"), t!("x*tan(${k}x)"), t!("tan(${k}x)+${k}x/cos(${k}x)^2"), t!(r"\tan ${k}x+${k}x\sec^2${k}x")), _ => (t!(r"\tan^2${k}x"), t!("tan(${k}x)^2"), t!("2*${k}*tan(${k}x)/cos(${k}x)^2"), t!(r"${2.0 * k}\tan ${k}x\sec^2${k}x")) }; let _ = ks;
    one(t!(r"Given that $y=${q}$, find $\frac{dy}{dx}$."), expr(&d).pre(r"\frac{dy}{dx}=").show(&l), ms!["M1 Correct form for the derivative of the trigonometric function", t!("M1 Multiplies by ${k}, from the chain rule"), t!("A1 $${l}$")], { let x = 0.37 / k; eq(deriv_h(&*fn_of(&y), x, 1e-5), fn_of(&d)(x)) }).ask("You can type sec, cosec and cot, for example 3sec(2x)tan(2x).")
}
fn num_root(r: &mut Rng) -> Q {
    let (k, i) = (r.int(3.0, 9.0), r.below(3)); let (f, l): (fn(f64, f64) -> f64, String) = match i { 0 => (|x, k| x.ln() + x - k, t!(r"\ln x+x-${k}")), 1 => (|x, k| x * x * x - x - k * 2.0, t!("x^3-x-${2.0 * k}")), _ => (|x, k| (x / 2.0).exp() - x - k, t!(r"e^{\frac{x}{2}}-x-${k}")) };
    let Some(n) = (1..9).map(|n| n as f64).find(|&n| f(n, k) < 0.0 && f(n + 1.0, k) > 0.0) else { return Q::retry() }; let al = bisect(|x| f(x, k), n, n + 1.0); let (u, v) = (f(n, k), f(n + 1.0, k)); if (al * 10.0 - rnd(al * 10.0)).abs() > 0.4 { return Q::retry(); } let g = rnd(al * 10.0) / 10.0; if u.abs() < 0.05 || v.abs() < 0.05 { return Q::retry(); }
    qs(t!("$f(x)=${l}$, $x>0$"), vec![
        p_(t!("Find $f(${n})$ and $f(${n + 1.0})$, each to 3 significant figures. Enter $(f(${n}), f(${n + 1.0}))$."), pt(vals![u, v]).sf(3.0), ms![t!("B1 $f(${n})=${sf(u, 3.0)}$"), t!("B1 $f(${n + 1.0})=${sf(v, 3.0)}$")]),
        p_("What does this show?", mcq(r, t!("There is a root between ${n} and ${n + 1.0}, because $f$ is continuous and changes sign"), vec![t!("There is no root between ${n} and ${n + 1.0}"), t!("There is exactly one root of $f(x)=0$, for all $x$"), t!("There is a stationary point between ${n} and ${n + 1.0}")]), ms!["B1 Change of sign, and $f(x)$ is continuous on the interval, so there is a root in it"]),
        p_(t!(r"By testing values at the ends of a suitable interval, find the root $\alpha$ to 1 decimal place."), num(g).pre(r"\alpha="), ms![t!("M1 Evaluates $f(${nm(g - 0.05)})=${sf(f(g - 0.05, k), 2.0)}$ and $f(${nm(g + 0.05)})=${sf(f(g + 0.05, k), 2.0)}$"), t!(r"A1 Change of sign, so $\alpha=${nm(g)}$ to 1 decimal place")])], f(g - 0.05, k) * f(g + 0.05, k) < 0.0)
}
fn num_mod(r: &mut Rng) -> Q {
    let (a, k, b) = (10.0 * r.int(4.0, 9.0), r.pick(&[0.2, 0.25, 0.3, 0.4]), r.int(5.0, 9.0)); let f = move |t: f64| a * (1.0 - (-k * t).exp()) - b * t; let g = move |t: f64| a * k * (-k * t).exp() - b; if g(0.0) < 1.0 { return Q::retry(); } let top = (a * k / b).ln() / k; let rt = bisect(f, top + 0.01, 40.0); let n = rt.floor(); let x1 = n + 1.0; let x2 = x1 - f(x1) / g(x1); let x3 = x2 - f(x2) / g(x2); if rt - n < 0.06 || x1 - rt < 0.1 { return Q::retry(); }
    qs(t!(r"The height, $h$ metres, of a firework $t$ seconds after it is launched is modelled by $h=${a}(1-e^{-${k}t})-${b}t$, $t\ge 0$."), vec![
        p_(r"Find $\frac{dh}{dt}$.", expr(t!("${nm(a * k)}e^(-${k}t)-${b}")).vars(&["t"]).pre(r"\frac{dh}{dt}=").show(t!("${nm(a * k)}e^{-${k}t}-${b}")), ms![t!("B1 $${nm(a * k)}e^{-${k}t}-${b}$")]),
        p_("Find the time at which the firework is at its greatest height, to 3 significant figures.", num(top).sf(3.0).unit("s"), ms![t!(r"M1 $e^{-${k}t}=\frac{${b}}{${nm(a * k)}}$"), t!("A1 $t=${sf(top, 3.0)}$")]),
        p_(t!(r"The firework lands at time $T$. Taking $t_1=${x1}$ as a first approximation to $T$, use the Newton–Raphson method once to find $t_2$, to 4 significant figures."), num(x2).tol(x2 * 0.0003).show(sf(x2, 4.0)).pre("t_2="), ms![t!(r"M1 $${x1}-\frac{${sf(f(x1), 4.0)}}{${sf(g(x1), 4.0)}}$"), t!("A1 $${sf(x2, 4.0)}$")]),
        p_("Why would the method fail if the first approximation were the time of greatest height?", written(), ms![r"B1 There $\frac{dh}{dt}=0$, so the formula would divide by zero (the tangent is horizontal and never meets the $t$-axis)"])], f(rt).abs() < 1e-6 && g(top).abs() < 1e-9).keep((x3 - rt).abs() < 0.01)
}
fn int_std(r: &mut Rng) -> Q {
    let [a, b, c] = [r.int(2.0, 7.0), r.nz(-6.0, 6.0), r.nz(-5.0, 5.0)]; let s = r.bool(); let e = if s { t!("${a}e^x+(${b})ln(x)-(${c})cos(x)") } else { t!("${a}e^x+(${b})ln(x)+(${c})sin(x)") }; let sh = t!(r#"${a}e^x${sc(b)}\ln x${sc(if s { -c } else { c })}\${if s { "cos" } else { "sin" }} x"#); let f = move |x: f64| a * x.exp() + b / x + c * if s { x.sin() } else { x.cos() };
    let (u, v, w) = r.pick(&[(r"\sec^2x", r"$\tan x+c$", [r"$2\sec x+c$", r"$\cot x+c$", r"$\frac{1}{3}\sec^3x+c$"]), (r"\sec x\tan x", r"$\sec x+c$", [r"$\tan x+c$", r"$\sec^2x+c$", r"$-\cosec x+c$"]), (r"\cosec^2x", r"$-\cot x+c$", [r"$\cot x+c$", r"$-\tan x+c$", r"$2\cosec x+c$"]), (r"\cosec x\cot x", r"$-\cosec x+c$", [r"$\cosec x+c$", r"$\sec x+c$", r"$-\cot x+c$"])]);
    qs("Integrate these standard functions.", vec![
        p_(t!(r#"Find $\int\left(${a}e^x${if b < 0.0 { "-" } else { "+" }}\frac{${b.abs()}}{x}${sc(c)}\${if s { "sin" } else { "cos" }} x\right)dx$, $x>0$."#), expr(&e).plus_c().show(&sh), ms!["M1 At least two terms of the correct form", "A1 Two terms correct", t!("A1 $${sh}+c$")]),
        p_(t!(r"Which is $\int ${u}\,dx$?"), mcq(r, v, ms_of(&w)), ms![t!("B1 ${v}")])], eq(deriv(&*fn_of(&e), 1.2) + 60.0, f(1.2) + 60.0))
}
fn int_lin(r: &mut Rng) -> Q {
    let [a, b, n, k, m] = r.until(|r| [r.int(2.0, 5.0), r.int(1.0, 7.0), r.int(3.0, 7.0), r.int(2.0, 6.0), r.int(2.0, 6.0)], |&[a, b, _, _, _]| gcd(a, b) == 1.0); let l = poly(&[a, b]); let (e1, e2, e3) = (t!("(${l})^${n + 1.0}/${a * (n + 1.0)}"), t!("(1/${a})*ln(${l})"), t!("-cos(${k}x+${b})/${k}"));
    let up = m; let d = (a * up + b) / b;
    qs("Integrate each function.", vec![
        p_(t!(r"Find $\int(${l})^${n}\,dx$."), expr(&e1).plus_c().show(t!(r"\frac{1}{${a * (n + 1.0)}}(${l})^${n + 1.0}")), ms!["M1 Raises the power by one", t!(r"A1 $\frac{1}{${a * (n + 1.0)}}(${l})^${n + 1.0}+c$")]).traps(traps![(t!("(${l})^${n + 1.0}/${n + 1.0}"), "Divide by the coefficient of x as well.")]),
        p_(t!(r"Find $\int\sin(${k}x+${b})\,dx$."), expr(&e3).plus_c().show(t!(r"-\frac{1}{${k}}\cos(${k}x+${b})")), ms![t!(r"M1 Gives a multiple of $\cos(${k}x+${b})$"), t!(r"A1 $-\frac{1}{${k}}\cos(${k}x+${b})+c$")]),
        p_(t!(r"Find the exact value of $\int_0^{${up}}\frac{1}{${l}}\,dx$."), num(t!("ln(${frs(a * up + b, b)})/${a}")).show(t!(r#"\frac{1}{${a}}\ln ${if is_int(d) { js(d) } else { t!(r"\left(${fr(a * up + b, b)}\right)") }}"#)), ms![t!(r"M1 $\left[\frac{1}{${a}}\ln(${l})\right]_0^{${up}}$"), t!(r#"A1 $\frac{1}{${a}}\ln ${if is_int(d) { js(d) } else { t!(r"\left(${fr(a * up + b, b)}\right)") }}$"#)])], eq(deriv(&*fn_of(&e1), 0.6), pw(a * 0.6 + b, n)) && eq(deriv(&*fn_of(&e3), 0.6) + 2.0, (k * 0.6 + b).sin() + 2.0) && eq(integrate(|x| 1.0 / (a * x + b), 0.0, up), d.ln() / a) && eq(deriv(&*fn_of(&e2), 0.6), 1.0 / (a * 0.6 + b)))
}
// ================================================================ 12 Vectors in 3D
fn ve3_unit(r: &mut Rng) -> Q {
    let t = r.pick(&[[1.0, 2.0, 2.0], [2.0, 3.0, 6.0], [1.0, 4.0, 8.0], [4.0, 4.0, 7.0], [2.0, 6.0, 9.0], [6.0, 6.0, 7.0], [2.0, 5.0, 14.0]]); let h = hyp(&t); let v: Vec<f64> = r.shuffle(t.to_vec()).into_iter().map(|x| x * r.pick(&[1.0, -1.0])).collect(); let i = r.below(3); let th = (v[i] / h).acos() * DEG; let m = r.int(2.0, 4.0);
    qs(t!(r"The vector $\mathbf{a}=${ijk(&v)}$."), vec![
        p_(r"Find $|\mathbf{a}|$.", num(h), ms![t!(r"M1 $\sqrt{${t[0] * t[0]}+${t[1] * t[1]}+${t[2] * t[2]}}$"), t!("A1 ${h}")]),
        p_(t!(r"Find the vector of magnitude ${m * h} in the direction of $\mathbf{a}$."), vec_(&[m * v[0], m * v[1], m * v[2]]), ms![t!(r"M1 Multiplies the unit vector $\frac{1}{${h}}(${ijk(&v)})$ by ${m * h}"), t!("A1 $${ijk(&[m * v[0], m * v[1], m * v[2]])}$")]),
        p_(t!(r#"Find the angle that $\mathbf{a}$ makes with the positive $${["x", "y", "z"][i]}$-axis, to 1 decimal place."#), num(th).dp(1.0).unit("°"), ms![t!(r"M1 $\cos\theta=\frac{${v[i]}}{${h}}$"), t!("A1 $${dp(th, 1.0)}°$")])], eq(hyp(&v), h))
}
fn ve3_mech(r: &mut Rng) -> Q {
    let (m, a) = r.until(|r| (r.pick(&[2.0, 4.0, 5.0]), [r.nz(-4.0, 4.0), r.nz(-4.0, 4.0), r.nz(-4.0, 4.0)]), |_| true); let f: Vec<f64> = (0..3).map(|_| r.nz(-9.0, 9.0)).collect(); let g: Vec<f64> = (0..3).map(|i| m * a[i] - f[i]).collect(); if g.iter().any(|x| *x == 0.0) { return Q::retry(); } let t = r.int(2.0, 6.0); let d2 = dot(&a, &a); let res: Vec<f64> = a.iter().map(|x| m * x).collect();
    qs(t!(r"A particle of mass ${m} kg is acted on by two forces, $\mathbf{F}_1=(${ijk(&f)})$ N and $\mathbf{F}_2=(${ijk(&g)})$ N. It starts from rest."), vec![
        p_("Find the resultant force.", vec_(&res).unit("N"), ms![t!("B1 $(${ijk(&res)})$ N")]),
        p_("Find the acceleration of the particle, as a vector.", vec_(&a).unit("m s⁻²"), ms![t!(r"M1 $\mathbf{F}=m\mathbf{a}$"), t!("A1 $(${ijk(&a)})$ m s⁻²")]),
        p_(t!("Find the speed of the particle after ${t} seconds, to 3 significant figures."), num(t * d2.sqrt()).sf(3.0).unit("m s⁻¹"), ms![t!(r"M1 $|\mathbf{a}|=\sqrt{${d2}}$, and speed $=${t}\times|\mathbf{a}|$"), t!("A1 $${sf(t * d2.sqrt(), 3.0)}$ m s⁻¹")])], eq(hyp(&res) / m, hyp(&a)))
}

pub const LIST: &[T] = &[
    T("afr-mul", 1, 'c', afr_mul), T("afr-add", 1, 'c', afr_add), T("afr-div", 1, 'c', afr_div), T("mod-graph", 1, 'e', mod_graph), T("fun-map", 1, 'c', fun_map), T("mod-sk", 2, 'e', mod_sk), T("mod-k", 2, 'e', mod_k), T("seq-nth", 1, 'c', seq_nth), T("geo-nth", 2, 'e', geo_nth), T("geo-sum", 2, 'e', geo_sum), T("sig-geo", 2, 'c', sig_geo), T("bi2-unk", 3, 'e', bi2_unk),
    T("rad-conv", 1, 'c', rad_conv), T("rad-arc", 1, 'c', rad_arc), T("sec-val", 1, 'c', sec_val), T("sec-graph", 2, 'e', sec_graph), T("sec-eq", 1, 'c', sec_eq), T("add-ex", 1, 'c', add_ex), T("dbl-val", 2, 'c', dbl_val), T("trg-mod", 2, 'e', trg_mod), T("prm-dom", 2, 'e', prm_dom), T("prm-sk", 1, 'e', prm_sk), T("prm-int", 2, 'e', prm_int),
    T("df9-sin", 1, 'c', df9_sin), T("df9-trig", 2, 'c', df9_trig), T("num-root", 1, 'e', num_root), T("num-mod", 3, 'e', num_mod), T("int-std", 1, 'c', int_std), T("int-lin", 2, 'c', int_lin), T("ve3-unit", 1, 'c', ve3_unit), T("ve3-mech", 2, 'e', ve3_mech)];
