//! Harder and less common question types.
use super::*;

// ================================================================ AS
/// 2.7 proportion
fn gra_prop(r: &mut Rng) -> Q {
    let inv = r.bool();
    let a = r.int(2.0, 5.0);
    let b = r.until(|r| r.int(2.0, 9.0), |&b| b != a);
    let k = if inv { a * a * r.int(2.0, 9.0) } else { r.int(2.0, 7.0) };
    let f = |x: f64| if inv { k / (x * x) } else { k * x * x };
    Q { q: t!(r#"The variable $y$ is ${if inv { "inversely" } else { "directly" }} proportional to the square of $x$. When $x=${a}$, $y=${f(a)}$."#), parts: vec![
            P("Find the constant of proportionality.".to_string(), num(k).pre("k="), ms![t!(r#"M1 Writes $${if inv { r"y=\frac{k}{x^2}" } else { "y=kx^2" }}$ and substitutes"#), t!(r"A1 $k=${k}$")]).traps(traps![(if inv { f(a) * a } else { f(a) / a }, "Square x before substituting.")]),
            P(t!(r"Find the value of $y$ when $x=${b}$."), num(if inv { frs(k, b * b) } else { js(k * b * b) }).pre("y="), ms![t!(r"B1 $y=${if inv { fr(k, b * b) } else { js(k * b * b) }}$")])], v: eq(if inv { f(a) * a * a } else { f(a) / a / a }, k) }
}
/// 5.1 ambiguous case
fn tri_amb(r: &mut Rng) -> Q {
    let [A0, b, a] = r.until(|r| [r.int(25.0, 50.0), r.int(8.0, 15.0), r.int(5.0, 14.0)], |&[A0, b, a]| a < b - 0.5 && a > b * dsin(A0) + 0.6);
    let B1 = (b * dsin(A0) / a).asin() * DEG;
    let B2 = 180.0 - B1;
    let C2 = 180.0 - A0 - B2;
    let c2 = a * dsin(C2) / dsin(A0);
    if C2 < 4.0 { return Q::retry(); }
    Q { q: t!(r"In triangle $ABC$, $BC=${a}$ cm, $AC=${b}$ cm and angle $BAC=${A0}°$."), parts: vec![
            P("Find the two possible sizes of angle $ABC$, to 1 decimal place.".to_string(), set(vals![B1, B2]).tol(0.15).pre(""), ms![t!(r"M1 $\frac{\sin B}{${b}}=\frac{\sin ${A0}°}{${a}}$"), t!(r"A1 $${dp(B1, 1.0)}°$"), "M1 Uses $180°-B$ for the second angle", t!(r"A1 $${dp(B2, 1.0)}°$")]),
            P("Given that angle $ABC$ is obtuse, find the length of $AB$, to 2 significant figures.".to_string(), num(c2).tol(c2 * 0.035 + 0.02).show(sf(c2, 2.0)).unit("cm"), ms![t!(r"M1 Angle $ACB=180°-${A0}°-${dp(B2, 1.0)}°=${dp(C2, 1.0)}°$"), "M1 Uses the sine rule again, or the cosine rule", t!(r"A1 $AB=${sf(c2, 2.0)}$ cm")]).traps(traps![(a * dsin(180.0 - A0 - B1) / dsin(A0), "That uses the acute angle: the question says B is obtuse.")])], v: eq(c2 * c2 + b * b - 2.0 * b * c2 * dcos(A0), a * a) && eq(a * a + c2 * c2 - 2.0 * a * c2 * dcos(B2), b * b) }
}
/// 2.3 linear interpolation
fn dat_int(r: &mut Rng) -> Q {
    let w = r.pick(&[5.0f64, 10.0, 20.0]);
    let f = r.until(|r| [r.int(4.0, 14.0), r.int(10.0, 26.0), r.int(10.0, 26.0), r.int(5.0, 15.0), r.int(2.0, 7.0)], |&f| f.iter().fold(0.0, |a: f64, &b| a + b) % 4.0 == 0.0);
    let n = f.iter().fold(0.0, |a: f64, &b| a + b);
    let cf = f.iter().enumerate().map(|(i__, &_)| { f[..i__ + 1].iter().fold(0.0, |a: f64, &b| a + b) }).collect::<Vec<_>>();
    let at = |p: f64| { let i = cf.iter().position(|&c| c >= p).unwrap() as f64;
        let lo = if i > 0.0 { cf[i as usize - 1] } else { 0.0 };
        (i, lo, i * w + (p - lo) / f[i as usize] * w, 0.8 * w / f[i as usize]) };
    let m = at(n / 2.0);
    let q = at(3.0 * n / 4.0);
    let ln = |z: (f64, f64, f64, f64), p: f64| t!(r"$${z.0 * w}+\frac{${p}-${z.1}}{${f[(z.0) as usize]}}\times ${w}$");
    if m.0 == 0.0 || q.0 == 0.0 { return Q::retry(); }
    Q { q: t!(r#"The table shows the times, $t$ minutes, that ${n} students spent on a homework.${dia::table(&[dia::row("Time", &f.iter().enumerate().map(|(i__, &_)| { let i = i__ as f64; t!(r"$${i * w}\le t<${(i + 1.0) * w}$") }).collect::<Vec<_>>()), dia::row("Frequency", &f)])}"#), parts: vec![
            P("Use linear interpolation to estimate the median time, to 3 significant figures.".to_string(), num(m.2).tol(m.3).show(sf(m.2, 3.0)).unit("minutes"), ms![t!(r"M1 The median is the ${n / 2.0}th value, in the class $${m.0 * w}\le t<${(m.0 + 1.0) * w}$"), t!(r"M1 ${ln(m, n / 2.0)}"), t!(r"A1 $${sf(m.2, 3.0)}$ minutes")]),
            P("Use linear interpolation to estimate the upper quartile, to 3 significant figures.".to_string(), num(q.2).tol(q.3).show(sf(q.2, 3.0)).unit("minutes"), ms![t!(r"M1 ${ln(q, 3.0 * n / 4.0)}"), t!(r"A1 $${sf(q.2, 3.0)}$ minutes")])], v: (|| { let F = |x: f64| { let i = 4.0f64.min((x / w).floor()); (if i != 0.0 { cf[(i - 1.0) as usize] } else { 0.0 }) + f[(i) as usize] * (x - i * w) / w }; eq_tol(F(m.2), n / 2.0, 0.000001) && eq_tol(F(q.2), 3.0 * n / 4.0, 0.000001) })() }
}
/// 2.2 interpreting regression lines and correlation
fn dat_reg(r: &mut Rng) -> Q {
    let (x, y, X, Y, u, lo, hi, a, b, up) = r.pick(&[("age", "value", "a", "v", "year of age", 1.0, 9.0, 16.4, 1.3, false), ("age", "value", "a", "v", "year of age", 2.0, 8.0, 18.1, 1.7, false), ("engine size", "fuel used", "s", "f", "litre of engine size", 1.0, 4.0, 2.1, 1.9, true), ("distance driven", "repair cost", "d", "c", "thousand miles", 10.0, 60.0, 45.0, 3.2, true)]);
    let far = hi * 3.0;
    let thing = match Y { "v" => "in thousands of pounds", "f" => "in litres per 100 km", _ => "in pounds" };
    let w = if up { "increases" } else { "decreases" };
    Q { q: t!(r#"For a sample of cars, the ${x}, $${X}$, and the ${y}, $${Y}$ ${thing}, are recorded. The values of $${X}$ lie between ${lo} and ${hi}. The regression line of $${Y}$ on $${X}$ is $${Y}=${a}${if up { "+" } else { "-" }}${b}${X}$."#), parts: vec![
            P("Which statement correctly interprets the gradient?".to_string(), mcq(r, t!(r"On average, $${Y}$ ${w} by ${b} for each extra ${u}"), ms![t!(r#"On average, $${Y}$ ${if up { "decreases" } else { "increases" }} by ${b} for each extra ${u}"#), t!(r"On average, $${X}$ ${w} by ${b} when $${Y}$ goes up by 1"), t!(r"$${Y}=${b}$ when $${X}=0$")]), ms![t!(r"B1 The gradient is the average change in $${Y}$ for each increase of 1 in $${X}$")]),
            P("What type of correlation does the line suggest?".to_string(), mcq(r, if up { "Positive" } else { "Negative" }, ms![if up { "Negative" } else { "Positive" }, "None"]), ms![t!(r#"B1 ${if up { "Positive" } else { "Negative" }}, because the gradient is ${if up { "positive" } else { "negative" }}"#)]),
            P(t!(r"How reliable would an estimate of $${Y}$ be when $${X}=${far}$?"), mcq(r, "Unreliable, because it is extrapolation", ms!["Reliable, because it is interpolation", "Reliable, because the line is a best fit", "Unreliable, because correlation does not imply causation"]), ms![t!(r"B1 Unreliable: ${far} is outside the range ${lo} to ${hi}")])], v: far > hi }
}
/// large data set
fn dat_lds(r: &mut Rng) -> Q {
    let it = r.shuffle(vec![("In the daily total rainfall column, some entries read “tr”. What does this mean?", "A trace: less than 0.05 mm of rain", vec!["The reading is missing", "Exactly 0.5 mm of rain", "Too much rain to record"], "“tr” is a trace, less than 0.05 mm"), ("In which units is daily mean total cloud recorded?", "Oktas (eighths of the sky)", vec!["Percentages", "Hours", "Hectopascals"], "Cloud cover is measured in oktas, from 0 to 8"), ("In which units is daily mean windspeed recorded?", "Knots", vec!["Metres per second", "Miles per hour", "Kilometres per hour"], "Windspeed is in knots, and also on the Beaufort scale"), ("Which of these weather stations is in the southern hemisphere?", "Perth", vec!["Jacksonville", "Beijing", "Camborne"], "Perth, in Australia, so its May to October is the cooler half of the year"), ("Which months of the year does the data set cover?", "May to October", vec!["January to December", "April to September", "November to April"], "May to October, in 1987 and 2015"), ("Which of these weather stations is the furthest north?", "Leuchars", vec!["Leeming", "Heathrow", "Camborne"], "Leuchars is in Scotland"), ("How should “tr” be treated when calculating the mean daily total rainfall?", "As 0, or a value below 0.05", vec!["As 1", "Leave those days out", "As 0.5"], "A trace is close to zero, and leaving those days out would make the mean too large")])[0..2].to_vec();
    Q { q: "These questions are about the Edexcel large data set, which contains weather data from five UK and three overseas stations.".to_string(), parts: it.iter().map(|i| P(i.0.to_string(), mcq(r, i.1, ms_of(&i.2)), ms![t!(r"B1 ${i.3}")])).collect::<Vec<_>>(), v: len(&it) == 2.0 }
}
/// 4.1 discrete uniform distribution
fn prb_uni(r: &mut Rng) -> Q {
    let n = r.pick(&[5.0f64, 6.0, 8.0, 10.0, 12.0]);
    let k = r.int(2.0, n - 1.0);
    let m = r.int(3.0, 5.0);
    Q { q: t!(r"A fair spinner has ${n} equal sections numbered 1 to ${n}. The random variable $X$ is the number it lands on."), parts: vec![
            P("What is the name of the distribution of $X$?".to_string(), mcq(r, "Discrete uniform", ms!["Binomial", "Normal", "Continuous uniform"]), ms!["B1 Discrete uniform: every value is equally likely"]),
            P(t!(r"Find $P(X\ge ${k})$."), num(frs(n - k + 1.0, n)), ms![t!(r"B1 $${fr(n - k + 1.0, n)}$")]).traps(traps![(frs(n - k, n), t!(r"Include ${k} itself."))]),
            P(t!(r"The spinner is spun ${m} times. Find the probability that it lands on ${n} every time."), num(frs(1.0, pw(n, m))), ms![t!(r"M1 $\left(${fr(1.0, n)}\right)^{${m}}$, because the spins are independent"), t!(r"A1 $${fr(1.0, pw(n, m))}$")])], v: (|| { let mut s = 0.0; { let mut i = k; while i <= n { s += 1.0 / n; i += 1.0; } } eq(s, (n - k + 1.0) / n) })() }
}
/// 6.1 units, 7.3
fn kin_conv(r: &mut Rng) -> Q {
    let [j, d] = r.until(|r| [r.int(2.0, 7.0), 5.0 * r.int(4.0, 30.0)], |&[j, d]| { let a = 25.0 * j * j / (2.0 * d); a > 1.0 && a < 8.0 });
    let u = 5.0 * j;
    let a = u * u / (2.0 * d);
    Q { q: t!(r"A car is travelling at ${18.0 * j} km h⁻¹ along a straight road when the driver brakes. It comes to rest with constant deceleration in a distance of ${d} m."), parts: vec![
            P("Write the initial speed in m s⁻¹.".to_string(), num(u).unit("m s⁻¹"), ms![t!(r"B1 $\frac{${18.0 * j}\times 1000}{3600}=${u}$")]),
            P("Find the deceleration, to 3 significant figures.".to_string(), num(a).sf(3.0).unit("m s⁻²"), ms![t!(r"M1 $0=${u}^2-2\times a\times ${d}$"), t!(r"A1 $${sf(a, 3.0)}$ m s⁻²")]).traps(traps![(pw(18.0 * j, 2.0) / (2.0 * d), "Convert the speed to m s⁻¹ first.")])], v: eq(u * 3.6, 18.0 * j) && eq(u * (u / a) - a * pw(u / a, 2.0) / 2.0, d) }
}
// ================================================================ A level pure
/// 2.6 rational expressions
fn par_simp(r: &mut Rng) -> Q {
    let [p, m, n] = r.until(|r| [r.nz(-6.0, 6.0), r.int(2.0, 4.0), r.nz(-7.0, 7.0)], |&[p, m, n]| gcd(m, n) == 1.0 && n != -m * p && n != m * p);
    Q { q: t!(r"Simplify fully $\frac{${poly(&[m, n + m * p, n * p])}}{x^2-${p * p}}$."), parts: vec![
            P("".to_string(), expr(t!(r"(${m}x${sg(n)})/(x${sg(-p)})")).lo(p.abs() + 0.6).hi(p.abs() + 4.0), ms![t!(r"M1 Factorises the numerator: $(x${sg(p)})(${m}x${sg(n)})$"), t!(r"M1 Factorises the denominator: $(x${sg(p)})(x${sg(-p)})$"), t!(r"A1 $\frac{${m}x${sg(n)}}{x${sg(-p)}}$")])], v: (|| { let x = 8.3; eq((m * x * x + (n + m * p) * x + n * p) / (x * x - p * p), (m * x + n) / (x - p)) })() }
}
/// 2.9 combined transformations, 2.7 modulus
fn fun_trans(r: &mut Rng) -> Q {
    let a = 6.0 * r.nz(-2.0, 2.0);
    let b = -r.int(2.0, 7.0);
    let k = r.int(2.0, 4.0);
    let c = r.pick(&[2.0f64, 3.0]);
    let p = r.nz(-5.0, 5.0);
    let q = r.nz(-6.0, 6.0);
    let j = r.int(1.0, 8.0);
    Q { q: t!(r"The curve $y=f(x)$ has a minimum point at $P(${a},\,${b})$. State the coordinates of the point to which $P$ is mapped on each of these curves."), parts: vec![
            P(t!(r"$y=${k}f(${c}x)$"), pt(vals![a / c, k * b]), ms![t!(r"B1 $x$: $${a}\div ${c}=${a / c}$"), t!(r"B1 $y$: $${k}\times(${b})=${k * b}$")]).traps(traps![(t!(r"(${a * c}, ${k * b})"), t!(r"f(${c}x) squashes the graph towards the y-axis: divide by ${c}."))]),
            P(t!(r"$y=${k}f(x${sg(p)})${sg(q)}$"), pt(vals![a - p, k * b + q]), ms![t!(r"B1 $x$: $${a - p}$"), t!(r"B1 $y$: $${k}\times(${b})${sg(q)}=${k * b + q}$")]).traps(if k * (b + q) != k * b + q { traps![(t!(r"(${a - p}, ${k * (b + q)})"), "Stretch first, then translate.")] } else { traps![] }),
            P(t!(r"$y=${j}-f(x)$"), pt(vals![a, j - b]), ms![t!(r"B1 $(${a},\,${j - b})$")]),
            P("$y=|f(x)|$".to_string(), pt(vals![a, -b]), ms![t!(r"B1 $(${a},\,${-b})$, because the negative part is reflected in the $x$-axis")])], v: (|| { let f = |x: f64| pw(x - a, 2.0) + b; eq(k * f(c * (a / c)), k * b) && eq(k * f(a - p + p) + q, k * b + q) && f(a).abs() == -b })() }
}
/// 4.4, 4.5 proofs of the sum formulae
fn seq_proof(r: &mut Rng) -> Q {
    let o = r.pick(&[(r"An arithmetic series has first term $a$ and common difference $d$. Prove that the sum of the first $n$ terms is $\frac{n}{2}\left(2a+(n-1)d\right)$.", vec![r"M1 Writes $S=a+(a+d)+\ldots+(a+(n-1)d)$", "M1 Writes the same sum in reverse order underneath", r"A1 Adds in pairs: each of the $n$ pairs is $2a+(n-1)d$, so $2S=n\left(2a+(n-1)d\right)$", "A1 Divides by 2 to reach the result, with no errors"]), (r"A geometric series has first term $a$ and common ratio $r$, where $r\ne 1$. Prove that the sum of the first $n$ terms is $\frac{a(1-r^n)}{1-r}$.", vec![r"M1 Writes $S=a+ar+ar^2+\ldots+ar^{n-1}$", r"M1 Multiplies by $r$: $rS=ar+ar^2+\ldots+ar^n$", "A1 Subtracts: $S-rS=a-ar^n$", "A1 Factorises and divides by $1-r$, which is not zero, to reach the result"]), (r"Prove that the sum of the first $n$ natural numbers is $\frac{1}{2}n(n+1)$.", vec![r"M1 Writes $S=1+2+\ldots+(n-1)+n$", "M1 Writes the same sum in reverse order underneath", "A1 Adds in pairs: each of the $n$ pairs is $n+1$, so $2S=n(n+1)$", "A1 Divides by 2 to reach the result, with no errors"])]);
    Q { q: o.0.to_string(), parts: vec![
            P("".to_string(), written(), ms_of(&o.1))], v: true }
}
/// 5.4 inverse functions and reciprocal functions
fn tr2_arc(r: &mut Rng) -> Q {
    let (f, s, n, d, x) = r.pick(&[("arcsin", r"\frac{1}{2}", 1.0, 6.0, 0.5), ("arccos", r"-\frac{1}{2}", 2.0, 3.0, -0.5), ("arcsin", r"-\frac{\sqrt{3}}{2}", -1.0, 3.0, -3.0f64.sqrt() / 2.0), ("arctan", "-1", -1.0, 4.0, -1.0), ("arctan", r"\sqrt{3}", 1.0, 3.0, 3.0f64.sqrt()), ("arccos", r"-\frac{1}{\sqrt{2}}", 3.0, 4.0, -std::f64::consts::FRAC_1_SQRT_2), ("arccos", r"\frac{\sqrt{3}}{2}", 1.0, 6.0, 3.0f64.sqrt() / 2.0)]);
    let k = r.int(2.0, 5.0);
    let c = r.int(1.0, 6.0);
    let g = &f[3..];
    let (t, tv, tw) = r.pick(&[(r"\sec\frac{\pi}{3}", 2.0, r"\cos\frac{\pi}{3}=\frac{1}{2}"), (r"\cosec\frac{\pi}{6}", 2.0, r"\sin\frac{\pi}{6}=\frac{1}{2}"), (r"\sec\pi", -1.0, r"\cos\pi=-1"), (r"\cot\frac{3\pi}{4}", -1.0, r"\tan\frac{3\pi}{4}=-1"), (r"\cosec\frac{3\pi}{2}", -1.0, r"\sin\frac{3\pi}{2}=-1")]);
    Q { q: "Do not use a calculator for this question.".to_string(), parts: vec![
            P(t!(r"Find the exact value, in radians, of $\${f}\left(${s}\right)$."), num(pis(n, d)).show(pit(n, d)), ms![t!(r"M1 Looks for an angle with $\${g}\theta=${s}$"), t!(r"A1 $${pit(n, d)}$, which is in the range of $\${f}$")]),
            P(t!(r"The function $f$ is defined by $f(x)=${c}+${k}\arccos x$, $-1\le x\le 1$. Find the greatest value of $f(x)$."), num(t!(r"${c}+${k}*pi")).show(t!(r"${c}+${k}\pi")), ms![t!(r"M1 The range of $\arccos x$ is from $0$ to $\pi$"), t!(r"A1 $${c}+${k}\pi$")]).traps(traps![(t!(r"${c}+${k}*pi/2"), "That is the greatest value of arcsin. The range of arccos is 0 to π.")]),
            P(t!(r"Find the exact value of $${t}$."), num(tv), ms![t!(r#"B1 $${tw}$, so the value is ${if tv < 0.0 { t!(r"$${tv}$") } else { js(tv) }}"#)])], v: eq(trig(f, x), n * PI / d) && eq(trig(g, n * PI / d), x) }
}
/// 3.4 parametric modelling
fn prm_mod(r: &mut Rng) -> Q {
    let [x0, y0, u, v, Tm] = r.until(|r| [r.int(1.0, 9.0), r.int(1.0, 9.0), r.int(1.0, 6.0), r.nz(-4.0, 8.0), r.int(3.0, 6.0)], |&[_, y0, u, v, Tm]| y0 + v * Tm > 0.0 && v.abs() != u);
    let x1 = x0 + u * Tm;
    let y1 = y0 + v * Tm;
    let sp = u.hypot(v);
    let c = y0 * u - v * x0;
    let g = gcd(gcd(u, v), c);
    Q { q: t!(r"A model boat crosses a lake in a straight line at constant velocity. Relative to fixed axes, with distances in metres, it is at $(${x0},\,${y0})$ when $t=0$ and at $(${x1},\,${y1})$ when $t=${Tm}$, where $t$ is the time in seconds."), parts: vec![
            P("Find $x$ in terms of $t$.".to_string(), expr(t!(r"${x0}+${u}*t")).vars(&["t"]).pre("x=").show(t!(r"${x0}+${co(u)}t")), ms![t!(r"M1 Horizontal velocity $\frac{${x1}-${x0}}{${Tm}}=${u}$"), t!(r"A1 $x=${x0}+${co(u)}t$")]),
            P("Find $y$ in terms of $t$.".to_string(), expr(t!(r"${y0}${sg(v)}*t")).vars(&["t"]).pre("y=").show(t!(r"${y0}${sc(v)}t")), ms![t!(r"B1 $y=${y0}${sc(v)}t$")]),
            P("Find the speed of the boat, to 3 significant figures.".to_string(), num(sp).sf(3.0).unit("m s⁻¹"), ms![t!(r"M1 $\sqrt{(${u})^2+(${v})^2}$"), t!(r"A1 $${sf(sp, 3.0)}$ m s⁻¹")]).traps(traps![(sp * Tm, t!(r"That is the distance travelled: divide by ${Tm}."))]),
            P("Find a Cartesian equation of the path of the boat.".to_string(), eqn(t!(r"${-v}*x+${u}*y=${c}")), ms![t!(r"M1 Eliminates $t$ using $t=\frac{x-${x0}}{${u}}$"), t!(r"A1 $${co(u / g)}y=${poly(&[v / g, c / g])}$")])], v: [0.0, 2.0, Tm].iter().all(|&t| eq(u * (y0 + v * t), v * (x0 + u * t) + c)) && eq((x1 - x0).hypot(y1 - y0), sp * Tm) }
}
/// 7.1 first principles for sin and cos
fn df2_first(r: &mut Rng) -> Q {
    let s = r.bool();
    Q { q: t!(r#"Given that $x$ is measured in radians, prove from first principles that the derivative of $\${if s { "sin" } else { "cos" }} x$ is $${if s { "" } else { "-" }}\${if s { "cos" } else { "sin" }} x$. You may use the results $\frac{\sin h}{h}\to 1$ and $\frac{\cos h-1}{h}\to 0$ as $h\to 0$."#), parts: vec![
            P("".to_string(), written(), ms![t!(r#"M1 Writes $\frac{\${if s { "sin" } else { "cos" }}(x+h)-\${if s { "sin" } else { "cos" }} x}{h}$"#), t!(r#"M1 Expands: $\frac{${if s { r"\sin x\cos h+\cos x\sin h-\sin x" } else { r"\cos x\cos h-\sin x\sin h-\cos x" }}}{h}$"#), t!(r#"A1 Groups as $\${if s { "sin" } else { "cos" }} x\left(\frac{\cos h-1}{h}\right)${if s { r"+\cos" } else { r"-\sin" }} x\left(\frac{\sin h}{h}\right)$"#), t!(r"A1 Takes the limit as $h\to 0$ using both results"), t!(r#"A1 States the conclusion, $${if s { "" } else { "-" }}\${if s { "cos" } else { "sin" }} x$, with correct limit notation throughout"#)])], v: eq_tol(deriv(|x: f64| if s { x.sin() } else { x.cos() }, 0.7), if s { 0.7f64.cos() } else { -0.7f64.sin() }, 0.000001) }
}
/// 7.2 derivative of a^kx
fn df2_ax(r: &mut Rng) -> Q {
    let a = r.pick(&[2.0f64, 3.0, 5.0, 6.0, 7.0]);
    let k = r.int(2.0, 5.0);
    Q { q: t!(r"A curve has equation $y=${a}^{${k}x}$."), parts: vec![
            P(r"Find $\frac{dy}{dx}$.".to_string(), expr(t!(r"${k}*ln(${a})*${a}^(${k}x)")).lo(0.1).hi(0.9).show(t!(r"${k}(\ln ${a})${a}^{${k}x}")), ms![t!(r"M1 Uses the result that $a^{kx}$ differentiates to $ka^{kx}\ln a$"), t!(r"A1 $${k}(\ln ${a})${a}^{${k}x}$")]).traps(traps![(t!(r"${k}*${a}^(${k}x)"), t!(r"That only works for e: multiply by ln ${a}.")), (t!(r"ln(${a})*${a}^(${k}x)"), t!(r"Multiply by ${k}, from the chain rule."))]),
            P("Find the exact gradient of the curve where it crosses the $y$-axis.".to_string(), num(t!(r"${k}*ln(${a})")).show(t!(r"${k}\ln ${a}")), ms![t!(r"B1 At $x=0$ the gradient is $${k}\ln ${a}$")])], v: eq_tol(deriv(|x: f64| pw(a, k * x), 0.0), k * a.ln(), 0.000001) }
}
/// 8.4 limit of a sum
fn in2_sum(r: &mut Rng) -> Q {
    let m = r.int(1.0, 2.0);
    let n = r.int(m + 1.0, 4.0);
    let j = r.int(1.0, 4.0);
    let (f, lo, hi, a, w, F) = r.pick(&[(t!(r"${3.0 * j}\sqrt{x}"), m * m, n * n, js(2.0 * j * (pw(n, 3.0) - pw(m, 3.0))), t!(r"${2.0 * j}x^{\frac{3}{2}}"), fx(move |x: f64| 3.0 * j * x.sqrt())), (t!(r"\frac{${j + 1.0}}{x}"), m, n, t!(r"${j + 1.0}*ln(${frs(n, m)})"), t!(r"${j + 1.0}\ln x"), fx(move |x: f64| (j + 1.0) / x)), (t!(r"\frac{${j}}{\sqrt{x}}"), m * m, n * n, js(2.0 * j * (n - m)), t!(r"${2.0 * j}\sqrt{x}"), fx(move |x: f64| j / x.sqrt()))]);
    let sh = if a.contains("ln") { t!(r#"${j + 1.0}\ln ${if n % m != 0.0 { t!(r"\left(${fr(n, m)}\right)") } else { js(n / m) }}"#) } else { a.clone() };
    Q { q: t!(r"Find the exact value of $\lim_{δx\to 0}\sum_{x=${lo}}^{${hi}}${f}\,δx$."), parts: vec![
            P("".to_string(), num(&a).show(&sh), ms![t!(r"B1 Recognises the limit of the sum as $\int_{${lo}}^{${hi}}${f}\,dx$"), t!(r"M1 Integrates to $${w}$"), t!(r"A1 $${sh}$")])], v: eq(integrate(&*F, lo, hi), val(&a)) }
}
/// 8.3 area between two curves
fn in2_btw(r: &mut Rng) -> Q {
    let [p, q, b, e] = r.until(|r| [r.int(-2.0, 1.0), r.int(1.0, 4.0), r.int(-2.0, 3.0), r.int(-2.0, 4.0)], |&[p, q, _, _]| q - p >= 2.0);
    let d = b - 2.0 * (p + q);
    let c = e - 2.0 * p * q;
    let f = |x: f64| -x * x + b * x + c;
    let g = |x: f64| x * x + d * x + e;
    let mid = (p + q) / 2.0;
    let ys = [f(p), f(q), f(mid), g(mid), 0.0, f(b / 2.0), g(-d / 2.0)];
    Q { q: t!(r#"The curves $y=${poly(&[-1.0, b, c])}$ and $y=${poly(&[1.0, d, e])}$ intersect at two points. The finite region $R$ lies between the curves.${dia::curve(&[&f, &g], Curve::new([p.min(0.0) - 1.0, q.max(0.0) + 1.0], [fmin(&ys) - 1.0, fmax(&ys) + 1.5]).label("R", mid, (f(mid) + g(mid)) / 2.0).shade(&f, &g, p, q))}"#), parts: vec![
            P("Find the $x$-coordinates of the points of intersection.".to_string(), set(vals![p, q]), ms![t!(r"M1 Sets the two expressions equal: $${poly(&[2.0, d - b, e - c])}=0$"), t!(r"A1 $x=${p}$ and $x=${q}$")]),
            P("Find the exact area of $R$.".to_string(), num(frs(pw(q - p, 3.0), 3.0)), ms![t!(r"M1 Integrates (upper curve $-$ lower curve) between $${p}$ and $${q}$"), t!(r"A1 $\int_{${p}}^{${q}}\left(${poly(&[-2.0, b - d, c - e])}\right)dx$"), "M1 Integrates and substitutes both limits", t!(r"A1 $${fr(pw(q - p, 3.0), 3.0)}$")])], v: eq(f(p), g(p)) && eq(f(q), g(q)) && eq(integrate(|x: f64| f(x) - g(x), p, q), pw(q - p, 3.0) / 3.0) }
}
/// 9.1, 9.3 when the methods fail
fn num_fail(r: &mut Rng) -> Q {
    let a = r.int(2.0, 7.0);
    let b = r.int(1.0, 3.0);
    let c = r.int(1.0, 9.0);
    let k = r.int(1.0, 5.0);
    Q { q: "".to_string(), parts: vec![
            P(t!(r"$f(x)=\frac{${k}}{x-${a}}$. A student finds that $f(${a - 1.0})<0$ and $f(${a + 1.0})>0$, and concludes that $f(x)=0$ has a root between ${a - 1.0} and ${a + 1.0}. Why is the student wrong?"), mcq(r, t!(r"$f$ is not continuous between ${a - 1.0} and ${a + 1.0}: there is an asymptote at $x=${a}$"), ms!["The interval contains two roots", "A change of sign never shows that there is a root", t!(r"The root is at exactly $x=${a}$")]), ms![t!(r"B1 The sign changes across the asymptote $x=${a}$, not at a root")]),
            P(t!(r"The Newton–Raphson method is applied to $g(x)=x^3-${3.0 * b * b}x${sg(-c)}$. Find the positive starting value $x_1$ for which the method fails at the first step."), num(b).pre("x_1="), ms![t!(r"M1 The method fails when $g'(x_1)=0$: $3x^2-${3.0 * b * b}=0$"), t!(r"A1 $x_1=${b}$")])], v: deriv(|x: f64| pw(x, 3.0) - 3.0 * b * b * x - c, b).abs() < 0.000001 }
}
// ================================================================ A level applied
/// 4.2 simultaneous equations
fn nor_two(r: &mut Rng) -> Q {
    let mu0 = r.int(30.0, 90.0);
    let s0 = r.int(4.0, 12.0);
    let [p1, p2] = r.pick(&[[0.1f64, 0.05], [0.2, 0.1], [0.05, 0.15], [0.15, 0.2], [0.1, 0.25]]);
    let z1 = invPhi(p1);
    let z2 = invPhi(1.0 - p2);
    let a = round(mu0 + z1 * s0, 0.0);
    let b = round(mu0 + z2 * s0, 0.0);
    let s = (b - a) / (z2 - z1);
    let mu = a - z1 * s;
    let c = rnd(mu + s / 2.0);
    let pc = normCdf(c, mu, s);
    Q { q: t!(r"The times, $T$ minutes, taken by runners to finish a race are normally distributed with mean $\mu$ and standard deviation $\sigma$. ${nm(p1 * 100.0)}% of runners take less than ${a} minutes and ${nm(p2 * 100.0)}% take more than ${b} minutes."), parts: vec![
            P(r"Find $\mu$ and $\sigma$, each to 1 decimal place. Enter $(\mu, \sigma)$.".to_string(), pt(vals![mu, s]).tol(0.07), ms![t!(r"M1 Standardises: $\frac{${a}-\mu}{\sigma}=${sf(z1, 5.0)}$"), t!(r"B1 $\frac{${b}-\mu}{\sigma}=${sf(z2, 5.0)}$"), "M1 Solves the two equations simultaneously", t!(r"A1 $\mu=${dp(mu, 1.0)}$"), t!(r"A1 $\sigma=${dp(s, 1.0)}$")]),
            P(t!(r"Find the probability that a runner chosen at random takes less than ${c} minutes, to 2 significant figures."), num(pc).tol(0.011).show(sf(pc, 2.0)), ms![t!(r"M1 Uses $N(${dp(mu, 1.0)},\,${dp(s, 1.0)}^2)$"), t!(r"A1 $${sf(pc, 2.0)}$")]).traps(traps![(1.0 - pc, "That is the probability of taking longer.")]),
            P("The normal curve for $T$ has two points of inflection. Find the larger value of $t$ at which one occurs, to the nearest minute.".to_string(), num(mu + s).tol(1.0).show(dp(mu + s, 0.0)).unit("minutes"), ms![t!(r"B1 $\mu+\sigma=${dp(mu + s, 0.0)}$")])], v: eq_tol(normCdf(a, mu, s), p1, 1e-8) && eq_tol(1.0 - normCdf(b, mu, s), p2, 1e-8) && deriv2(|x: f64| (-pw(x - mu, 2.0) / 2.0 / s / s).exp(), mu + s).abs() < 0.00001 }
}
/// 8.4 equilibrium under coplanar forces
fn fri_eq(r: &mut Rng) -> Q {
    let [al, be] = r.until(|r| [5.0 * r.int(5.0, 13.0), 5.0 * r.int(5.0, 13.0)], |&[a, b]| a != b);
    let W = 5.0 * r.int(4.0, 30.0);
    let T1 = W * dcos(be) / dsin(al + be);
    let T2 = W * dcos(al) / dsin(al + be);
    Q { q: t!(r"A particle of weight ${W} N hangs in equilibrium from two light inextensible strings, $AP$ and $BP$, whose upper ends are fixed to a horizontal ceiling. The string $AP$ makes an angle of ${al}° with the horizontal and $BP$ makes an angle of ${be}° with the horizontal."), parts: vec![
            P("Find the tension in $AP$, to 3 significant figures.".to_string(), num(T1).sf(3.0).unit("N"), ms![t!(r"M1 Resolves horizontally: $T_A\cos ${al}°=T_B\cos ${be}°$"), t!(r"M1 Resolves vertically: $T_A\sin ${al}°+T_B\sin ${be}°=${W}$"), "M1 Eliminates $T_B$", t!(r"A1 $T_A=${sf(T1, 3.0)}$ N")]).traps(traps![(T2, "That is the tension in BP.")]),
            P("Find the tension in $BP$, to 3 significant figures.".to_string(), num(T2).tol(T2 * 0.007).show(sf(T2, 3.0)).unit("N"), ms!["M1 Substitutes $T_A$ into one equation", t!(r"A1 $T_B=${sf(T2, 3.0)}$ N")])], v: eq(T1 * dcos(al), T2 * dcos(be)) && eq(T1 * dsin(al) + T2 * dsin(be), W) }
}
/// 8.5 resultant of two forces
fn fri_res(r: &mut Rng) -> Q {
    let p = r.int(4.0, 15.0);
    let q = r.int(4.0, 15.0);
    let th = 5.0 * r.pick(&[6.0f64, 7.0, 8.0, 9.0, 10.0, 11.0, 13.0, 14.0, 15.0, 20.0, 22.0, 24.0]);
    let X = p + q * dcos(th);
    let Y = q * dsin(th);
    let R = X.hypot(Y);
    let an = Y.atan2(X) * DEG;
    Q { q: t!(r"Two forces, of magnitude ${p} N and ${q} N, act on a particle. The angle between their directions is ${th}°."), parts: vec![
            P("Find the magnitude of the resultant force, to 3 significant figures.".to_string(), num(R).sf(3.0).unit("N"), ms![t!(r"M1 Resolves parallel and perpendicular to the ${p} N force: $${p}+${q}\cos ${th}°$ and $${q}\sin ${th}°$"), t!(r"A1 $R=${sf(R, 3.0)}$ N")]).traps(traps![((p * p + q * q - 2.0 * p * q * dcos(th)).sqrt(), "The angle in the triangle of forces is 180° minus the angle between the forces."), (p.hypot(q), "The forces are not at right angles.")]),
            P(t!(r"Find the angle between the resultant and the ${p} N force, to the nearest degree."), num(an).tol(0.8).show(dp(an, 0.0)).unit("degrees"), ms![t!(r"M1 $\tan\alpha=\frac{${sf(Y, 3.0)}}{${sf(X, 3.0)}}$"), t!(r"A1 $${dp(an, 0.0)}°$")])], v: eq(R * R, p * p + q * q + 2.0 * p * q * dcos(th)) && eq(q * dsin(th) / R, dsin(an)) }
}

pub const LIST: &[T] = &[
    T("gra-prop", 1, 'c', gra_prop),
    T("tri-amb", 3, 'e', tri_amb),
    T("dat-int", 2, 'e', dat_int),
    T("dat-reg", 1, 'c', dat_reg),
    T("dat-lds", 1, 'c', dat_lds),
    T("prb-uni", 1, 'c', prb_uni),
    T("kin-conv", 1, 'c', kin_conv),
    T("par-simp", 1, 'c', par_simp),
    T("fun-trans", 2, 'e', fun_trans),
    T("seq-proof", 2, 'c', seq_proof),
    T("tr2-arc", 1, 'c', tr2_arc),
    T("prm-mod", 2, 'e', prm_mod),
    T("df2-first", 2, 'c', df2_first),
    T("df2-ax", 1, 'c', df2_ax),
    T("in2-sum", 1, 'c', in2_sum),
    T("in2-btw", 2, 'e', in2_btw),
    T("num-fail", 1, 'c', num_fail),
    T("nor-two", 3, 'e', nor_two),
    T("fri-eq", 2, 'e', fri_eq),
    T("fri-res", 1, 'c', fri_res),
];
