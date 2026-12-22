//! Death mode: the hardest questions the specification allows. Several topics at once, and little help on the way.
//! They are in no section of the book; HOME says which chapter each one ends in.
use super::*;

const MS: &str = "m s⁻¹";
const MSS: &str = "m s⁻²";
/// tan, sin and cos of the angles whose sides are whole numbers.
const TRI: [(f64, f64, f64); 5] = [(3.0, 4.0, 5.0), (4.0, 3.0, 5.0), (5.0, 12.0, 13.0), (8.0, 15.0, 17.0), (7.0, 24.0, 25.0)];

// ================================================================ Pure, Year 1
fn pos(r: &mut Rng) -> Q {
    let (d, b, h) = r.pick(&[(3.0, 2.0, 5.0), (8.0, 3.0, 10.0), (6.0, 4.0, 10.0), (5.0, 6.0, 13.0), (12.0, 8.0, 20.0), (15.0, 4.0, 17.0)]); let c = r.int(-7.0, 7.0); let a = c + d; let (k, k2) = ((h - a - c) / 2.0, (-h - a - c) / 2.0);
    qs(t!(r"$f(x)=(k${sg(a)})x^2+${2.0 * b}x+(k${sg(c)})$, where $k$ is a constant."), vec![
        p_("Find the set of values of $k$ for which $f(x)>0$ for every real value of $x$.", ineq(format!("k>{}", js(k)), "k"), ms![t!(r"M1 There can be no real roots: $${2.0 * b}^2-4(k${sg(a)})(k${sg(c)})<0$"), t!(r#"M1 $${poly_in(&[1.0, a + c, a * c - b * b], "k")}>0$"#), t!(r"A1 Critical values $${k}$ and $${k2}$"), t!(r"M1 The curve must also open upwards, so $k>${-a}$"), t!(r"A1 That rules out $k<${k2}$, leaving $k>${k}$")]),
        p_(t!(r"When $k=${k}$, the curve $y=f(x)$ touches the $x$-axis. Find the $x$-coordinate of the point where it does."), num(frs(-b, k + a)), ms![t!(r#"M1 $f(x)=${poly(&[k + a, 2.0 * b, k + c])}$, whose repeated root is $-\frac{${2.0 * b}}{2\times${k + a}}$"#), t!(r"A1 $x=${fr(-b, k + a)}$")]),
    ], eq((k + a) * (k + c), b * b) && k + a > 0.0 && k2 + a < 0.0)
}
fn tan2(r: &mut Rng) -> Q {
    let (a, b, q) = r.until(|r| (r.int(2.0, 13.0), r.int(1.0, 13.0), r.int(2.0, 9.0)), |(a, b, q)| a != q && b != q && a * a + b * b > q * q && isSq(a * a + b * b - q * q)); let l = (a * a + b * b - q * q).sqrt(); let den = a * a - q * q; let (m1, m2) = ((a * b + q * l) / den, (a * b - q * l) / den); let d2 = a * a + b * b; let pq = 2.0 * q * l / d2.sqrt();
    qs(t!(r"A circle has centre $A(${a},${b})$ and radius $${q}$. The two tangents to the circle from the origin $O$ touch it at $P$ and $Q$."), vec![
        p_("Find the gradients of the two tangents.", set(vals![frs(a * b + q * l, den), frs(a * b - q * l, den)]).pre("m="), ms![t!(r"M1 Puts $y=mx$ into $(x-${a})^2+(y-${b})^2=${q * q}$"), t!(r"M1 The quadratic in $x$ has equal roots, or the distance from $A$ to the line is $${q}$: $(${a}m-${b})^2=${q * q}(m^2+1)$"), t!(r#"A1 $${poly_in(&[den, -2.0 * a * b, b * b - q * q], "m")}=0$"#), t!(r"A1 $m=${fr(a * b + q * l, den)}$ and $m=${fr(a * b - q * l, den)}$")]),
        p_("Find the area of the quadrilateral $OPAQ$.", num(q * l), ms![t!(r"M1 $OP^2=${d2}-${q * q}$, so $OP=${l}$"), t!(r"A1 Two right-angled triangles: $2\times\frac{1}{2}\times${l}\times${q}=${q * l}$")]),
        p_("Find the length of $PQ$, to 3 significant figures.", num(pq).sf(3.0), ms![t!(r"M1 $OA$ and $PQ$ are perpendicular, so the area is also $\frac{1}{2}\times OA\times PQ$"), t!(r"A1 $PQ=\frac{${2.0 * q * l}}{\sqrt{${d2}}}=${sf(pq, 3.0)}$")]),
    ], eq((a * m1 - b).abs() / (1.0 + m1 * m1).sqrt(), q) && eq((a * m2 - b).abs() / (1.0 + m2 * m2).sqrt(), q))
}
fn logs(r: &mut Rng) -> Q {
    let p: f64 = r.pick(&[2.0, 3.0, 5.0]); let (u, v) = r.until(|r| (r.nz(-3.0, 5.0), r.nz(-2.0, 5.0)), |(u, v)| u > v && *u > 1.0 && u + v != 0.0 && u.abs() * p.ln() < 6.0); let (s, k) = (u + v, u * v); let typed = |e: f64| if e < 0.0 { frs(1.0, pw(p, -e)) } else { js(pw(p, e)) }; let tx = |e: f64| if e < 0.0 { fr(1.0, pw(p, -e)) } else { js(pw(p, e)) };
    let good: Vec<f64> = [u, v].into_iter().filter(|x| *x > 0.0).collect(); let ty: Vec<Val> = good.iter().map(|x| Val::S(if *x == 1.0 { "0".into() } else { format!("ln({x})/ln({p})") })).collect(); let show = good.iter().map(|x| if *x == 1.0 { "0".to_string() } else { t!(r"\log_{${p}}${x}") }).collect::<Vec<_>>().join(",\\;"); let f = |x: f64| x.ln() / p.ln() + k * p.ln() / x.ln();
    qs("", vec![
        p_(t!(r"Solve $\log_{${p}}x${sc(k)}\log_x${p}=${s}$, where $x>0$ and $x\neq1$."), set(vals![typed(u), typed(v)]), ms![t!(r"M1 $\log_x${p}=\frac{1}{\log_{${p}}x}$"), t!(r#"M1 With $w=\log_{${p}}x$: $${poly_in(&[1.0, -s, k], "w")}=0$"#), t!(r"A1 $w=${u}$ or $w=${v}$"), t!(r"A1 $x=${tx(u)}$ or $x=${tx(v)}$")]),
        p_(t!(r"Hence solve $${p}^t${sc(k)}\times${p}^{-t}=${s}$, giving exact answers."), set(ty).pre("t=").show(&show), ms![t!(r"M1 The same quadratic, with $w=${p}^t$"), t!(r#"M1 $${p}^t>0$, so ${if v < 0.0 { t!(r"$w=${v}$ is impossible") } else { "both values can be used".to_string() }}"#), t!(r"A1 $t=${show}$")]),
    ], eq(f(pw(p, u)), s) && eq(f(pw(p, v)), s))
}
fn cubic(r: &mut Rng) -> Q {
    let (b, c, p) = (r.int(1.0, 9.0), r.int(-6.0, 9.0), r.nz(-3.0, 3.0)); let f = move |x: f64| x * x * x - b * x + c; let m = 3.0 * p * p - b; let k = c - 2.0 * p * p * p; if m == 0.0 { return Q::retry(); } let area = 27.0 * p.powi(4) / 4.0;
    qs(t!(r"The curve $C$ has equation $y=${poly(&[1.0, 0.0, -b, c])}$. The tangent to $C$ at the point $P$ where $x=${p}$ meets $C$ again at $Q$."), vec![
        p_("Find an equation of the tangent.", eqn(format!("y={m}x+({k})")), ms![t!(r"M1 $\frac{dy}{dx}=${poly(&[3.0, 0.0, -b])}$, which is $${m}$ at $P$"), t!(r"A1 $y=${poly(&[m, k])}$")]),
        p_("Find the coordinates of $Q$.", pt(vals![-2.0 * p, f(-2.0 * p)]), ms![t!(r"M1 $${poly(&[1.0, 0.0, -b, c])}=${poly(&[m, k])}$ gives $${poly(&[1.0, 0.0, -3.0 * p * p, 2.0 * p * p * p])}=0$"), t!(r"M1 $x=${p}$ is a repeated root, because the line is a tangent: $(x${sg(-p)})^2(x${sg(2.0 * p)})=0$"), t!(r"A1 $(${-2.0 * p},${f(-2.0 * p)})$")]),
        p_("Find the exact area of the region enclosed by $C$ and the tangent.", num(frs(27.0 * p.powi(4), 4.0)), ms![t!(r"M1 Integrates $${poly(&[1.0, 0.0, -3.0 * p * p, 2.0 * p * p * p])}$ between $x=${p.min(-2.0 * p)}$ and $x=${p.max(-2.0 * p)}$"), t!(r"A1 $\frac{x^4}{4}-${fr(3.0 * p * p, 2.0)}x^2${sg(2.0 * p * p * p)}x$"), "M1 Substitutes both limits and subtracts", t!(r"A1 $${fr(27.0 * p.powi(4), 4.0)}$")]),
    ], eq(integrate(|x| (f(x) - m * x - k).abs(), p.min(-2.0 * p), p.max(-2.0 * p)), area))
}
fn sphere(r: &mut Rng) -> Q {
    let q = r.int(2.0, 12.0); let v = move |h: f64| PI * h * (q * q - h * h / 4.0); let h = 2.0 * q / 3f64.sqrt();
    qs(t!(r"A solid cylinder of height $h$ cm is cut from a solid sphere of radius $${q}$ cm, so that the edges of both of its ends lie on the surface of the sphere."), vec![
        p_("Express the volume of the cylinder, $V$ cm³, in terms of $h$.", expr(format!("pi*h*({}-h^2/4)", q * q)).vars(&["h"]).lo(0.3).hi(1.9 * q).pre("V=").show(t!(r"\pi h\left(${q * q}-\frac{h^2}{4}\right)")), ms![t!(r"M1 Pythagoras through the centre of the sphere: $r^2+\left(\frac{h}{2}\right)^2=${q * q}$"), t!(r"A1 $V=\pi h\left(${q * q}-\frac{h^2}{4}\right)$")]),
        p_("Find the exact value of $h$ that makes $V$ as large as possible.", num(format!("{}/sqrt(3)", 2.0 * q)).show(t!(r"\frac{${2.0 * q}}{\sqrt{3}}")), ms![t!(r"M1 $\frac{dV}{dh}=\pi\left(${q * q}-\frac{3h^2}{4}\right)=0$"), t!(r"A1 $h=\frac{${2.0 * q}}{\sqrt{3}}$, a maximum because $\frac{d^2V}{dh^2}=-\frac{3\pi h}{2}<0$")]),
        p_("Find the exact fraction of the sphere that this largest cylinder takes up.", num("1/sqrt(3)").show(r"\frac{1}{\sqrt{3}}"), ms![t!(r"M1 $V=\pi\times\frac{${2.0 * q}}{\sqrt{3}}\times\frac{2}{3}\times${q * q}$"), t!(r"M1 Divides by $\frac{4}{3}\pi\times${q}^3$"), r"A1 $\frac{1}{\sqrt{3}}$, whatever the radius is"]),
    ], deriv(v, h).abs() < 1e-4 && eq(v(h) / (4.0 * PI * q * q * q / 3.0), 1.0 / 3f64.sqrt()))
}
fn trig2(r: &mut Rng) -> Q {
    let p = r.pick(&[1.0, -1.0]); let (q, t) = r.pick(&[(1.0, 2.0), (1.0, -2.0), (2.0, 3.0), (2.0, -3.0), (3.0, 1.0), (4.0, 1.0), (4.0, -3.0), (5.0, 2.0)]); let k = r.pick(&[2.0, 3.0, 4.0, 5.0]); let a = r.pick(&[10.0, 15.0, 20.0, 25.0, 35.0, 40.0, 50.0]); let b = 2.0 * t + p * q; let c = 2.0 * q + p * t; if b == 0.0 { return Q::retry(); }
    let mut xs: Vec<f64> = vec![]; for s in [p / 2.0, t / q] { let s: f64 = s; if s.abs() > 1.0 { continue; } let b0 = s.asin().to_degrees(); for th in [b0, 180.0 - b0] { for n in -1..8 { let x = (th + 360.0 * n as f64 - a) / k; if (0.0..=180.0).contains(&x) && !xs.iter().any(|y| (y - x).abs() < 1e-7) { xs.push(x); } } } } if xs.is_empty() { return Q::retry(); } let top = fmax(&xs); let g = |x: f64| 2.0 * q * dcos(k * x + a).powi(2) + b * dsin(k * x + a) - c; let rej = (t / q).abs() > 1.0;
    qs(t!(r"The equation $${2.0 * q}\cos^2(${k}x+${a}°)${sc(b)}\sin(${k}x+${a}°)=${c}$ is to be solved for $0\leq x\leq180°$."), vec![
        p_("How many solutions does it have?", num(len(&xs)), ms![t!(r"M1 With $s=\sin(${k}x+${a}°)$: $${2.0 * q}(1-s^2)${sc(b)}s=${c}$"), t!(r#"M1 $${poly_in(&[2.0 * q, -b, p * t], "s")}=0$, so $s=${fr(p, 2.0)}$ or $s=${fr(t, q)}$"#), t!(r#"M1 ${if rej { t!(r"$s=${fr(t, q)}$ is impossible, and ") } else { String::new() }}$${k}x+${a}°$ runs from $${a}°$ to $${180.0 * k + a}°$"#), t!(r"A1 $${len(&xs)}$ solutions")]),
        p_("Find the largest solution, in degrees to 1 decimal place.", num(top).dp(1.0).unit("°"), ms![t!(r"M1 The largest value of $${k}x+${a}°$ in range is $${dp(k * top + a, 1.0)}°$"), t!(r"A1 $x=${dp(top, 1.0)}°$")]),
    ], xs.iter().all(|x| g(*x).abs() < 1e-9) && roots(g, -1e-4, 180.0001).len() <= xs.len())
}
fn cross(r: &mut Rng) -> Q {
    let (m, n, s, t) = r.until(|r| (r.int(1.0, 5.0), r.int(1.0, 5.0), r.int(1.0, 5.0), r.int(1.0, 5.0)), |x| gcd(x.0, x.1) == 1.0 && gcd(x.2, x.3) == 1.0 && (x.0, x.1) != (x.2, x.3)); // P is m:n along OA, Q is s:t along OB
    let (b, d) = (m + n, s + t); let den = b * d - m * s; let (x, y) = (m * t, s * n); let area = den - x - y; let (p, q) = (m / b, s / d); let (u, v) = (x / den, y / den);
    qs(t!(r"In triangle $OAB$, $\overrightarrow{OA}=\mathbf{a}$ and $\overrightarrow{OB}=\mathbf{b}$. The point $P$ lies on $OA$ with $OP:PA=${m}:${n}$, and $Q$ lies on $OB$ with $OQ:QB=${s}:${t}$. The lines $AQ$ and $BP$ meet at $R$."), vec![
        p_(r"Given that $\overrightarrow{OR}=x\mathbf{a}+y\mathbf{b}$, find $x$ and $y$. Enter $(x,y)$.", pt(vals![frs(x, den), frs(y, den)]), ms![t!(r"M1 On $AQ$: $\overrightarrow{OR}=(1-\lambda)\mathbf{a}+${fr(s, d)}\lambda\mathbf{b}$"), t!(r"M1 On $BP$: $\overrightarrow{OR}=${fr(m, b)}\mu\mathbf{a}+(1-\mu)\mathbf{b}$"), t!(r"M1 Compares coefficients: $1-\lambda=${fr(m, b)}\mu$ and $${fr(s, d)}\lambda=1-\mu$"), t!(r"A1 $x=${fr(x, den)}$"), t!(r"A1 $y=${fr(y, den)}$")]),
        p_("Find the ratio of the area of triangle $ARB$ to the area of triangle $OAB$, as a fraction.", num(frs(area, den)), ms![t!(r"M1 $OR$ meets $AB$ where the multiples of $\mathbf{a}$ and $\mathbf{b}$ add to 1, so $R$ is $${fr(x + y, den)}$ of the way from $O$ to $AB$"), t!(r"A1 $1-${fr(x + y, den)}=${fr(area, den)}$")]),
    ], eq(u / p + v, 1.0) && eq(u + v / q, 1.0) && area > 0.0)
}

// ================================================================ Statistics and Mechanics, Year 1
fn region(r: &mut Rng) -> Q {
    let n = r.int(20.0, 45.0); let p = r.pick(&[0.25, 0.3, 0.35, 0.4, 0.45]); let m = r.int(3.0, 12.0); let near = |f: &dyn Fn(f64) -> f64| (0..=n as i32).map(|c| c as f64).min_by(|a, b| (f(*a) - 0.025).abs().total_cmp(&(f(*b) - 0.025).abs())).unwrap(); let lo = near(&|c| binCdf(n, p, c)); let hi = near(&|c| if c == 0.0 { 1.0 } else { 1.0 - binCdf(n, p, c - 1.0) }); let (a, b) = (binCdf(n, p, lo), 1.0 - binCdf(n, p, hi - 1.0)); let s = a + b; let e = 1.0 - (1.0 - s).powf(m);
    qs(t!(r"A machine is meant to make $${rnd(100.0 * p)}\%$ of its beads red. A random sample of $${n}$ beads is used to test, at the $5\%$ level, whether this proportion has changed. The probability in each tail should be as close as possible to $2.5\%$."), vec![
        p_(r"The critical region is $X\leq a$ or $X\geq b$. Find $a$ and $b$, and enter $(a,b)$.", pt(vals![lo, hi]), ms![t!(r"M1 Uses $X\sim B(${n},${p})$"), t!(r"A1 $P(X\leq${lo})=${dp(a, 4.0)}$, so $a=${lo}$"), t!(r"A1 $P(X\geq${hi})=${dp(b, 4.0)}$, so $b=${hi}$")]),
        p_("Find the actual significance level of the test, as a decimal to 3 significant figures.", num(s).sf(3.0).tol(0.00025), ms![t!(r"B1 $${dp(a, 4.0)}+${dp(b, 4.0)}=${sf(s, 3.0)}$")]),
        p_(t!(r"The proportion has not in fact changed. The test is carried out on $${m}$ separate random samples. Find the probability that at least one of them suggests that it has."), num(e).sf(3.0).tol(0.003), ms![t!(r"M1 Each test goes wrong with probability $${sf(s, 3.0)}$, whatever the others do"), t!(r"M1 $1-(1-${sf(s, 3.0)})^{${m}}$"), t!(r"A1 $${sf(e, 3.0)}$")]),
    ], lo > 0.0 && hi < n && (binCdf(n, p, lo) - 0.025).abs() <= (binCdf(n, p, lo + 1.0) - 0.025).abs())
}
fn chase(r: &mut Rng) -> Q {
    let (u, a, w) = (r.int(16.0, 28.0), r.pick(&[2.0, 2.5, 3.0, 4.0]), r.int(2.0, 6.0)); let v = u + r.int(5.0, 14.0); let t = (v * w + v * v / (2.0 * a)) / (v - u); let gap = u * w + u * u / (2.0 * a); if t <= w + v / a + 1.0 || t > 90.0 { return Q::retry(); } let s = a / 2.0 * (v / a).powi(2) + v * (t - w - v / a);
    qs(t!(r"A car passes a stationary police motorbike at a constant $${u}$ ${MS}. The motorbike sets off $${w}$ seconds later. It accelerates at $${a}$ ${MSS} from rest until it reaches $${v}$ ${MS}, and then keeps to that speed."), vec![
        p_("Find the greatest distance between the car and the motorbike before the motorbike catches up.", mech(gap, "m"), ms!["M1 The gap grows until the motorbike is as fast as the car", t!(r"M1 That takes $\frac{${u}}{${a}}=${nm(u / a)}$ s, in which the car goes $${u}\times(${w}+${nm(u / a)})=${nm(u * (w + u / a))}$ m from the motorbike's starting point"), t!(r"A1 $${nm(u * (w + u / a))}-\frac{${u}^2}{2\times${a}}=${sf(gap, 3.0)}$ m")]),
        p_("Find the time between the car passing the motorbike and the motorbike catching it.", mech(t, "s"), ms![t!(r"M1 The motorbike takes $${nm(v / a)}$ s and $${nm(v * v / (2.0 * a))}$ m to reach its top speed"), t!(r"M1 At time $T$: $${u}T=${nm(v * v / (2.0 * a))}+${v}(T-${w}-${nm(v / a)})$"), t!(r"A1 A correct equation in $T$"), t!(r"A1 $T=${sf(t, 3.0)}$ s")]),
        p_("Find how far from its starting point the motorbike is when it catches the car.", mech(u * t, "m"), ms![t!(r"B1 $${u}T=${sf(u * t, 3.0)}$ m")]),
    ], eq(s, u * t)).keep([u / a, v / a, u * u / a, v * v / a].iter().all(|x| eq(round(*x, 3.0), *x)))
}
fn pulley(r: &mut Rng) -> Q {
    let (m, big) = r.until(|r| (r.int(1.0, 6.0), r.int(2.0, 9.0)), |x| x.1 > x.0); let h = r.int(6.0, 30.0) / 10.0; let a = (big - m) * G / (big + m); let v = (2.0 * a * h).sqrt(); let top = h + v * v / (2.0 * G); let tm = 2.0 * v / G; let ten = m * (G + a);
    qs(t!(r"Particles $A$, of mass $${m}$ kg, and $B$, of mass $${big}$ kg, are joined by a light inextensible string over a smooth fixed pulley. $A$ rests on horizontal ground and $B$ is held at rest $${h}$ m above it, with the string taut. $B$ is released, and does not rebound from the ground. $A$ never reaches the pulley. Take $g=9.8$ ${MSS}."), vec![
        p_("Find the tension in the string while $B$ is falling.", mech(ten, "N"), ms![t!(r"M1 $T-${m}g=${m}a$ and $${big}g-T=${big}a$"), t!(r"M1 $a=\frac{${big - m}g}{${big + m}}=${sf(a, 3.0)}$"), t!(r"A1 $T=${sf(ten, 3.0)}$ N")]),
        p_("Find the greatest height that $A$ reaches above the ground.", mech(top, "m"), ms![t!(r"M1 $v^2=2\times${sf(a, 3.0)}\times${h}$ when $B$ lands"), t!(r"M1 The string goes slack, and $A$ rises a further $\frac{v^2}{2g}=${sf(v * v / (2.0 * G), 3.0)}$ m"), t!(r"A1 $${sf(top, 3.0)}$ m")]),
        p_("Find how long the string stays slack.", mech(tm, "s"), ms![t!(r"M1 $A$ moves freely under gravity until it is back where the string went slack: $0=vt-\frac{1}{2}gt^2$"), t!(r"A1 $t=\frac{2v}{g}=${sf(tm, 3.0)}$ s")]),
    ], eq(top, 2.0 * big * h / (big + m)) && eq(ten, 2.0 * big * m * G / (big + m)))
}
fn there(r: &mut Rng) -> Q {
    let k = r.pick(&[3.0, 6.0]); let (a, b) = r.until(|r| (r.int(1.0, 4.0), r.int(2.0, 7.0)), |x| x.1 - x.0 >= 2.0); let t = b + r.int(1.0, 3.0); let v = move |x: f64| k * (x - a) * (x - b); let s = move |x: f64| k * (x.powi(3) / 3.0 - (a + b) * x * x / 2.0 + a * b * x); let d = (s(a) - s(0.0)).abs() + (s(b) - s(a)).abs() + (s(t) - s(b)).abs(); let mid = -v((a + b) / 2.0); let top = fmax(&[v(0.0), v(t), mid]);
    qs(t!(r#"A particle moves in a straight line. After $t$ seconds its velocity is $v=${poly_in(&[k, -k * (a + b), k * a * b], "t")}$ ${MS}."#), vec![
        p_(t!(r"Find the total distance it travels in the first $${t}$ seconds."), num(frs(2.0 * d, 2.0)).unit("m"), ms![t!(r"M1 At rest when $t=${a}$ and $t=${b}$, where it turns round"), t!(r#"M1 $s=${poly_in(&[k / 3.0, -k * (a + b) / 2.0, k * a * b, 0.0], "t")}$"#), t!(r"A1 $s=0$, $${nm(s(a))}$, $${nm(s(b))}$ and $${nm(s(t))}$ at $t=0$, $${a}$, $${b}$ and $${t}$"), "M1 Adds the sizes of the three separate displacements", t!(r"A1 $${nm(d)}$ m")]),
        p_(t!(r"Find its greatest speed in the first $${t}$ seconds."), num(top).unit(MS), ms![t!(r"M1 $\frac{dv}{dt}=0$ at $t=${(a + b) / 2.0}$, where the speed is $${nm(mid)}$"), t!(r"M1 Compares this with the speeds at the ends, $${v(0.0)}$ and $${v(t)}$"), t!(r"A1 $${nm(top)}$ ${MS}")]),
    ], eq_tol(integrate(|x| v(x).abs(), 0.0, t), d, 1e-3)).slip_if(top != mid, mid)
}
impl Q { /** The usual wrong turn on the last part, when it differs from the answer. */ fn slip_if(mut self, on: bool, w: f64) -> Q { if on { if let Some(p) = self.parts.last_mut() { p.traps = traps![(w, "The greatest speed can also be at the beginning or the end of the time.")]; } } self } }

// ================================================================ Pure, Year 2
fn modk(r: &mut Rng) -> Q {
    let (p, a, b) = r.until(|r| (r.int(2.0, 6.0), r.int(2.0, 6.0), r.int(1.0, 11.0)), |(p, a, b)| b / a < p - 1.0); let k = (1..p as i32).map(|x| x as f64).find(|k| *k > b / a).unwrap(); let (x1, x2) = ((p * a + b) / (p + k), (p * a - b) / (p - k)); let f = move |x: f64| p * (x - a).abs() + b;
    qs(t!(r"$f(x)=${p}|x-${a}|+${b}$ for all real $x$."), vec![
        p_("Find the set of values of $k$ for which $f(x)=kx$ has exactly two solutions.", ineq(format!("{}<k<{p}", frs(b, a)), "k"), ms![t!(r"B1 The graph is a V with its vertex at $(${a},${b})$"), t!(r"M1 The line $y=kx$ goes through $O$, so it must pass above the vertex: $${a}k>${b}$"), t!(r"M1 It must be less steep than the right-hand arm, or it never meets it: $k<${p}$"), t!(r"A1 $${fr(b, a)}<k<${p}$")]),
        p_(t!(r"Solve $f(x)=${co(k)}x$."), set(vals![frs(p * a + b, p + k), frs(p * a - b, p - k)]), ms![t!(r"M1 For $x\geq${a}$: $${p}(x-${a})+${b}=${co(k)}x$"), t!(r"A1 $x=${fr(p * a - b, p - k)}$"), t!(r"M1 For $x<${a}$: $-${p}(x-${a})+${b}=${co(k)}x$"), t!(r"A1 $x=${fr(p * a + b, p + k)}$")]),
    ], eq(f(x1), k * x1) && eq(f(x2), k * x2) && x1 < a && x2 > a)
}
fn apgp(r: &mut Rng) -> Q {
    let (p, q, n, m) = r.pick(&[(3.0, 5.0, 9.0, 1.0), (4.0, 6.0, 8.0, 1.0), (4.0, 7.0, 16.0, 1.0), (2.0, 3.0, 4.0, 1.0), (3.0, 4.0, 9.0, 2.0), (5.0, 8.0, 25.0, 2.0), (5.0, 7.0, 25.0, 3.0)]); let d = -m * r.int(1.0, 4.0) * if m == 1.0 { r.pick(&[1.0, 2.0]) } else { 1.0 }; let a = -n * d / m; let ratio = (q - p) / p; let s = a / (1.0 - ratio); if !is_int(s) { return Q::retry(); } let c = (a / -d).floor() + 1.0; let big = c / 2.0 * (2.0 * a + (c - 1.0) * d);
    qs(t!(r"The 1st, $${p + 1.0}$th and $${q + 1.0}$th terms of an arithmetic sequence, whose common difference is not zero, are the first three terms of a geometric sequence.").replace("$2$th", "2nd").replace("$3$th", "3rd"), vec![
        p_("Find the common ratio of the geometric sequence.", num(frs(q - p, p)), ms![t!(r"M1 $(a+${p}d)^2=a(a+${q}d)$"), t!(r"M1 $${p * p}d^2=${co(q - 2.0 * p)}ad$, and $d\neq0$, so $a=${fr(-p * p, 2.0 * p - q)}d$"), t!(r"M1 $r=\frac{a+${p}d}{a}$"), t!(r"A1 $r=${fr(q - p, p)}$")]),
        p_(t!(r"The sum to infinity of the geometric sequence is $${s}$. Find $a$ and $d$ for the arithmetic sequence, and enter $(a,d)$."), pt(vals![a, d]), ms![t!(r"M1 $\frac{a}{1-${fr(q - p, p)}}=${s}$"), t!(r"A1 $a=${a}$"), t!(r"A1 $d=${d}$")]),
        p_("Find the greatest value of the sum of the first $n$ terms of the arithmetic sequence.", num(big), ms![t!(r"M1 The terms are positive while $${a}${sg(d)}(n-1)>0$"), t!(r"A1 Adds $${if a % d == 0.0 { c - 1.0 } else { c }}$ terms"), t!(r"A1 $${big}$")]),
    ], eq((a + p * d).powi(2), a * (a + q * d)) && (1..200).all(|n| { let n = n as f64; n / 2.0 * (2.0 * a + (n - 1.0) * d) <= big + 1e-9 }))
}
fn bino(r: &mut Rng) -> Q {
    let nn = r.pick(&[-6.0, -4.0, -1.0, 1.0, 3.0, -3.0, 5.0]); let half = nn % 2.0 != 0.0; let a = r.nz(-4.0, 4.0) * if half { 2.0 } else { 1.0 }; let (p, q) = (a * nn / 2.0, a * a * nn * (nn - 2.0) / 8.0); let (c, cd) = (a.powi(3) * nn * (nn - 2.0) * (nn - 4.0), 48.0); let f = move |x: f64| (1.0 + a * x).powf(nn / 2.0); let sgx = |v: f64, w: &str| if v == 1.0 { format!("+{w}") } else if v == -1.0 { format!("-{w}") } else { format!("{}{w}", sg(v)) };
    if !is_int(p) || !is_int(q) || p == 0.0 { return Q::retry(); } let h = 1e-3; let c3 = (f(2.0 * h) - 2.0 * f(h) + 2.0 * f(-h) - f(-2.0 * h)) / (12.0 * h * h * h);
    qs(t!(r#"In ascending powers of $x$, the expansion of $(1+ax)^n$ begins $1${sgx(p, "x")}${sgx(q, "x^2")}$, where $a$ and $n$ are constants and $n$ is not a positive integer."#), vec![
        p_("Find $a$ and $n$, and enter $(a,n)$.", pt(vals![js(a), frs(nn, 2.0)]), ms![t!(r"B1 $an=${p}$ and $\frac{n(n-1)}{2}a^2=${q}$"), t!(r"M1 $a^2n^2-a^2n=${2.0 * q}$, and $a^2n=a\times an$, so $${p * p}${sc(-p)}a=${2.0 * q}$"), t!(r"A1 $a=${a}$"), t!(r"A1 $n=${fr(nn, 2.0)}$")]),
        p_("Find the coefficient of $x^3$.", num(frs(c, cd)), ms![t!(r"M1 $\frac{n(n-1)(n-2)}{3!}a^3$"), t!(r"A1 $${fr(c, cd)}$")]),
        p_("Find the set of values of $x$ for which the expansion is valid.", ineq(format!("{}<x<{}", frs(-1.0, a.abs()), frs(1.0, a.abs())), "x"), ms![t!(r"B1 $|${co(a)}x|<1$, so $|x|<${fr(1.0, a.abs())}$")]),
    ], eq_tol(c3, c / cd, 0.02))
}
fn rform(r: &mut Rng) -> Q {
    let (a, b, q) = r.pick(&TRI); let k = r.pick(&[1.0, 2.0]); let (a, b, q) = (a * k, b * k, q * k); let base = r.int(1.0, 9.0); let top = r.pick(&[1.0, 2.0, 5.0, 10.0]) * (base + q * q); let al = (b / a).atan().to_degrees(); let f = move |x: f64| top / (base + (a * dcos(x) + b * dsin(x)).powi(2)); let first = al + 90.0;
    qs(t!(r"$H(\theta)=\frac{${top}}{${base}+(${a}\cos\theta+${b}\sin\theta)^2}$ for $\theta\geq0$, where $\theta$ is in degrees."), vec![
        p_(t!(r"$${a}\cos\theta+${b}\sin\theta=R\cos(\theta-\alpha)$, where $R>0$ and $0<\alpha<90°$. Find $R$ and $\alpha$ (to 1 decimal place), and enter $(R,\alpha)$."), pt(vals![q, dp(al, 1.0)]).tol(0.06), ms![t!(r"B1 $R=\sqrt{${a}^2+${b}^2}=${q}$"), t!(r"M1 $\tan\alpha=${fr(b, a)}$"), t!(r"A1 $\alpha=${dp(al, 1.0)}°$")]),
        p_(r"Find the least value of $H$.", num(frs(top, base + q * q)), ms![t!(r"M1 The bracket is at most $${q}$ in size, so its square is at most $${q * q}$"), t!(r"A1 $\frac{${top}}{${base}+${q * q}}=${fr(top, base + q * q)}$")]),
        p_(r"Find the greatest value of $H$ and the smallest value of $\theta$ at which it happens (to 1 decimal place). Enter $(H,\theta)$.", pt(vals![top / base, dp(first, 1.0)]).tol(0.06), ms![t!(r"M1 The square is least when it is 0: $\cos(\theta-${dp(al, 1.0)}°)=0$"), t!(r"A1 $H=${fr(top, base)}$"), t!(r"A1 $\theta-${dp(al, 1.0)}°=90°$, so $\theta=${dp(first, 1.0)}°$. ($-90°$ would make $\theta$ negative.)")]),
    ], eq(f(first), top / base) && eq(f(al), top / (base + q * q)) && roots(|x| a * dcos(x) + b * dsin(x), 0.0, first - 0.5).is_empty())
}
fn tan3(r: &mut Rng) -> Q {
    let k = r.pick(&[-9.0, -5.0, -4.0, -3.0, -2.0, 4.0, 5.0, 6.0, 7.0, 8.0, 11.0]); let (n, d): (f64, f64) = (3.0 - k, 1.0 - 3.0 * k); let t = (n / d).sqrt(); let b = t.atan().to_degrees();
    qs("", vec![
        p_(r"Express $\tan3\theta$ in terms of $t$, where $t=\tan\theta$.", expr("(3t-t^3)/(1-3t^2)").vars(&["t"]).lo(0.05).hi(0.5).show(r"\frac{3t-t^3}{1-3t^2}"), ms![r"M1 $\tan(2\theta+\theta)=\frac{\tan2\theta+t}{1-t\tan2\theta}$", r"M1 $\tan2\theta=\frac{2t}{1-t^2}$", r"A1 $\frac{3t-t^3}{1-3t^2}$"]),
        p_(t!(r"Hence solve $\tan3\theta=${k}\tan\theta$ for $0<\theta<180°$, giving your answers to 1 decimal place."), set(vals![b, 180.0 - b]).pre("\\theta=").dp(1.0).unit("°"), ms![t!(r"M1 $3t-t^3=${k}t(1-3t^2)$"), r"B1 $t=0$ gives no solution in this range", t!(r"M1 Divides by $t$: $${co(3.0 * k - 1.0)}t^2=${k - 3.0}$"), t!(r"A1 $t=\pm\sqrt{${fr(n, d)}}$"), t!(r"A1 $\theta=${dp(b, 1.0)}°$ and $${dp(180.0 - b, 1.0)}°$")]),
    ], eq(dtan(3.0 * b), k * t))
}
fn loopy(r: &mut Rng) -> Q {
    let (k, a) = (r.int(1.0, 4.0), r.int(1.0, 3.0)); if k * a < 2.0 { return Q::retry(); } let area = 8.0 * a * k.powi(5);
    let th = 2.0 * (a * k).atan().to_degrees(); let ang = if th > 90.0 { 180.0 - th } else { th };
    qs(t!(r"A curve has parametric equations $x=t^2$, $y=${co(a)}t(t^2-${k * k})$, for all real $t$. It crosses itself once, at $P$, and encloses a finite region $R$."), vec![
        p_("Find the coordinates of $P$.", pt(vals![k * k, 0.0]), ms!["M1 $x$ is the same at $t$ and $-t$, so $y$ must be too, and that needs $y=0$", t!(r"A1 $t=\pm${k}$, giving $(${k * k},0)$")]),
        p_("Find the acute angle between the two tangents to the curve at $P$, to the nearest 0.1°.", num(ang).dp(1.0).unit("°"), ms![t!(r"M1 $\frac{dy}{dx}=\frac{${co(a)}(3t^2-${k * k})}{2t}$"), t!(r"A1 Gradients $${a * k}$ and $${-a * k}$"), t!(r"A1 Each makes $\arctan${a * k}=${dp(th / 2.0, 1.0)}°$ with the $x$-axis, so the angle is $${dp(ang, 1.0)}°$")]),
        p_("Find the exact area of $R$.", num(frs(area, 15.0)), ms![t!(r"M1 $\int y\frac{dx}{dt}\,dt=\int ${co(a)}t(t^2-${k * k})\times2t\,dt$"), t!(r"M1 The curve is symmetrical in the $x$-axis, so doubles the part from $t=0$ to $t=${k}$"), t!(r"A1 $${co(4.0 * a)}\left[\frac{${k * k}t^3}{3}-\frac{t^5}{5}\right]_0^{${k}}$"), t!(r"A1 $${fr(area, 15.0)}$")]),
    ], eq(2.0 * integrate(|t| a * t * (k * k - t * t) * 2.0 * t, 0.0, k), area / 15.0))
}
fn parts(r: &mut Rng) -> Q {
    let (k, a, s) = (r.int(1.0, 4.0), r.int(1.0, 8.0), r.pick(&[1.0, -1.0])); let f = if s > 0.0 { "sin" } else { "cos" }; let v = a * (PI * PI + 4.0 * s) / (16.0 * k * k); let (sg1, op) = if s > 0.0 { ("-", "+") } else { ("+", "-") };
    let lim = if k == 1.0 { r"\frac{\pi}{2}".to_string() } else { t!(r"\frac{\pi}{${2.0 * k}}") };
    one(t!(r"Find the exact value of $\int_0^{${lim}}${co(a)}x\${f}^2${co(k)}x\,dx$."), num(format!("{}*(pi^2{op}4)/{}", a, 16.0 * k * k)).show(t!(r"${co(a)}\frac{\pi^2${op}4}{${16.0 * k * k}}")), ms![t!(r"M1 $\${f}^2${co(k)}x=\frac{1}{2}(1${sg1}\cos${2.0 * k}x)$"), t!(r"A1 $\frac{${a}}{2}\int(x${sg1}x\cos${2.0 * k}x)\,dx$"), t!(r"M1 By parts: $\int x\cos${2.0 * k}x\,dx=\frac{1}{${2.0 * k}}x\sin${2.0 * k}x-\int\frac{1}{${2.0 * k}}\sin${2.0 * k}x\,dx$"), t!(r"A1 $=\frac{1}{${2.0 * k}}x\sin${2.0 * k}x+\frac{1}{${4.0 * k * k}}\cos${2.0 * k}x$"), "M1 Substitutes both limits. The lower one does not give 0", t!(r"A1 $${co(a)}\frac{\pi^2${op}4}{${16.0 * k * k}}$")], eq(integrate(|x| a * x * if s > 0.0 { (k * x).sin() } else { (k * x).cos() }.powi(2), 0.0, PI / (2.0 * k)), v))
}
fn rootsub(r: &mut Rng) -> Q {
    let k = r.int(1.0, 3.0); let p = k + r.int(1.0, 3.0); let q = p + r.int(1.0, 4.0); let (n, d) = ((q - k) * (p + k), (q + k) * (p - k)); let g = gcd(n, d); let (n, d) = (n / g, d / g); let v = 2.0 * (q - p) + k * (n / d).ln(); let lnx = if d == 1.0 { js(n) } else { fr(n, d) }; let tex = t!(r"${2.0 * (q - p)}+${co(k)}\ln ${lnx}");
    one(t!(r"Use the substitution $u=\sqrt{x}$ to find the exact value of $\int_{${p * p}}^{${q * q}}\frac{\sqrt{x}}{x-${k * k}}\,dx$, in the form $a+b\ln c$."), num(format!("{}+{k}*ln({n}/{d})", 2.0 * (q - p))).show(&tex), ms![r"M1 $dx=2u\,du$", t!(r"A1 $\int_{${p}}^{${q}}\frac{2u^2}{u^2-${k * k}}\,du$, with the limits changed"), t!(r"M1 Divides out: $\frac{2u^2}{u^2-${k * k}}=2+\frac{${2.0 * k * k}}{u^2-${k * k}}$"), t!(r"M1 Partial fractions: $\frac{${2.0 * k * k}}{(u-${k})(u+${k})}=\frac{${k}}{u-${k}}-\frac{${k}}{u+${k}}$"), t!(r"A1 $\left[2u+${co(k)}\ln\frac{u-${k}}{u+${k}}\right]_{${p}}^{${q}}$"), t!(r"A1 $${tex}$")], eq(integrate(|x| x.sqrt() / (x - k * k), p * p, q * q), v))
}
fn logistic(r: &mut Rng) -> Q {
    let cap = r.pick(&[200.0, 400.0, 600.0, 800.0, 1200.0, 2000.0]); let m = r.pick(&[4.0, 5.0, 8.0, 10.0, 20.0]); let tau = r.int(2.0, 9.0); let n0 = cap / m; let (fnn, fd) = r.pick(&[(3.0, 4.0), (4.0, 5.0), (9.0, 10.0), (1.0, 2.0)]); let f: f64 = fnn / fd; let t = tau * ((m - 1.0) * f / (1.0 - f)).ln(); let sol = move |x: f64| cap / (1.0 + (m - 1.0) * (-x / tau).exp()); let e = if tau == 1.0 { "t".to_string() } else { t!(r"\frac{t}{${tau}}") };
    let target = cap * f; if !is_int(target) || !is_int(n0) { return Q::retry(); }
    qs(t!(r"The number of fish in a lake, $N$, after $t$ years is modelled by $\frac{dN}{dt}=\frac{N(${cap}-N)}{${cap * tau}}$. There are $${n0}$ fish when $t=0$."), vec![
        p_("Solve the differential equation, giving $N$ in terms of $t$.", expr(format!("{cap}/(1+{}*e^(-t/{tau}))", m - 1.0)).vars(&["t"]).lo(0.1).hi(3.0 * tau).pre("N=").show(t!(r"\frac{${cap}}{1+${m - 1.0}e^{-${e}}}")), ms![t!(r"M1 Separates: $\int\frac{${cap}}{N(${cap}-N)}\,dN=\int\frac{1}{${tau}}\,dt$"), t!(r"M1 $\frac{${cap}}{N(${cap}-N)}=\frac{1}{N}+\frac{1}{${cap}-N}$"), t!(r"A1 $\ln N-\ln(${cap}-N)=\frac{t}{${tau}}+c$"), t!(r"M1 Uses $N=${n0}$ at $t=0$: $\frac{N}{${cap}-N}=\frac{1}{${m - 1.0}}e^{t/${tau}}$"), t!(r"A1 $N=\frac{${cap}}{1+${m - 1.0}e^{-t/${tau}}}$")]),
        p_(t!(r"Find how many years it takes for the number of fish to reach $${target}$, to 3 significant figures."), num(t).sf(3.0), ms![t!(r"M1 $1+${m - 1.0}e^{-t/${tau}}=${nm(cap / target)}$"), t!(r"A1 $t=${tau}\ln${nm((m - 1.0) * f / (1.0 - f))}=${sf(t, 3.0)}$")]),
        p_("Find the greatest rate at which the number of fish grows, in fish per year.", num(frs(cap, 4.0 * tau)), ms![t!(r"M1 $N(${cap}-N)$ is greatest when $N=${cap / 2.0}$"), t!(r"A1 $\frac{${cap / 2.0}^2}{${cap * tau}}=${fr(cap, 4.0 * tau)}$")]),
    ], eq(sol(t), target) && eq_tol(deriv(sol, 1.0), sol(1.0) * (cap - sol(1.0)) / (cap * tau), 1e-5) && eq(sol(0.0), n0)).keep(eq(round(cap / target, 4.0), cap / target))
}
fn ellipse(r: &mut Rng) -> Q {
    let (k, s) = (r.int(1.0, 9.0), r.pick(&[1.0, -1.0])); let m = if s > 0.0 { "+" } else { "-" }; let f = move |x: f64, y: f64| x * x + s * x * y + y * y;
    let n = 3.0 * k * k; let far = (0..3600).map(|i| { let a = i as f64 * PI / 1800.0; (n / (1.0 + s * a.sin() * a.cos())).sqrt() }).fold(0.0, f64::max);
    qs(t!(r"The curve $C$ has equation $x^2${m}xy+y^2=${n}$."), vec![
        p_("Find the coordinates of the highest point of $C$.", pt(vals![-s * k, 2.0 * k]), ms![t!(r"M1 $2x${m}y${m}x\frac{dy}{dx}+2y\frac{dy}{dx}=0$"), t!(r#"A1 $\frac{dy}{dx}=0$ when $y=${if s > 0.0 { "-2x" } else { "2x" }}$"#), t!(r"M1 Substitutes back: $3x^2=${n}$"), t!(r"A1 $(${-s * k},${2.0 * k})$")]),
        p_("Find the area of the smallest rectangle, with sides parallel to the axes, that contains $C$.", num(16.0 * k * k), ms![t!(r"M1 By symmetry $x$ and $y$ both run from $${-2.0 * k}$ to $${2.0 * k}$"), t!(r"A1 $${4.0 * k}^2=${16.0 * k * k}$")]),
        p_(r"By writing $x=\rho\cos\theta$ and $y=\rho\sin\theta$, find the exact greatest distance from the origin to a point on $C$.", num(format!("{k}*sqrt(6)")).show(t!(r"${co(k)}\sqrt{6}")), ms![t!(r"M1 $\rho^2(1${m}\sin\theta\cos\theta)=${n}$"), t!(r"M1 $\rho^2=\frac{${n}}{1${m}\frac{1}{2}\sin2\theta}$, which is greatest when the denominator is $\frac{1}{2}$"), t!(r"A1 $\rho=\sqrt{${2.0 * n}}=${co(k)}\sqrt{6}$")]),
    ], eq(f(-s * k, 2.0 * k), n) && eq_tol(far, k * 6f64.sqrt(), 1e-5))
}
fn cone(r: &mut Rng) -> Q {
    let (a, b, c) = r.pick(&TRI); let (q, h) = (r.pick(&[12.0, 18.0, 24.0, 30.0, 45.0, 60.0]), r.int(4.0, 20.0)); let w = a / b; let rate = q / (PI * h * h * w * w); let wet = 2.0 * q * c / (a * h);
    let hh = move |v: f64| (3.0 * v / (PI * w * w)).cbrt(); let v0 = PI * w * w * h.powi(3) / 3.0; let surf = move |v: f64| PI * w * (c / b) * hh(v).powi(2);
    qs(t!(r"A hollow cone is fixed with its axis vertical and its point at the bottom. The angle between its axis and its sloping side is $\beta$, where $\tan\beta=${fr(a, b)}$. Water is poured in at a constant $${q}$ cm³ per second."), vec![
        p_(t!(r"Find the rate at which the depth of the water is increasing when the depth is $${h}$ cm. Give your answer in cm s⁻¹ to 3 significant figures."), num(rate).sf(3.0), ms![t!(r"M1 The radius of the surface is $${fr(a, b)}h$, so $V=\frac{\pi}{3}\times${fr(a * a, b * b)}h^3$"), t!(r"A1 $\frac{dV}{dh}=${fr(a * a, b * b)}\pi h^2$"), t!(r"M1 $\frac{dh}{dt}=${q}\div\frac{dV}{dh}$"), t!(r"A1 $${sf(rate, 3.0)}$")]),
        p_("Find, exactly, the rate at which the area of the wet part of the cone is increasing at that moment, in cm² s⁻¹.", num(frs(2.0 * q * c, a * h)), ms![t!(r"M1 The slant height is $${fr(c, b)}h$, so the wet area is $S=\pi rl=${fr(a * c, b * b)}\pi h^2$"), t!(r"M1 $\frac{dS}{dt}=${fr(2.0 * a * c, b * b)}\pi h\times\frac{dh}{dt}$"), t!(r"A1 The $\pi$ cancels: $${fr(2.0 * q * c, a * h)}$")]),
    ], eq_tol(deriv(surf, v0) * q, wet, 1e-4) && eq_tol(deriv(hh, v0) * q, rate, 1e-4))
}
fn space(r: &mut Rng) -> Q {
    let v = |r: &mut Rng| [r.int(-4.0, 6.0), r.int(-4.0, 6.0), r.int(-4.0, 6.0)]; let (a, b, c) = (v(r), v(r), v(r)); let sub = |x: &[f64; 3], y: &[f64; 3]| [x[0] - y[0], x[1] - y[1], x[2] - y[2]]; let (ab, ac) = (sub(&b, &a), sub(&c, &a)); let (p, q, d) = (dot(&ab, &ab), dot(&ac, &ac), dot(&ab, &ac)); let k = p * q - d * d; if k < 30.0 || d <= 0.0 || d >= p { return Q::retry(); } let area = k.sqrt() / 2.0; let far = (k / p).sqrt(); let w = [a[0] + c[0] - b[0], a[1] + c[1] - b[1], a[2] + c[2] - b[2]]; let foot = d / p; let f = [a[0] + foot * ab[0], a[1] + foot * ab[1], a[2] + foot * ab[2]]; let fc = sub(&c, &f); let ang = (d / (p * q).sqrt()).acos().to_degrees();
    qs(t!(r"Relative to a fixed origin, $A$, $B$ and $C$ have position vectors $${ijk(&a)}$, $${ijk(&b)}$ and $${ijk(&c)}$."), vec![
        p_("$ABCD$ is a parallelogram. Find the position vector of $D$.", vec_(&w), ms![r"M1 $\overrightarrow{OD}=\overrightarrow{OA}+\overrightarrow{BC}$", t!(r"A1 $${ijk(&w)}$")]),
        p_("Find the size of angle $BAC$, to 1 decimal place.", num(ang).dp(1.0).unit("°"), ms![t!(r"M1 $AB=\sqrt{${p}}$, $AC=\sqrt{${q}}$ and $BC=\sqrt{${p + q - 2.0 * d}}$"), "M1 Uses the cosine rule", t!(r"A1 $${dp(ang, 1.0)}°$")]),
        p_("Find the area of the parallelogram, to 3 significant figures.", num(2.0 * area).sf(3.0), ms![t!(r"M1 $\sqrt{${p}}\times\sqrt{${q}}\times\sin${dp(ang, 1.0)}°$"), t!(r"A1 $${sf(2.0 * area, 3.0)}$")]),
        p_("The point $N$ on $AB$ is as close as possible to $C$. Find the fraction $AN:AB$, as a number.", num(frs(d, p)), ms![r"M1 $AN=AC\cos BAC$, because $CN$ is perpendicular to $AB$", t!(r"M1 $\frac{AN}{AB}=\frac{\sqrt{${q}}\cos BAC}{\sqrt{${p}}}$"), t!(r"A1 $${fr(d, p)}$")]),
    ], dot(&fc, &ab).abs() < 1e-9 && eq(hyp(&fc), far)).keep([a, b, c].iter().all(|x| x.iter().filter(|y| **y != 0.0).count() > 1) && w.iter().any(|x| *x != 0.0))
}

// ================================================================ Statistics and Mechanics, Year 2
fn normal(r: &mut Rng) -> Q {
    let (m, s) = (r.int(40.0, 90.0), r.int(4.0, 12.0)); let a = m - rnd(s * r.pick(&[0.6, 0.8, 1.1, 1.3])); let b = m + rnd(s * r.pick(&[0.4, 0.7, 0.9])); let c = b + r.int(2.0, 6.0); let (p1, p2) = (round(normCdf(a, m, s), 4.0), round(1.0 - normCdf(b, m, s), 4.0)); let (z1, z2) = (invPhi(p1), invPhi(1.0 - p2)); let sd = (b - a) / (z2 - z1); let mu = a - z1 * sd; let cond = (1.0 - normCdf(c, mu, sd)) / p2; let n = r.pick(&[5.0, 6.0, 8.0]); let k = 2.0; let bin = binPdf(n, cond, k); let u = r.pick(&["apples, in grams,", "salmon, in centimetres,", "batteries, in hours,"]); let what = if u.starts_with("app") { "masses" } else if u.starts_with("sal") { "lengths" } else { "lifetimes" };
    qs(t!(r"The ${what} of some ${u} are normally distributed. The probability of one below $${a}$ is $${p1}$, and the probability of one above $${b}$ is $${p2}$."), vec![
        p_("Find the mean and the standard deviation, each to 3 significant figures. Enter (mean, standard deviation).", pt(vals![round(mu, 2.0), round(sd, 2.0)]).tol(0.06), ms![t!(r"B1 $z=${dp(z1, 4.0)}$ and $z=${dp(z2, 4.0)}$"), t!(r"M1 $${a}-\mu=${dp(z1, 4.0)}\sigma$ and $${b}-\mu=${dp(z2, 4.0)}\sigma$"), t!(r"A1 $\mu=${sf(mu, 3.0)}$"), t!(r"A1 $\sigma=${sf(sd, 3.0)}$")]),
        p_(t!(r"One of them is above $${b}$. Find the probability that it is above $${c}$, to 3 significant figures."), num(cond).sf(3.0).tol(0.006), ms![t!(r"M1 $\frac{P(X>${c})}{P(X>${b})}$"), t!(r"A1 $\frac{${dp(cond * p2, 4.0)}}{${p2}}=${sf(cond, 3.0)}$")]),
        p_(t!(r"$${n}$ of those above $${b}$ are chosen at random. Find the probability that exactly 2 of them are above $${c}$."), num(bin).sf(3.0).tol(0.01), ms![t!(r"M1 $B(${n},${sf(cond, 3.0)})$"), t!(r"A1 $${sf(bin, 3.0)}$")]),
    ], eq_tol(mu, m, 0.01) && eq_tol(sd, s, 0.02))
}
fn bayes(r: &mut Rng) -> Q {
    let p = r.pick(&[0.01, 0.02, 0.03, 0.04, 0.05]); let s: f64 = r.pick(&[0.9, 0.92, 0.95, 0.96, 0.98]); let f: f64 = r.pick(&[0.03, 0.04, 0.05, 0.08, 0.1]); let post = |n: i32| -> f64 { p * s.powi(n) / (p * s.powi(n) + (1.0 - p) * f.powi(n)) }; let mix = p * s * (1.0 - s) / (p * s * (1.0 - s) + (1.0 - p) * f * (1.0 - f)); let n = (1..20).find(|n| post(*n) > 0.999).unwrap(); if n < 3 || (post(n - 1) - 0.999).abs() < 2e-4 { return Q::retry(); }
    qs(t!(r"$${nm(100.0 * p)}\%$ of a population have a disease. A test comes out positive for $${nm(100.0 * s)}\%$ of the people who have it, and also for $${nm(100.0 * f)}\%$ of the people who do not. For any one person, repeated tests are independent of each other."), vec![
        p_("Someone chosen at random tests positive. Find the probability that they have the disease, to 3 significant figures.", num(post(1)).sf(3.0), ms![t!(r"M1 $P(\text{positive})=${p}\times${s}+${nm(1.0 - p)}\times${f}=${nm(p * s + (1.0 - p) * f)}$"), t!(r"M1 $\frac{${nm(p * s)}}{${nm(p * s + (1.0 - p) * f)}}$"), t!(r"A1 $${sf(post(1), 3.0)}$")]),
        p_("Someone else is tested twice, with one positive and one negative result. Find the probability that they have the disease, to 3 significant figures.", num(mix).sf(3.0), ms![t!(r"M1 $\frac{${p}\times${s}\times${nm(1.0 - s)}}{${p}\times${s}\times${nm(1.0 - s)}+${nm(1.0 - p)}\times${f}\times${nm(1.0 - f)}}$. The order gives both parts the same factor of 2"), t!(r"A1 $${sf(mix, 3.0)}$")]),
        p_(t!(r"Find the least number of positive tests in a row, with no negatives, that makes it more than $99.9\%$ certain that someone has the disease."), num(n as f64), ms![t!(r"M1 $\frac{${p}\times${s}^n}{${p}\times${s}^n+${nm(1.0 - p)}\times${f}^n}>0.999$"), t!(r"M1 $\left(\frac{${s}}{${f}}\right)^n>999\times\frac{${nm(1.0 - p)}}{${p}}$"), t!(r"A1 $n=${n as f64}$")]),
    ], post(n - 1) <= 0.999)
}
fn walls(r: &mut Rng) -> Q {
    let (tn, td) = r.pick(&[(3.0, 4.0), (1.0, 1.0), (4.0, 3.0), (2.0, 1.0), (1.0, 2.0), (3.0, 2.0)]); let t = tn / td; let q = r.int(8.0, 24.0) * 5.0; let y = move |x: f64| t * x * (1.0 - x / q); let (x1, x2) = r.until(|r| (r.int(2.0, 14.0) * q / 20.0, r.int(6.0, 19.0) * q / 20.0), |x| x.1 > x.0); let (y1, y2) = (y(x1), y(x2)); if [x1, x2, y1, y2].iter().any(|v| !eq(round(*v, 1.0), *v)) || y1 == y2 { return Q::retry(); } let u = (G * q * (1.0 + t * t) / (2.0 * t)).sqrt(); let top = t * q / 4.0;
    qs(t!(r"A ball is hit from a point $O$ on horizontal ground with speed $u$ ${MS} at an angle $\alpha$ above the horizontal. It only just clears two thin vertical walls. The first is $${nm(y1)}$ m high and $${nm(x1)}$ m from $O$, and the second is $${nm(y2)}$ m high and $${nm(x2)}$ m from $O$. The ball is a particle moving freely under gravity, and $g=9.8$ ${MSS}."), vec![
        p_(r"Find $\tan\alpha$.", num(frs(tn, td)), ms![r"M1 $y=x\tan\alpha-\frac{gx^2}{2u^2\cos^2\alpha}$, by eliminating $t$", t!(r"A1 With $k=\frac{g}{2u^2\cos^2\alpha}$: $${nm(y1)}=${nm(x1)}\tan\alpha-${nm(x1 * x1)}k$ and $${nm(y2)}=${nm(x2)}\tan\alpha-${nm(x2 * x2)}k$"), "M1 Eliminates $k$", t!(r"A1 $\tan\alpha=${fr(tn, td)}$")]),
        p_("Find $u$, to 3 significant figures.", mech(u, MS), ms![t!(r"M1 $k=${sf(t / q, 3.0)}$ and $\frac{1}{\cos^2\alpha}=1+\tan^2\alpha=${fr(td * td + tn * tn, td * td)}$"), t!(r"A1 $u=${sf(u, 3.0)}$")]),
        p_("Find the greatest height of the ball above the ground.", mech(top, "m"), ms![t!(r"M1 It lands $${q}$ m from $O$, so it is highest $${nm(q / 2.0)}$ m from $O$, or uses $\frac{u^2\sin^2\alpha}{2g}$"), t!(r"A1 $${sf(top, 3.0)}$ m")]),
    ], eq((u * u * (t / (1.0 + t * t).sqrt()).powi(2)) / (2.0 * G), top))
}
fn slope(r: &mut Rng) -> Q {
    let (a, b, c) = r.pick(&TRI); let (s, k) = (a / c, b / c); let m = r.int(2.0, 12.0); let mu = r.pick(&[0.1, 0.15, 0.2, 0.25, 0.3, 0.4]); if mu >= 0.8 * a / b { return Q::retry(); } let (lo, hi) = (m * G * (s - mu * k) / (k + mu * s), m * G * (s + mu * k) / (k - mu * s)); let acc = G * (s - mu * k); let n1 = m * G * k + hi * s;
    qs(t!(r"A box of mass $${m}$ kg is on a rough plane inclined at $\alpha$ to the horizontal, where $\tan\alpha=${fr(a, b)}$. The coefficient of friction is $${mu}$. A **horizontal** force of $P$ newtons, in the vertical plane of a line of greatest slope, pushes the box into the slope and holds it at rest. Take $g=9.8$ ${MSS}.").replace("**", ""), vec![
        p_("Find the least possible value of $P$.", mech(lo, "N"), ms!["M1 At the least value the box is about to slip down, so friction acts up the slope", t!(r"M1 Perpendicular to the plane: $R=${m}g\cos\alpha+P\sin\alpha$"), t!(r"M1 Along the plane: $P\cos\alpha+${mu}R=${m}g\sin\alpha$"), t!(r"A1 $P=${sf(lo, 3.0)}$")]),
        p_("Find the greatest possible value of $P$.", mech(hi, "N"), ms![t!(r"M1 Friction now acts down the slope: $P\cos\alpha=${m}g\sin\alpha+${mu}R$"), t!(r"A1 $P=${sf(hi, 3.0)}$")]),
        p_("The force is removed. Find the acceleration of the box down the plane.", mech(acc, MSS), ms![t!(r"M1 $R$ is now only $${m}g\cos\alpha$: $${m}g\sin\alpha-${mu}\times${m}g\cos\alpha=${m}a$"), t!(r"A1 $a=${sf(acc, 3.0)}$")]),
    ], eq(hi * k, m * G * s + mu * n1) && lo > 0.0 && lo < hi)
}
fn ladder(r: &mut Rng) -> Q {
    let (m, big) = (r.int(8.0, 24.0), r.int(50.0, 90.0)); let mu = r.pick(&[0.25, 0.3, 0.35, 0.4, 0.45, 0.5]); let (tn, td) = r.pick(&[(2.0, 1.0), (3.0, 2.0), (4.0, 3.0), (5.0, 2.0), (12.0, 5.0)]); let t = tn / td; let f = (mu * (m + big) * t - m / 2.0) / big; let k = (m / 2.0 + big) / (mu * t) - m - big; if !(0.15..0.92).contains(&f) || k < 3.0 { return Q::retry(); }
    qs(t!(r"A uniform ladder of mass $${m}$ kg rests with one end on rough horizontal ground, where the coefficient of friction is $${mu}$, and the other against a smooth vertical wall. It makes an angle $\theta$ with the ground, where $\tan\theta=${fr(tn, td)}$. A person of mass $${big}$ kg, modelled as a particle, climbs slowly up it."), vec![
        p_("Find what fraction of the ladder's length they have climbed when it starts to slip. Give your answer as a decimal to 3 significant figures.", num(f).sf(3.0), ms![t!(r"M1 Vertically: $R=${m}g+${big}g=${m + big}g$"), t!(r"M1 Horizontally: the push of the wall is $F=${mu}\times${m + big}g$"), t!(r"M1 Moments about the foot, with length $L$ and the person $xL$ up: $FL\sin\theta=${m}g\times\frac{L}{2}\cos\theta+${big}g\times xL\cos\theta$"), t!(r"A1 $${nm(mu * (m + big))}\tan\theta=${m / 2.0}+${big}x$"), t!(r"A1 $x=${sf(f, 3.0)}$")]),
        p_("Find the least mass that must be placed on the foot of the ladder so that they can climb to the top.", mech(k, "kg"), ms![t!(r"M1 With a mass $M$ at the foot, $R=(${m + big}+M)g$, and $M$ has no moment about the foot"), t!(r"M1 $${mu}(${m + big}+M)\tan\theta=${m / 2.0}+${big}$"), t!(r"A1 $M=${sf(k, 3.0)}$ kg")]),
    ], eq(mu * (m + big + k) * t, m / 2.0 + big) && eq(mu * (m + big) * t, m / 2.0 + big * f))
}
fn collide(r: &mut Rng) -> Q {
    // two particles whose position vectors change with time: closest approach, by completing the square
    let v = |r: &mut Rng, n: f64| [r.int(-n, n), r.int(-n, n)]; let (a, b, u, w) = (v(r, 12.0), v(r, 12.0), v(r, 5.0), v(r, 5.0)); let d = [b[0] - a[0], b[1] - a[1]]; let z = [w[0] - u[0], w[1] - u[1]]; let zz = dot(&z, &z); let t = -dot(&d, &z) / zz; if zz < 5.0 || !(1.0..12.0).contains(&t) || !eq(round(t, 2.0), t) { return Q::retry(); } let c2 = dot(&d, &d); let m2 = c2 - zz * t * t; if m2 < 4.0 || [a, b, u, w].iter().any(|x| x[0] == 0.0 || x[1] == 0.0) { return Q::retry(); } let bear = { let x = z[0].atan2(z[1]).to_degrees(); if x < 0.0 { x + 360.0 } else { x } };
    qs(t!(r"Boats $A$ and $B$ leave points with position vectors $(${ijk(&a)})$ km and $(${ijk(&b)})$ km at noon, with constant velocities $(${ijk(&u)})$ km h⁻¹ and $(${ijk(&w)})$ km h⁻¹. $\mathbf{i}$ is east and $\mathbf{j}$ is north."), vec![
        p_("Find, in terms of $t$, the square of the distance between them $t$ hours after noon.", expr(format!("{zz}t^2+({})t+{c2}", 2.0 * dot(&d, &z))).vars(&["t"]).pre("d^2=").show(poly_in(&[zz, 2.0 * dot(&d, &z), c2], "t")), ms![t!(r#"M1 $\overrightarrow{AB}=(${poly_in(&[z[0], d[0]], "t")})\mathbf{i}+(${poly_in(&[z[1], d[1]], "t")})\mathbf{j}$"#), "M1 Adds the squares of the components", t!(r#"A1 $d^2=${poly_in(&[zz, 2.0 * dot(&d, &z), c2], "t")}$"#)]),
        p_("Find how close to each other they get, in km to 3 significant figures.", num(m2.sqrt()).sf(3.0), ms![t!(r"M1 $\frac{d(d^2)}{dt}=0$, or completes the square: $t=${nm(t)}$"), t!(r"A1 $d=\sqrt{${nm(m2)}}=${sf(m2.sqrt(), 3.0)}$ km")]),
        p_("Find the bearing on which $B$ appears to be moving to someone on $A$, to the nearest degree.", num(bear).dp(0.0).unit("°"), ms![t!(r"M1 The velocity of $B$ relative to $A$ is $${ijk(&z)}$"), t!(r"A1 $${pad(&dp(bear, 0.0), 3, '0')}°$")]),
    ], (0..200).all(|i| { let s = i as f64 / 10.0; (d[0] + z[0] * s).powi(2) + (d[1] + z[1] * s).powi(2) >= m2 - 1e-9 }))
}

pub const LIST: &[T] = &[T("dth-pos", 4, 'e', pos), T("dth-tan2", 4, 'e', tan2), T("dth-logs", 4, 'e', logs), T("dth-cubic", 4, 'e', cubic), T("dth-sphere", 4, 'e', sphere), T("dth-trig", 4, 'e', trig2), T("dth-cross", 4, 'e', cross), T("dth-region", 4, 'e', region), T("dth-chase", 4, 'e', chase), T("dth-pulley", 4, 'e', pulley), T("dth-there", 4, 'e', there), T("dth-mod", 4, 'e', modk), T("dth-apgp", 4, 'e', apgp), T("dth-bino", 4, 'e', bino), T("dth-rform", 4, 'e', rform), T("dth-tan3", 4, 'e', tan3), T("dth-loop", 4, 'e', loopy), T("dth-parts", 4, 'e', parts), T("dth-root", 4, 'e', rootsub), T("dth-fish", 4, 'e', logistic), T("dth-ellipse", 4, 'e', ellipse), T("dth-cone", 4, 'e', cone), T("dth-space", 4, 'e', space), T("dth-normal", 4, 'e', normal), T("dth-bayes", 4, 'e', bayes), T("dth-walls", 4, 'e', walls), T("dth-slope", 4, 'e', slope), T("dth-ladder", 4, 'e', ladder), T("dth-boats", 4, 'e', collide)];
pub const HOME: &[(&str, &str)] = &[("dth-pos", "p1-3"), ("dth-tan2", "p1-6"), ("dth-logs", "p1-14"), ("dth-cubic", "p1-13"), ("dth-sphere", "p1-12"), ("dth-trig", "p1-10"), ("dth-cross", "p1-11"), ("dth-region", "s1-7"), ("dth-chase", "s1-9"), ("dth-pulley", "s1-10"), ("dth-there", "s1-11"), ("dth-mod", "p2-2"), ("dth-apgp", "p2-3"), ("dth-bino", "p2-4"), ("dth-rform", "p2-7"), ("dth-tan3", "p2-7"), ("dth-loop", "p2-11"), ("dth-parts", "p2-11"), ("dth-root", "p2-11"), ("dth-fish", "p2-11"), ("dth-ellipse", "p2-9"), ("dth-cone", "p2-9"), ("dth-space", "p2-12"), ("dth-normal", "s2-3"), ("dth-bayes", "s2-2"), ("dth-walls", "s2-6"), ("dth-slope", "s2-7"), ("dth-ladder", "s2-7"), ("dth-boats", "s2-8")];
