//! Statistics and Mechanics Year 2: questions for textbook sections the first bank missed.
use super::*;
use super::y1app::facts;

// ================================================================ 1 Regression, correlation and hypothesis testing
fn reg_exp(r: &mut Rng) -> Q {
    let (c, d) = (r.int(60.0, 240.0) / 100.0, r.int(3.0, 25.0) / 100.0); let (k, b) = (10f64.powf(c), 10f64.powf(d)); let x = r.int(3.0, 9.0); let y = 10f64.powf(c + d * x); let who = r.pick(&["bacteria in a culture", "views of a video, in thousands,", "cells in a sample", "insects in a colony"]);
    qs(t!(r"The number, $y$, of ${who} is recorded $x$ hours after a study begins, for $0\le x\le 10$. The data are coded using $Y=\log_{10}y$, and the regression line of $Y$ on $x$ is $Y=${nm(c)}+${nm(d)}x$. The model is $y=kb^x$."), vec![
        p_("Find the value of $k$, to 3 significant figures.", num(k).sf(3.0).pre("k="), ms![t!(r"M1 $\log_{10}k=${nm(c)}$"), t!("A1 $k=10^{${nm(c)}}=${sf(k, 3.0)}$")]),
        p_("Find the value of $b$, to 3 significant figures.", num(b).sf(3.0).pre("b="), ms![t!(r"B1 $b=10^{${nm(d)}}=${sf(b, 3.0)}$")]),
        p_(t!("Estimate $y$ when $x=${x}$, to 2 significant figures."), num(y).tol(y * 0.02).show(sf(y, 2.0)), ms![t!(r"M1 $\log_{10}y=${nm(c)}+${nm(d)}\times ${x}=${nm(c + d * x)}$"), t!("A1 $${sf(y, 2.0)}$")]),
        p_("What does $b$ represent?", mcq(r, "The number is multiplied by $b$ each hour", ms!["The number goes up by $b$ each hour", "The number at the start", "The number after one hour"]), ms!["B1 The factor by which the number grows each hour"])], eq(k * pw(b, x), y))
}
// ================================================================ 2 Conditional probability
fn cpr_set(r: &mut Rng) -> Q {
    let [a, b, c, d] = [r.int(4.0, 20.0), r.int(3.0, 15.0), r.int(4.0, 20.0), r.int(2.0, 15.0)]; let n = a + b + c + d; let (x, s, k) = r.pick(&[(r"A\cap B'", 0, "in $A$ but not in $B$"), (r"A'\cap B", 1, "in $B$ but not in $A$"), (r"(A\cup B)'", 2, "in neither $A$ nor $B$"), (r"A\cap B", 3, "in both $A$ and $B$")]); let names = [r"$A\cap B'$", r"$A'\cap B$", r"$(A\cup B)'$", r"$A\cap B$"]; let w: Vec<String> = (0..4).filter(|i| *i != s).map(|i| names[i].to_string()).collect(); let _ = x;
    qs(t!(r#"The Venn diagram shows the number of outcomes in two events, $A$ and $B$.${dia::venn(["A", "B"], [&js(a), &js(b), &js(c), &js(d)])} An outcome is chosen at random."#), vec![
        p_(t!("Which set contains the outcomes that are ${k}?"), mcq(r, names[s], w), ms![t!("B1 ${names[s]}")]),
        p_(r"Find $P(A\cap B')$.", num(frs(a, n)), ms![t!("B1 $${fr(a, n)}$")]),
        p_(r"Find $P(A'\cup B)$.", num(frs(n - a, n)), ms!["M1 Everything except the outcomes in $A$ only", t!("A1 $${fr(n - a, n)}$")]),
        p_(r"Find $P(A\,|\,B)$.", num(frs(b, b + c)), ms![t!(r"M1 Restricts to the ${b + c} outcomes in $B$"), t!("A1 $${fr(b, b + c)}$")]).traps(traps![(frs(b, n), "Divide by the number in B, not by the total."), (frs(b, a + b), "That is P(B | A).")])], eq(a / n + (n - a) / n, 1.0))
}
fn cpr_form(r: &mut Rng) -> Q {
    let (a, g, b) = r.until(|r| (r.pick(&[0.2, 0.25, 0.4, 0.5, 0.6]), 5.0 * r.int(4.0, 16.0) / 100.0, 5.0 * r.int(5.0, 15.0) / 100.0), |&(a, g, b)| { let i = a * g; i < b - 0.03 && a + b - i < 0.97 }); let i = a * g; let u = a + b - i; let ind = (g - b).abs() < 1e-9;
    qs(t!(r"$A$ and $B$ are events with $P(A)=${nm(a)}$, $P(B)=${nm(b)}$ and $P(B\,|\,A)=${nm(g)}$."), vec![
        p_(r"Find $P(A\cap B)$.", num(round(i, 8.0)), ms![t!(r"B1 $${nm(a)}\times ${nm(g)}=${nm(i)}$")]),
        p_(r"Find $P(A\cup B)$.", num(round(u, 8.0)), ms![t!("M1 $${nm(a)}+${nm(b)}-${nm(i)}$"), t!("A1 $${nm(u)}$")]),
        p_(r"Find $P(A\,|\,B)$, to 3 significant figures.", num(i / b).tol(i / b * 0.006).show(sf(i / b, 3.0)), ms![t!(r"M1 $\frac{${nm(i)}}{${nm(b)}}$"), t!("A1 $${sf(i / b, 3.0)}$")]),
        p_("Are $A$ and $B$ independent?", mcq(r, if ind { r"Yes, because $P(B\,|\,A)=P(B)$" } else { r"No, because $P(B\,|\,A)\ne P(B)$" }, ms![if ind { r"No, because $P(A\cap B)\ne 0$" } else { r"Yes, because $P(A\cap B)\ne 0$" }, if ind { r"No, because $P(A)\ne P(B)$" } else { r"No, because $P(A\cup B)<1$" }]), ms![t!(r#"B1 $P(B\,|\,A)=${nm(g)}$ and $P(B)=${nm(b)}$, which are ${if ind { "equal" } else { "different" }}"#)])], ind == ((a * b - i).abs() < 1e-9))
}
// ================================================================ 3 The normal distribution
fn nor_shape(r: &mut Rng) -> Q {
    let (m, s) = (r.int(20.0, 90.0), r.int(2.0, 9.0)); let k = r.pick(&[1.0, 2.0]); let p = if k == 1.0 { 68.0 } else { 95.0 };
    let mut v = vec![p_("Write down the mean and the standard deviation of $X$. Enter (mean, standard deviation).", pt(vals![m, s]), ms![t!(r"B1 Mean ${m} and standard deviation $\sqrt{${s * s}}=${s}$")]).traps(traps![(t!("${m},${s * s}"), "The second number in the brackets is the variance: take its square root.")]),
        p_(t!("Approximately what percentage of values lie between $${m - k * s}$ and $${m + k * s}$?"), num(p).tol(0.6).unit("%"), ms![t!("B1 Within ${k} standard deviation${if k > 1.0 { 's' } else { ' ' }} of the mean: about ${p}%").replace("deviation  ", "deviation ")]),
        p_("Find the $x$-coordinates of the points of inflection of the normal curve.", set(vals![m - s, m + s]), ms![t!(r"B1 $\mu\pm\sigma$: $${m - s}$ and $${m + s}$")])];
    v.extend(facts(r, &[("What is the total area under a normal distribution curve?", "1", &["0.5", "The mean", "The standard deviation"], "1, because the probabilities add up to 1"), ("$X$ has a normal distribution. What is $P(X=20)$?", "0", &["0.5", "It depends on the mean", "1"], "0: for a continuous variable, only ranges of values have a probability above zero"), ("Which is true of a normal distribution?", "The mean, median and mode are equal", &["The mean is greater than the median", "It has two modes", "It takes only whole-number values"], "It is symmetrical, so the mean, median and mode are the same"), ("Which of these could be modelled by a normal distribution?", "The heights of adult women in a town", &["The score on a fair dice", "The number of heads in two tosses of a coin", "The day of the week on which people are born"], "Heights are continuous and cluster symmetrically around a mean")], 1));
    qs(t!(r"$X\sim N(${m},\,${s * s})$"), v, (normCdf(m + k * s, m, s) - normCdf(m - k * s, m, s) - p / 100.0).abs() < 0.006)
}
fn nor_inv(r: &mut Rng) -> Q {
    let (m, s) = (r.int(30.0, 200.0), r.int(3.0, 20.0)); let (p, q) = (r.pick(&[0.2, 0.3, 0.75, 0.9, 0.95]), r.pick(&[0.05, 0.15, 0.4, 0.6, 0.7])); let (a, b) = (m + s * invPhi(p), m + s * invPhi(1.0 - q)); let w = r.pick(&[0.5, 0.6, 0.8, 0.9]); let c = s * invPhi(0.5 + w / 2.0); let n = |v: f64| num(v).tol(v.abs() * 0.006).show(sf(v, 3.0)); if c >= m { return Q::retry(); }
    qs(t!(r"The random variable $X\sim N(${m},\,${s}^2)$. Give each answer to 3 significant figures."), vec![
        p_(t!("Find the value of $a$ such that $P(X<a)=${p}$."), n(a).pre("a="), ms![t!("B1 $a=${sf(a, 3.0)}$")]),
        p_(t!("Find the value of $b$ such that $P(X>b)=${q}$."), n(b).pre("b="), ms![t!("M1 Uses $P(X<b)=${nm(1.0 - q)}$"), t!("A1 $b=${sf(b, 3.0)}$")]).traps(traps![(m + s * invPhi(q), "The area to the left of b is one minus this probability.")]),
        p_(t!("Find the value of $c$ such that $P(${m}-c<X<${m}+c)=${w}$."), num(c).tol(c * 0.006).show(sf(c, 3.0)).pre("c="), ms![t!("M1 By symmetry, $P(X<${m}+c)=${nm(0.5 + w / 2.0)}$"), t!("A1 $c=${sf(c, 3.0)}$")])], eq(normCdf(a, m, s), p) && eq(normCdf(b, m, s), 1.0 - q) && eq(normCdf(m + c, m, s) - normCdf(m - c, m, s), w))
}
fn nor_z(r: &mut Rng) -> Q {
    let (m, s) = (r.int(20.0, 90.0), r.pick(&[2.0, 4.0, 5.0, 8.0, 10.0])); let z = r.int(2.0, 22.0) / 10.0; let z = if r.bool() { z } else { -z }; let x = m + s * z; let (a, b) = (r.int(3.0, 18.0) / 10.0, r.int(5.0, 22.0) / 10.0); let p1 = Phi(a); let p2 = Phi(b) - Phi(-a); let q = r.pick(&[0.6, 0.7, 0.85, 0.99]); let zz = invPhi(q);
    qs(t!(r"The random variable $X\sim N(${m},\,${s}^2)$ and $Z$ is the standard normal variable, $Z\sim N(0,\,1^2)$."), vec![
        p_(t!("The value $x=${nm(x)}$ corresponds to the value $z$ of $Z$. Find $z$."), num(round(z, 4.0)).pre("z="), ms![t!(r"M1 $z=\frac{${nm(x)}-${m}}{${s}}$"), t!("A1 $z=${nm(z)}$")]).traps(traps![((x - m) / s / s, "Divide by the standard deviation, not the variance.")]),
        p_(t!("Find $P(Z<${a})$, to 4 decimal places."), num(p1).tol(0.0002).show(dp(p1, 4.0)), ms![t!("B1 $${dp(p1, 4.0)}$")]),
        p_(t!("Find $P(-${a}<Z<${b})$, to 4 decimal places."), num(p2).tol(0.0003).show(dp(p2, 4.0)), ms![t!("M1 $P(Z<${b})-P(Z<-${a})$"), t!("A1 $${dp(p2, 4.0)}$")]),
        p_(t!("Find the value of $z$ for which $P(Z<z)=${q}$, to 4 decimal places."), num(zz).tol(0.0006).show(dp(zz, 4.0)).pre("z="), ms![t!("B1 $z=${dp(zz, 4.0)}$")])], eq(Phi(zz), q) && eq(1.0 - Phi(-a), p1))
}
// ================================================================ 4 Moments
fn mom_one(r: &mut Rng) -> Q {
    let (f, d) = (r.int(5.0, 40.0), r.int(5.0, 45.0) / 10.0); let (f2, d2, th) = (r.int(5.0, 40.0), r.int(2.0, 9.0), 5.0 * r.int(4.0, 15.0)); let m2 = f2 * d2 * dsin(th); let (f3, m3) = (r.int(4.0, 25.0), 0.0); let d3 = r.int(2.0, 12.0) / 2.0; let _ = m3;
    qs("These questions are about the moment of a force about a point $P$.", vec![
        p_(t!("A force of ${f} N acts at a perpendicular distance of ${nm(d)} m from $P$. Find the magnitude of its moment about $P$."), num(round(f * d, 6.0)).unit("N m"), ms![t!(r"B1 $${f}\times ${nm(d)}=${nm(f * d)}$ N m")]),
        p_(t!("A rod $PQ$ has length ${d2} m. A force of ${f2} N acts at $Q$, at an angle of ${th}° to the rod. Find the magnitude of its moment about $P$, to 3 significant figures."), num(m2).sf(3.0).unit("N m"), ms![t!(r"M1 Perpendicular distance $=${d2}\sin ${th}°$"), t!("A1 $${sf(m2, 3.0)}$ N m")]).traps(traps![(f2 * d2, "Use the perpendicular distance from P to the line of the force."), (f2 * d2 * dcos(th), "Use sine: the perpendicular distance is opposite the angle.")]),
        p_(t!("A force of ${f3} N has a moment of ${nm(f3 * d3)} N m about $P$. Find the perpendicular distance from $P$ to the line of action of the force."), num(d3).unit("m"), ms![t!(r"B1 $\frac{${nm(f3 * d3)}}{${f3}}=${d3}$ m")])], f * d != 0.0 && eq(hyp(&[f2 * dsin(th), f2 * dcos(th)]), f2))
}
fn mom_res(r: &mut Rng) -> Q {
    let (l, p) = (r.int(6.0, 10.0), r.int(2.0, 4.0)); let [f1, f2, f3] = [r.int(4.0, 25.0), r.int(4.0, 25.0), r.int(4.0, 25.0)]; let e = r.int(1.0, l - p - 1.0); let m = f2 * e + f3 * (l - p) - f1 * p; if m == 0.0 { return Q::retry(); } let cw = m > 0.0; let w = -m / p; let _ = w;
    qs(t!(r#"A light rod $AB$ of length ${l} m can turn about a fixed point $P$ on the rod, where $AP=${p}$ m. Forces of ${f1} N at $A$, ${f2} N at $C$ and ${f3} N at $B$ act vertically downwards, where $PC=${e}$ m and $C$ is between $P$ and $B$.${dia::beam(l, &[(p, 's', "P".to_string()), (0.0, 'l', t!("${f1} N")), (p + e, 'l', t!("${f2} N")), (l, 'l', t!("${f3} N"))])}"#), vec![
        p_(t!("Find the magnitude of the moment of the ${f1} N force about $P$."), num(f1 * p).unit("N m"), ms![t!(r"B1 $${f1}\times ${p}=${f1 * p}$ N m anticlockwise")]),
        p_("Find the magnitude of the resultant moment about $P$.", num(m.abs()).unit("N m"), ms![t!(r"M1 Clockwise: $${f2}\times ${e}+${f3}\times ${l - p}=${f2 * e + f3 * (l - p)}$ N m"), t!("A1 $|${f2 * e + f3 * (l - p)}-${f1 * p}|=${m.abs()}$ N m")]),
        p_("In which direction does the rod start to turn?", mc(ms!["Clockwise", "Anticlockwise"], if cw { 0.0 } else { 1.0 }), ms![t!(r#"B1 ${if cw { "Clockwise" } else { "Anticlockwise" }}"#)])], l - p > e && eq(f1 * -p + f2 * e + f3 * (l - p), m))
}
fn mom_tilt(r: &mut Rng) -> Q {
    let (l, c, d, m) = r.until(|r| (2.0 * r.int(3.0, 6.0), r.int(1.0, 2.0), r.int(1.0, 3.0), 2.0 * r.int(5.0, 20.0)), |&(l, c, d, _)| l / 2.0 > d + 0.5 && l - c - d > 2.0 && l / 2.0 > c); let k = m * (l / 2.0 - d) / d; let ka = m * (l / 2.0 - c) / c; let rd = (m + k) * G; if !is_int(k * 2.0) || !is_int(ka * 2.0) { return Q::retry(); }
    qs(t!(r#"A uniform beam $AB$, of length ${l} m and mass ${m} kg, rests horizontally on supports at $C$ and $D$, where $AC=${c}$ m and $DB=${d}$ m.${dia::beam(l, &[(c, 's', "C".to_string()), (l - d, 's', "D".to_string()), (l / 2.0, 'w', t!("${m}g"))])}"#), vec![
        p_("A particle placed at $B$ makes the beam on the point of tilting about $D$. What is the reaction at $C$?", num(0.0).unit("N"), ms!["B1 0 N: the beam is about to lift off the support at $C$"]),
        p_("Find the mass of this particle.", num(k).unit("kg"), ms![t!(r"M1 Moments about $D$: $${m}g\times ${nm(l / 2.0 - d)}=mg\times ${d}$"), t!("A1 $${nm(k)}$ kg")]),
        p_("Find the reaction at $D$ in this position, taking $g=9.8$ m s⁻².", mech(rd, "N"), ms![t!("M1 $R=${m}g+${nm(k)}g$"), t!("A1 $${sf(rd, 3.0)}$ N")]),
        p_("The particle is removed, and another is placed at $A$ instead. Find its greatest mass if the beam is not to tilt.", num(ka).unit("kg"), ms![t!(r"M1 Moments about $C$: $${m}g\times ${nm(l / 2.0 - c)}=mg\times ${c}$"), t!("A1 $${nm(ka)}$ kg")])], eq(rd * (l - d), m * G * l / 2.0 + k * G * l) && eq((m + ka) * G * c, m * G * l / 2.0))
}
// ================================================================ 5, 7 Forces and applications
fn res_comp(r: &mut Rng) -> Q {
    let (p, a, q) = (r.int(8.0, 60.0), r.int(15.0, 75.0), r.int(5.0, 30.0)); let (x, y) = (p * dcos(a), p * dsin(a)); let h = x - q; if h.abs() < 1.0 { return Q::retry(); } let rs = hyp(&[h, y]);
    qs(t!(r#"Two forces act on a particle: ${p} N at ${a}° above the horizontal to the right, and ${q} N horizontally to the left.${dia::forces(&[(a, t!("${p} N")), (180.0, t!("${q} N"))])}"#), vec![
        p_(t!("Find the horizontal component of the ${p} N force, to 3 significant figures."), num(x).sf(3.0).unit("N"), ms![t!(r"B1 $${p}\cos ${a}°=${sf(x, 3.0)}$ N")]).traps(traps![(y, "That is the vertical component: use cosine for the component next to the angle.")]),
        p_(t!("Find the vertical component of the ${p} N force, to 3 significant figures."), num(y).sf(3.0).unit("N"), ms![t!(r"B1 $${p}\sin ${a}°=${sf(y, 3.0)}$ N")]),
        p_("Find the magnitude of the resultant of the two forces, to 3 significant figures.", num(rs).tol(rs * 0.008).show(sf(rs, 3.0)).unit("N"), ms![t!(r"M1 Horizontal total $${p}\cos ${a}°-${q}=${sf(h, 3.0)}$ N"), t!(r"M1 $\sqrt{(${sf(h, 3.0)})^2+${sf(y, 3.0)}^2}$"), t!("A1 $${sf(rs, 3.0)}$ N")])], eq(rs * rs, p * p + q * q - 2.0 * p * q * dcos(a)))
}
fn inc_smooth(r: &mut Rng) -> Q {
    let (m, a, d) = (r.int(2.0, 12.0), 5.0 * r.int(3.0, 9.0), r.int(2.0, 8.0)); let acc = G * dsin(a); let v = (2.0 * acc * d).sqrt(); let rr = m * G * dcos(a);
    qs(t!(r#"A particle of mass ${m} kg slides from rest down a smooth plane inclined at ${a}° to the horizontal. Take $g=9.8$ m s⁻².${dia::slope(dtan(a), &t!("${m} kg"), false)}"#), vec![
        p_("Find the normal reaction of the plane on the particle.", mech(rr, "N"), ms![t!(r"M1 Perpendicular to the plane: $R=${m}g\cos ${a}°$"), t!("A1 $${sf(rr, 3.0)}$ N")]).traps(traps![(m * G, "The plane is sloping, so resolve the weight perpendicular to it.")]),
        p_("Find the acceleration of the particle.", mech(acc, "m s⁻²"), ms![t!(r"M1 Down the plane: $${m}g\sin ${a}°=${m}a$"), t!("A1 $${sf(acc, 3.0)}$ m s⁻²")]),
        p_(t!("Find the speed of the particle when it has moved ${d} m."), mech(v, "m s⁻¹"), ms![t!(r"M1 $v^2=2\times ${sf(acc, 3.0)}\times ${d}$"), t!("A1 $${sf(v, 3.0)}$ m s⁻¹")]),
        p_("If the mass of the particle were doubled, what would happen to its acceleration?", mcq(r, "It would stay the same", ms!["It would double", "It would halve"]), ms![r"B1 It stays the same: $a=g\sin\alpha$ does not depend on the mass"])], eq(0.5 * m * v * v, m * G * d * dsin(a)))
}
fn sta_mod(r: &mut Rng) -> Q {
    let (m, a) = (r.int(2.0, 15.0), 5.0 * r.int(3.0, 11.0)); let (p, n, h) = (m * G * dsin(a), m * G * dcos(a), m * G * dtan(a));
    qs(t!(r"A box of mass ${m} kg is held at rest on a smooth plane inclined at ${a}° to the horizontal by a light rope parallel to the plane. The box is modelled as a particle. Take $g=9.8$ m s⁻²."), vec![
        p_("Find the tension in the rope.", mech(p, "N"), ms![t!(r"M1 Along the plane: $T=${m}g\sin ${a}°$"), t!("A1 $${sf(p, 3.0)}$ N")]),
        p_("Find the normal reaction of the plane on the box.", mech(n, "N"), ms![t!(r"M1 Perpendicular to the plane: $R=${m}g\cos ${a}°$"), t!("A1 $${sf(n, 3.0)}$ N")]),
        p_("The rope is replaced by a horizontal force that keeps the box at rest. Find the magnitude of this force.", mech(h, "N"), ms![t!(r"M1 Along the plane: $H\cos ${a}°=${m}g\sin ${a}°$"), t!(r"A1 $H=${m}g\tan ${a}°=${sf(h, 3.0)}$ N")]),
        p_("State how you have used the modelling assumption that the rope is light.", written(), ms!["B1 Its weight is ignored, so the tension is the same all along the rope"])], eq(hyp(&[p, n]), m * G) && eq(h * dcos(a), p))
}
fn sta_fric(r: &mut Rng) -> Q {
    let (m, a, mu) = r.until(|r| (r.int(2.0, 15.0), 5.0 * r.int(4.0, 10.0), r.int(10.0, 45.0) / 100.0), |&(_, a, mu)| mu < dtan(a) - 0.12); let n = m * G * dcos(a); let (lo, hi) = (m * G * dsin(a) - mu * n, m * G * dsin(a) + mu * n);
    qs(t!(r"A particle of mass ${m} kg rests in equilibrium on a rough plane inclined at ${a}° to the horizontal. The coefficient of friction is ${nm(mu)}. A force of magnitude $P$ N acts on the particle up the plane, parallel to it. Take $g=9.8$ m s⁻²."), vec![
        p_("Find the greatest possible magnitude of the friction force.", mech(mu * n, "N"), ms![t!(r"M1 $R=${m}g\cos ${a}°=${sf(n, 3.0)}$ N"), t!(r"A1 $\mu R=${sf(mu * n, 3.0)}$ N")]),
        p_("Find the least value of $P$, when the particle is about to slide down.", mech(lo, "N"), ms!["M1 Friction acts up the plane", t!(r"M1 $P+\mu R=${m}g\sin ${a}°$"), t!("A1 $${sf(lo, 3.0)}$ N")]).traps(traps![(hi, "When it is about to slide down, friction acts up the plane and helps.")]),
        p_("Find the greatest value of $P$, when the particle is about to slide up.", mech(hi, "N"), ms![t!(r"M1 Friction acts down the plane: $P=${m}g\sin ${a}°+\mu R$"), t!("A1 $${sf(hi, 3.0)}$ N")])], eq((lo + hi) / 2.0, m * G * dsin(a)) && lo > 0.0)
}
// ================================================================ 6, 8 Projectiles and further kinematics
fn prj_comp(r: &mut Rng) -> Q {
    let (u, a) = (r.int(12.0, 45.0), r.int(20.0, 70.0)); let (x, y) = (u * dcos(a), u * dsin(a)); let t = r.int(2.0, 18.0) / 10.0; let vy = y - G * t; if vy.abs() < 1.0 { return Q::retry(); } let v = hyp(&[x, vy]); let th = (vy.abs() / x).atan() * DEG;
    qs(t!("A particle is projected with speed ${u} m s⁻¹ at an angle of ${a}° above the horizontal. Take $g=9.8$ m s⁻²."), vec![
        p_("Find the horizontal component of the velocity of projection, to 3 significant figures.", num(x).sf(3.0).unit("m s⁻¹"), ms![t!(r"B1 $${u}\cos ${a}°=${sf(x, 3.0)}$ m s⁻¹")]),
        p_("Find the vertical component of the velocity of projection, to 3 significant figures.", num(y).sf(3.0).unit("m s⁻¹"), ms![t!(r"B1 $${u}\sin ${a}°=${sf(y, 3.0)}$ m s⁻¹")]),
        p_(t!("Find the speed of the particle ${nm(t)} s after projection."), mech(v, "m s⁻¹"), ms![t!(r"M1 Vertical velocity $${sf(y, 3.0)}-9.8\times ${nm(t)}=${sf(vy, 3.0)}$ m s⁻¹"), t!(r"M1 $\sqrt{${sf(x, 3.0)}^2+(${sf(vy, 3.0)})^2}$"), t!("A1 $${sf(v, 3.0)}$ m s⁻¹")]),
        p_("Find the size of the angle between its direction of motion and the horizontal at this time, to the nearest degree.", num(th).tol(0.7).show(js(rnd(th))).unit("°"), ms![t!(r#"M1 $\tan^{-1}\frac{${sf(vy.abs(), 3.0)}}{${sf(x, 3.0)}}$"#), t!(r#"A1 $${rnd(th)}°$ ${if vy > 0.0 { "above" } else { "below" }} the horizontal"#)])], eq(v * dcos(th), x))
}
fn kn2_prj(r: &mut Rng) -> Q {
    let (a, b, h) = (r.int(3.0, 15.0), r.int(5.0, 20.0), r.int(2.0, 25.0)); let t = r.int(1.0, 2.0); let vy = b - G * t; let (x, y) = (a * t, h + b * t - 4.9 * t * t); if y < 0.5 { return Q::retry(); } let tg = (b + (b * b + 19.6 * h).sqrt()) / 9.8; let tm = b / G;
    qs(t!(r"A ball is thrown from a point ${h} m above horizontal ground with velocity $(${ijk(&[a, b])})$ m s⁻¹, where $\mathbf{i}$ is horizontal and $\mathbf{j}$ is vertically upwards. Take $g=9.8$ m s⁻². The origin is the point on the ground directly below the point of projection."), vec![
        p_(t!("Find the velocity of the ball after ${t} s, as a vector."), vec_(&[a, vy]).tol(0.051).unit("m s⁻¹"), ms![t!(r"M1 $\mathbf{v}=(${ijk(&[a, b])})-9.8\mathbf{j}\times ${t}$"), t!("A1 $(${ijk(&[a, round(vy, 4.0)])})$ m s⁻¹")]),
        p_(t!("Find the position vector of the ball after ${t} s."), vec_(&[x, y]).tol(0.051).unit("m"), ms![t!(r"M1 $\mathbf{r}=${h}\mathbf{j}+(${ijk(&[a, b])})\times ${t}-4.9\mathbf{j}\times ${t}^2$"), t!("A1 $(${ijk(&[x, round(y, 4.0)])})$ m")]),
        p_("Find the time at which the ball is at its greatest height.", mech(tm, "s"), ms![t!(r"M1 The $\mathbf{j}$ component of the velocity is zero: $${b}-9.8t=0$"), t!("A1 $${sf(tm, 3.0)}$ s")]),
        p_("Find the time at which the ball hits the ground.", mech(tg, "s"), ms![t!("M1 $${h}+${b}t-4.9t^2=0$"), t!("A1 $${sf(tg, 3.0)}$ s")])], (h + b * tg - 4.9 * tg * tg).abs() < 1e-6)
}
fn kn2_var(r: &mut Rng) -> Q {
    let [a, b, k] = r.until(|r| [r.int(2.0, 6.0), r.int(3.0, 12.0), r.int(2.0, 4.0)], |&[a, b, _]| b > a); let v = move |t: f64| a * (k * t).sin() + b; let t = r.int(1.0, 4.0); let acc = a * k * (k * t).cos(); let s = a / k * (1.0 - (k * t).cos()) + b * t; if acc.abs() < 0.5 { return Q::retry(); }
    qs(t!(r"A particle $P$ moves in a straight line. At time $t$ seconds its velocity is $v$ m s⁻¹, where $v=${a}\sin ${k}t+${b}$ and the angle is in radians. When $t=0$, $P$ is at $O$."), vec![
        p_("Find the greatest velocity of $P$.", num(a + b).unit("m s⁻¹"), ms![t!("B1 $${a}+${b}=${a + b}$ m s⁻¹")]),
        p_(t!("Find the acceleration of $P$ when $t=${t}$, to 3 significant figures."), num(acc).tol(acc.abs() * 0.008).show(sf(acc, 3.0)).unit("m s⁻²"), ms![t!(r"M1 $a=\frac{dv}{dt}=${a * k}\cos ${k}t$"), t!("A1 $${sf(acc, 3.0)}$ m s⁻²")]),
        p_(t!("Find the distance of $P$ from $O$ when $t=${t}$, to 3 significant figures."), num(s).tol(s * 0.008).show(sf(s, 3.0)).unit("m"), ms![t!(r"M1 $s=-${fr(a, k)}\cos ${k}t+${b}t+c$"), t!("M1 Uses $s=0$ when $t=0$: $c=${fr(a, k)}$"), t!("A1 $${sf(s, 3.0)}$ m")])], eq(integrate(v, 0.0, t), s) && eq(deriv(v, t) + 40.0, acc + 40.0))
}

pub const LIST: &[T] = &[
    T("reg-exp", 2, 'e', reg_exp), T("cpr-set", 1, 'c', cpr_set), T("cpr-form", 1, 'c', cpr_form), T("nor-shape", 1, 'c', nor_shape), T("nor-inv", 1, 'c', nor_inv), T("nor-z", 1, 'c', nor_z), T("mom-one", 1, 'c', mom_one), T("mom-res", 1, 'e', mom_res), T("mom-tilt", 2, 'e', mom_tilt),
    T("res-comp", 1, 'c', res_comp), T("inc-smooth", 1, 'c', inc_smooth), T("sta-mod", 2, 'e', sta_mod), T("sta-fric", 3, 'e', sta_fric), T("prj-comp", 1, 'c', prj_comp), T("kn2-prj", 2, 'e', kn2_prj), T("kn2-var", 2, 'e', kn2_var)];
