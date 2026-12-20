//! Statistics and mechanics.
use super::*;

// ================================================================ Data & sampling
fn dat_sum(r: &mut Rng) -> Q {
    let n = r.int(8.0, 20.0);
    let xs: Vec<f64> = (0..n as usize).map(|_| r.int(20.0, 60.0)).collect();
    let S = xs.iter().fold(0.0, |a: f64, &b| a + b);
    let S2 = xs.iter().fold(0.0, |a: f64, &b| a + b * b);
    let mu = S / n;
    let sd = (S2 / n - mu * mu).sqrt();
    let a = r.pick(&[10.0f64, 20.0]);
    let b = r.pick(&[2.0f64, 5.0]);
    let e = r.int(62.0, 80.0);
    Q { q: t!(r"The times, $x$ minutes, taken by ${n} students to complete a puzzle are summarised by $\sum x=${S}$ and $\sum x^2=${S2}$."), parts: vec![
            P("Find the mean time, to 3 significant figures.".to_string(), num(mu).sf(3.0).unit("minutes"), ms![t!(r"B1 $\frac{${S}}{${n}}=${sf(mu, 3.0)}$")]),
            P("Find the standard deviation of the times, to 3 significant figures.".to_string(), num(sd).tol(sd * 0.012).show(sf(sd, 3.0)).unit("minutes"), ms![t!(r"M1 $\sqrt{\frac{${S2}}{${n}}-\left(\frac{${S}}{${n}}\right)^2}$"), t!(r"A1 $${sf(sd, 3.0)}$")]).traps(traps![(sd * sd, "That is the variance: take the square root."), ((S2 / n - mu).sqrt(), "Square the mean before subtracting.")]),
            P(t!(r"The times are coded using $y=\frac{x-${a}}{${b}}$. Find the standard deviation of the coded times, to 3 significant figures."), num(sd / b).tol(sd / b * 0.012).show(sf(sd / b, 3.0)), ms![t!(r"M1 Divides by ${b} only: subtracting ${a} does not change the spread"), t!(r"A1 $${sf(sd / b, 3.0)}$")]).traps(traps![((sd - a) / b, "Subtracting a constant does not change the spread.")]),
            P(t!(r"Another student takes ${e} minutes. Find the mean time for all ${n + 1.0} students, to 3 significant figures."), num((S + e) / (n + 1.0)).sf(3.0).unit("minutes"), ms![t!(r"M1 $\frac{${S}+${e}}{${n + 1.0}}$"), t!(r"A1 $${sf((S + e) / (n + 1.0), 3.0)}$")])], v: eq((xs.iter().fold(0.0, |s: f64, &x| s + pw(x - mu, 2.0)) / n).sqrt(), sd) }
}
fn dat_hist(r: &mut Rng) -> Q {
    let [w1, f1, w2, f2, W, H] = r.until(|r| [r.pick(&[4.0f64, 5.0, 10.0]), r.int(4.0, 20.0), r.pick(&[5.0f64, 10.0, 15.0, 20.0]), r.int(6.0, 40.0), r.int(1.0, 4.0), r.int(2.0, 8.0)], |&[w1, f1, w2, f2, W, H]| w1 != w2 && is_int(f2 * w1 * H / (w2 * f1) * 10.0) && is_int(W * w2 / w1 * 2.0));
    let lo = 5.0 * r.int(2.0, 8.0);
    let wid = W * w2 / w1;
    let hei = f2 * w1 * H / (w2 * f1);
    Q { q: t!(r"A histogram is drawn to show the masses, in grams, of a sample of apples. The class $${lo}\le m<${lo + w1}$ has frequency ${f1} and is represented by a bar ${W} cm wide and ${H} cm high. The class $${lo + w1}\le m<${lo + w1 + w2}$ has frequency ${f2}."), parts: vec![
            P("Find the width of the bar for the second class.".to_string(), num(wid).unit("cm"), ms![t!(r"B1 ${w1} g is ${W} cm, so ${w2} g is $${nm(wid)}$ cm")]),
            P("Find the height of the bar for the second class.".to_string(), num(hei).unit("cm"), ms![t!(r"M1 Frequency density of the first class is $\frac{${f1}}{${w1}}=${nm(round(f1 / w1, 4.0))}$, shown by ${H} cm"), t!(r"M1 Frequency density of the second class is $\frac{${f2}}{${w2}}=${nm(round(f2 / w2, 4.0))}$"), t!(r"A1 Height $${nm(hei)}$ cm")]).traps(traps![(f2 * H / f1, "Area, not height, is proportional to frequency: use the class width.")])], v: eq(W * H / f1, wid * hei / f2) }
}
fn dat_samp(r: &mut Rng) -> Q {
    let k = r.pick(&[5.0f64, 6.0, 8.0, 10.0, 12.0]);
    let g = [r.int(6.0, 14.0), r.int(6.0, 14.0), r.int(6.0, 14.0)];
    let N = g.iter().map(|&x| x * k).collect::<Vec<_>>();
    let T0 = N.iter().fold(0.0, |a: f64, &b| a + b);
    let s = g.iter().fold(0.0, |a: f64, &b| a + b);
    let i = r.int(0.0, 2.0);
    Q { q: t!(r"A college has ${N[0]} students in Year 11, ${N[1]} in Year 12 and ${N[2]} in Year 13. The principal wants a sample of ${s} students, stratified by year group."), parts: vec![
            P(t!(r"Find the number of Year ${11.0 + i} students that should be in the sample."), num(g[(i) as usize]), ms![t!(r"M1 $\frac{${N[(i) as usize]}}{${T0}}\times ${s}$"), t!(r"A1 ${g[(i) as usize]}")]),
            P("Which is an advantage of a stratified sample over an opportunity sample?".to_string(), mcq(r, "It reflects the proportions of the groups in the population", ms!["It needs no list of the population", "It is always quicker to carry out", "It guarantees the sample mean equals the population mean"]), ms!["B1 The sample reflects the structure of the population"])], v: eq(N[(i) as usize] / T0 * s, g[(i) as usize]) }
}
fn dat_box(r: &mut Rng) -> Q {
    let base = r.int(10.0, 30.0);
    let mut xs = vec![0.0];
    { let mut i = 1.0; while i < 10.0 { xs.push(xs[(i - 1.0) as usize] + r.int(1.0, 4.0)); i += 1.0; } }
    let mut v = xs.iter().map(|&x| x + base).collect::<Vec<_>>();
    let q1 = v[2];
    let q3 = v[8];
    let iq = q3 - q1;
    let up = q3 + 1.5 * iq;
    let low = q1 - 1.5 * iq;
    let big = up.floor() + r.int(2.0, 9.0);
    v.push(big);
    if v[0] < low { return Q::retry(); }
    Q { q: t!(r#"The numbers of customers entering a shop in each of 11 hours, in order of size, are: ${v.iter().map(|&x| js(x)).collect::<Vec<_>>().join(", ")}. The lower quartile is the 3rd value and the upper quartile is the 9th value."#), parts: vec![
            P("Find the interquartile range.".to_string(), num(iq), ms![t!(r"M1 $${q3}-${q1}$"), t!(r"A1 ${iq}")]),
            P(r"An outlier is any value more than $1.5\times$ IQR below the lower quartile or above the upper quartile. Find the upper limit for values that are not outliers.".to_string(), num(up), ms![t!(r"M1 $${q3}+1.5\times ${iq}$"), t!(r"A1 $${nm(up)}$")]).traps(traps![(q3 + iq, "Multiply the interquartile range by 1.5.")]),
            P("State the value of any outlier.".to_string(), num(big), ms![t!(r"B1 ${big}")]),
            P("Give a reason why the median may be a better measure of average than the mean for these data.".to_string(), written(), ms!["B1 The outlier pulls the mean up but has little or no effect on the median"])], v: len(&v.iter().filter(|&&x| x > up || x < low).cloned().collect::<Vec<_>>()) == 1.0 && v[5] >= q1 }
}
fn dat_grp(r: &mut Rng) -> Q {
    let w = r.pick(&[5.0f64, 10.0]);
    let f = [r.int(3.0, 9.0), r.int(8.0, 18.0), r.int(8.0, 18.0), r.int(2.0, 9.0)];
    let mid = [0.0, 1.0, 2.0, 3.0].iter().map(|&i| i * w + w / 2.0).collect::<Vec<_>>();
    let n = f.iter().fold(0.0, |a: f64, &b| a + b);
    let mu = f.iter().enumerate().fold(0.0, |s, (i, x)| s + x * mid[(i) as usize]) / n;
    let sd = (f.iter().enumerate().fold(0.0, |s, (i, x)| s + x * pw(mid[(i) as usize], 2.0)) / n - mu * mu).sqrt();
    Q { q: t!(r#"The table shows the waiting times, $t$ minutes, of ${n} patients at a clinic.${dia::table(&[dia::row("Time", &mid.iter().enumerate().map(|(i__, &m)| { let i = i__ as f64; t!(r"$${i * w}\le t<${(i + 1.0) * w}$") }).collect::<Vec<_>>()), dia::row("Frequency", &f)])}"#), parts: vec![
            P("Use mid-points to estimate the mean waiting time, to 3 significant figures.".to_string(), num(mu).sf(3.0).unit("minutes"), ms![t!(r#"M1 $\frac{\sum ft}{${n}}$ using mid-points ${mid.iter().map(|&x| nm(x)).collect::<Vec<_>>().join(", ")}"#), t!(r"A1 $${sf(mu, 3.0)}$ minutes")]),
            P("Estimate the standard deviation, to 3 significant figures.".to_string(), num(sd).tol(sd * 0.015).show(sf(sd, 3.0)).unit("minutes"), ms![r"M1 $\sqrt{\frac{\sum ft^2}{n}-\bar{t}^2}$", t!(r"A1 $${sf(sd, 3.0)}$ minutes")])], v: eq((f.iter().enumerate().fold(0.0, |s, (i, x)| s + x * pw(mid[(i) as usize] - mu, 2.0)) / n).sqrt(), sd) }
}
// ================================================================ Probability & binomial
fn prb_venn(r: &mut Rng) -> Q {
    let ind = r.bool();
    let [a, b, c] = if ind { r.pick(&[[50.0f64, 40.0, 20.0], [60.0, 50.0, 30.0], [40.0, 30.0, 12.0], [70.0, 40.0, 28.0], [60.0, 35.0, 21.0], [80.0, 45.0, 36.0]]) } else { r.until(|r| [5.0 * r.int(6.0, 13.0), 5.0 * r.int(5.0, 12.0), 5.0 * r.int(2.0, 7.0)], |&[a, b, c]| c < a.min(b) && a + b - c < 95.0 && a * b != c * 100.0) };
    let u = a + b - c;
    let f = |x: f64| nm(x / 100.0);
    Q { q: t!(r"The events $A$ and $B$ are such that $P(A)=${f(a)}$ and $P(B)=${f(b)}$. The probability that at least one of them occurs is ${f(u)}."), parts: vec![
            P("Find the probability that both $A$ and $B$ occur.".to_string(), num(c / 100.0), ms![t!(r"M1 $${f(a)}+${f(b)}-${f(u)}$"), t!(r"A1 $${f(c)}$")]),
            P("Find the probability that exactly one of $A$ and $B$ occurs.".to_string(), num((u - c) / 100.0), ms![t!(r"M1 $${f(u)}-${f(c)}$"), t!(r"A1 $${f(u - c)}$")]),
            P("Are $A$ and $B$ independent?".to_string(), mcq(r, if ind { t!(r"Yes, because $P(A)\times P(B)=P(A\text{ and }B)$") } else { t!(r"No, because $P(A)\times P(B)\ne P(A\text{ and }B)$") }, ms![if ind { t!(r"No, because $P(A)\times P(B)\ne P(A\text{ and }B)$") } else { t!(r"Yes, because $P(A)\times P(B)=P(A\text{ and }B)$") }, r"No, because $P(A\text{ and }B)\ne 0$", r"Yes, because $P(A\text{ or }B)<1$"]), ms![t!(r"M1 $${f(a)}\times ${f(b)}=${nm(a * b / 10000.0)}$"), t!(r#"A1 Compares with $${f(c)}$: ${if ind { "equal, so independent" } else { "not equal, so not independent" }}"#)])], v: (a * b == c * 100.0) == ind }
}
fn prb_bin(r: &mut Rng) -> Q {
    let n = r.int(10.0, 30.0);
    let p = r.pick(&[0.15f64, 0.2, 0.25, 0.3, 0.35, 0.4]);
    let m = rnd(n * p);
    let k = m + r.int(-1.0, 1.0);
    let j = m + r.int(1.0, 2.0);
    let a1 = binPdf(n, p, k);
    let a2 = 1.0 - binCdf(n, p, j - 1.0);
    let d = r.int(4.0, 6.0);
    let a3 = binPdf(d, a2, 1.0);
    let ctx = r.pick(&[vec!["seeds", "germinate", "A gardener plants"], vec!["light bulbs", "last over a year", "A hotel buys"], vec!["customers", "buy a drink", "A café serves"]]);
    Q { q: t!(r"${ctx[2]} ${n} ${ctx[0]}. Each has probability ${p} of being one that will ${ctx[1]}, independently of the others. The random variable $X$ is the number that ${ctx[1]}."), parts: vec![
            P(t!(r"Find $P(X=${k})$, to 3 significant figures."), num(a1).sf(3.0), ms![t!(r"M1 $X\sim B(${n},\,${p})$"), t!(r"A1 $${sf(a1, 3.0)}$")]),
            P(t!(r"Find $P(X\ge ${j})$, to 3 significant figures."), num(a2).tol(a2 * 0.006).show(sf(a2, 3.0)), ms![t!(r"M1 $1-P(X\le ${j - 1.0})$"), t!(r"A1 $${sf(a2, 3.0)}$")]).traps(traps![(1.0 - binCdf(n, p, j), t!(r"P(X ≥ ${j}) includes ${j} itself: subtract P(X ≤ ${j - 1.0}).")), (binCdf(n, p, j), "That is P(X ≤ …): subtract from 1.")]),
            P(t!(r"This is repeated on ${d} separate occasions. Find the probability that $X\ge ${j}$ on exactly one of them, to 2 significant figures."), num(a3).tol(a3 * 0.035).show(sf(a3, 2.0)), ms![t!(r"M1 $Y\sim B(${d},\,${sf(a2, 3.0)})$ and $P(Y=1)$"), t!(r"A1 $${sf(a3, 2.0)}$")])], v: (|| { let mut s = 0.0; { let mut i = j; while i <= n { s += binPdf(n, p, i); i += 1.0; } } eq(s, a2) && eq(binCdf(n, p, n), 1.0) })() }
}
fn prb_dist(r: &mut Rng) -> Q {
    let [a, b, c] = r.until(|r| [r.int(1.0, 3.0), r.int(1.0, 4.0), r.int(1.0, 4.0)], |&[a, b, c]| a + b + c > 4.0);
    let t = r.pick(&[10.0f64, 20.0]);
    let p0 = r.int(1.0, t / 2.0 - 1.0);
    let num = t - p0;
    let den = t * (a + b + c);
    let K = num / den;
    Q { q: t!(r#"The discrete random variable $X$ has the probability distribution shown, where $k$ is a constant.${dia::table(&[cells!["$x$", 1.0, 2.0, 3.0, 4.0], cells!["$P(X=x)$", t!(r"$${nm(p0 / t)}$"), t!(r"$${co(a)}k$"), t!(r"$${co(b)}k$"), t!(r"$${co(c)}k$")]])}"#), parts: vec![
            P("Find the value of $k$.".to_string(), ans(frs(num, den)).pre("k="), ms![t!(r"M1 $${nm(p0 / t)}+${a + b + c}k=1$"), t!(r"A1 $k=${fr(num, den)}$")]),
            P(r"Find $P(X\ge 3)$.".to_string(), ans(frs((b + c) * num, den)), ms![t!(r"B1 $${co(b + c)}k=${fr((b + c) * num, den)}$")])], v: eq(p0 / t + (a + b + c) * K, 1.0) }
}
// ================================================================ Hypothesis testing
fn hyp_one(r: &mut Rng) -> Q {
    let (n, p, x, up) = r.until(|r| (r.int(20.0, 50.0), r.pick(&[0.2f64, 0.25, 0.3, 0.35, 0.4, 0.45]), r.int(1.0, 30.0), r.bool()), |&(n, p, x, up)| { let q = if up { 1.0 - binCdf(n, p, x - 1.0) } else { binCdf(n, p, x) }; q > 0.005 && q < 0.14 && (q - 0.05).abs() > 0.006 });
    let pv = if up { 1.0 - binCdf(n, p, x - 1.0) } else { binCdf(n, p, x) };
    let rej = pv < 0.05;
    let pc = nm(p * 100.0);
    Q { q: t!(r#"A company claims that ${pc}% of its customers choose the premium plan. A manager believes that the true proportion is ${if up { "higher" } else { "lower" }}. In a random sample of ${n} customers, ${x} choose the premium plan. The manager tests the claim at the 5% significance level."#), parts: vec![
            P("State suitable hypotheses for the test.".to_string(), mcq(r, t!(r#"$H_0:p=${p}$, $H_1:p${if up { ">" } else { "<" }}${p}$"#), ms![t!(r"$H_0:p=${p}$, $H_1:p\ne ${p}$"), t!(r#"$H_0:p${if up { ">" } else { "<" }}${p}$, $H_1:p=${p}$"#), t!(r#"$H_0:p=${nm(round(x / n, 3.0))}$, $H_1:p${if up { ">" } else { "<" }}${p}$"#)]), ms![t!(r#"B1 $H_0:p=${p}$, $H_1:p${if up { ">" } else { "<" }}${p}$, where $p$ is the proportion choosing the premium plan"#)]),
            P(t!(r"Assuming $H_0$ is true, find the probability of a result at least as extreme as the one observed, to 3 significant figures."), num(pv).tol(pv * 0.007).show(sf(pv, 3.0)), ms![t!(r"B1 $X\sim B(${n},\,${p})$"), t!(r#"M1 $P(X${if up { r"\ge" } else { r"\le" }} ${x})${if up { t!(r"=1-P(X\le ${x - 1.0})") } else { "".to_string() }}$"#), t!(r"A1 $${sf(pv, 3.0)}$")]).traps(traps![(binPdf(n, p, x), "Include every outcome at least as extreme, not just this one."), (if up { 1.0 - binCdf(n, p, x) } else { binCdf(n, p, x - 1.0) }, if up { t!(r"P(X ≥ ${x}) must include ${x}.") } else { t!(r"P(X ≤ ${x}) must include ${x}.") })]),
            P("What should the manager conclude?".to_string(), mcq(r, if rej { t!(r#"Reject $H_0$: there is sufficient evidence to suggest the proportion is ${if up { "higher" } else { "lower" }} than ${pc}%"#) } else { t!(r#"Do not reject $H_0$: there is insufficient evidence to suggest the proportion is ${if up { "higher" } else { "lower" }} than ${pc}%"#) }, ms![if rej { t!(r#"Do not reject $H_0$: there is insufficient evidence to suggest the proportion is ${if up { "higher" } else { "lower" }} than ${pc}%"#) } else { t!(r#"Reject $H_0$: there is sufficient evidence to suggest the proportion is ${if up { "higher" } else { "lower" }} than ${pc}%"#) }, if rej { t!(r#"Reject $H_0$: this proves the proportion is ${if up { "higher" } else { "lower" }} than ${pc}%"#) } else { t!(r"Accept $H_0$: this proves the proportion is exactly ${pc}%") }]), ms![t!(r"M1 Compares $${sf(pv, 3.0)}$ with $0.05$"), t!(r#"A1 ${if rej { "Less than 0.05, so reject" } else { "Greater than 0.05, so do not reject" }} $H_0$, with a non-definite conclusion in context"#)]),
            P("State one assumption needed for the binomial model to be valid here.".to_string(), written(), ms!["B1 Customers choose independently of one another, or each has the same probability of choosing the premium plan"])], v: (|| { let mut s = 0.0; { let mut i = 0.0; while i <= n { if if up { i >= x } else { i <= x } { s += binPdf(n, p, i); } i += 1.0; } } eq(s, pv) })() }
}
fn hyp_cr(r: &mut Rng) -> Q {
    let [n, p] = r.until(|r| [r.int(20.0, 50.0), r.pick(&[0.2f64, 0.25, 0.3, 0.35, 0.4, 0.45])], |&[n, p]| binCdf(n, p, 0.0) < 0.02);
    let mut a = 0.0;
    while binCdf(n, p, a + 1.0) < 0.025 { a += 1.0; }
    let mut b = n;
    while 1.0 - binCdf(n, p, b - 2.0) < 0.025 { b -= 1.0; }
    let sl = binCdf(n, p, a) + 1.0 - binCdf(n, p, b - 1.0);
    Q { q: t!(r"A test of $H_0:p=${p}$ against $H_1:p\ne ${p}$ is carried out using a random sample of size ${n}. The number of successes is $X$. The probability in each tail of the critical region is as large as possible, but less than 0.025."), parts: vec![
            P(r"The critical region is $X\le a$ or $X\ge b$. Find $a$ and $b$. Enter $(a, b)$.".to_string(), pt(vals![a, b]), ms![t!(r"M1 Uses $X\sim B(${n},\,${p})$ to find tail probabilities"), t!(r"A1 $P(X\le ${a})=${sf(binCdf(n, p, a), 3.0)}$, so $a=${a}$"), t!(r"M1 Considers $P(X\ge b)=1-P(X\le b-1)$"), t!(r"A1 $P(X\ge ${b})=${sf(1.0 - binCdf(n, p, b - 1.0), 3.0)}$, so $b=${b}$")]),
            P("Find the actual significance level of the test, as a percentage to 3 significant figures.".to_string(), num(sl * 100.0).tol(sl * 100.0 * 0.007).show(sf(sl * 100.0, 3.0)).unit("%"), ms!["M1 Adds the two tail probabilities", t!(r"A1 $${sf(sl * 100.0, 3.0)}\%$")]).traps(traps![(5.0, "That is the target level. The actual level is the probability of the critical region.")])], v: binCdf(n, p, a) < 0.025 && binCdf(n, p, a + 1.0) >= 0.025 && 1.0 - binCdf(n, p, b - 1.0) < 0.025 && 1.0 - binCdf(n, p, b - 2.0) >= 0.025 }
}
fn hyp_crit(r: &mut Rng) -> Q {
    let n = r.int(15.0, 30.0);
    let p = r.pick(&[0.15f64, 0.2, 0.3, 0.35, 0.4]);
    let mut c = n;
    while 1.0 - binCdf(n, p, c - 2.0) <= 0.05 { c -= 1.0; }
    let a = 1.0 - binCdf(n, p, c - 1.0);
    let a0 = 1.0 - binCdf(n, p, c - 2.0);
    if (a0 - 0.05).abs() < 0.001 { return Q::retry(); }
    Q { q: t!(r"$X\sim B(${n},\,p)$. A test of $H_0:p=${p}$ against $H_1:p>${p}$ is carried out at the 5% level. The critical region is $X\ge c$."), parts: vec![
            P("Find the value of $c$.".to_string(), num(c).pre("c="), ms![t!(r"M1 Looks for the smallest $c$ with $P(X\ge c)<0.05$"), t!(r"A1 $P(X\ge ${c - 1.0})=${sf(a0, 3.0)}$ and $P(X\ge ${c})=${sf(a, 3.0)}$"), t!(r"A1 $c=${c}$")]).traps(traps![(c - 1.0, t!(r"P(X ≥ ${c - 1.0}) is more than 0.05, so ${c - 1.0} is not in the critical region."))])], v: a <= 0.05 && a0 > 0.05 }
}
// ================================================================ Kinematics
fn kin_suvat(r: &mut Rng) -> Q {
    let u = r.int(2.0, 12.0);
    let a = r.pick(&[0.5f64, 1.0, 1.5, 2.0, 2.5, 3.0]);
    let t = 2.0 * r.int(2.0, 6.0);
    let v = u + a * t;
    let s = u * t + a * t * t / 2.0;
    Q { q: t!(r"A car moves along a straight road with constant acceleration. It passes point $A$ with speed ${u} m s⁻¹ and, ${t} seconds later, passes point $B$ with speed ${nm(v)} m s⁻¹."), parts: vec![
            P("Find the acceleration of the car.".to_string(), num(a).unit("m s⁻²"), ms![t!(r"M1 $${nm(v)}=${u}+${t}a$"), t!(r"A1 $a=${a}$ m s⁻²")]),
            P("Find the distance $AB$.".to_string(), num(s).unit("m"), ms![t!(r"M1 $s=\frac{1}{2}(${u}+${nm(v)})\times ${t}$"), t!(r"A1 $${nm(s)}$ m")])], v: eq(v * v, u * u + 2.0 * a * s) }
}
fn kin_vt(r: &mut Rng) -> Q {
    let V = 2.0 * r.int(5.0, 15.0);
    let t1 = 2.0 * r.int(2.0, 6.0);
    let t2 = 2.0 * r.int(2.0, 6.0);
    let Tc = 5.0 * r.int(4.0, 16.0);
    let dd = V * (t1 / 2.0 + Tc + t2 / 2.0);
    let tot = t1 + Tc + t2;
    Q { q: t!(r#"A tram starts from rest at stop $A$ and accelerates uniformly for ${t1} s to a speed of ${V} m s⁻¹. It travels at this speed for $T$ seconds, then decelerates uniformly for ${t2} s, coming to rest at stop $B$. The distance $AB$ is ${dd} m.${dia::vt(&[[0.0, 0.0], [t1, V], [t1 + Tc * 0.35 + 10.0, V], [t1 + Tc * 0.35 + 10.0 + t2, 0.0]], &js(V), &cells![t!(r"${t1}"), "T", t!(r"${t2}")])}"#), parts: vec![
            P("Find the acceleration of the tram in the first stage.".to_string(), num(frs(V, t1)).unit("m s⁻²"), ms![t!(r"M1 Gradient $\frac{${V}}{${t1}}$"), t!(r"A1 $${fr(V, t1)}$ m s⁻²")]),
            P("Find the value of $T$.".to_string(), num(Tc).pre("T="), ms![t!(r"M1 Uses the area under the graph"), t!(r"M1 $\frac{1}{2}\left(T+(T+${t1 + t2})\right)\times ${V}=${dd}$"), t!(r"A1 $T=${Tc}$")]).traps(traps![(dd / V, "That treats the whole journey as constant speed: the two end sections are triangles.")]),
            P("Find the average speed for the whole journey, to 3 significant figures.".to_string(), num(dd / tot).sf(3.0).unit("m s⁻¹"), ms![t!(r"M1 $\frac{${dd}}{${tot}}$"), t!(r"A1 $${sf(dd / tot, 3.0)}$ m s⁻¹")])], v: eq_tol(integrate_n(|t: f64| if t < t1 { V * t / t1 } else { if t < t1 + Tc { V } else { V * (tot - t) / t2 } }, 0.0, tot, 20000.0), dd, 0.00001) }
}
fn kin_throw(r: &mut Rng) -> Q {
    let u = r.int(8.0, 20.0);
    let h = r.int(1.0, 12.0);
    let mx = h + u * u / (2.0 * G);
    let t = (u + (u * u + 2.0 * G * h).sqrt()) / G;
    let vg = (u * u + 2.0 * G * h).sqrt();
    Q { q: t!(r"A ball is thrown vertically upwards with speed ${u} m s⁻¹ from a point ${h} m above horizontal ground. The ball is modelled as a particle moving freely under gravity, with $g=9.8$ m s⁻²."), parts: vec![
            P("Find the greatest height of the ball above the ground.".to_string(), mech(mx, "m"), ms![t!(r"M1 $0=${u}^2-2\times 9.8\times s$"), t!(r"A1 $s=${sf(u * u / 2.0 / G, 4.0)}$"), t!(r"A1 $${sf(mx, 3.0)}$ m, after adding ${h}")]).traps(traps![(mx - h, t!(r"Add the ${h} m starting height."))]),
            P("Find the time from when the ball is thrown until it hits the ground.".to_string(), mech(t, "s"), ms![t!(r"M1 $-${h}=${u}t-4.9t^2$"), "M1 Solves the quadratic", t!(r"A1 $t=${sf(t, 3.0)}$ s")]).traps(traps![(2.0 * u / G, "That is the time to return to the starting height, not to the ground.")]),
            P("State one way in which the model could be refined to be more realistic.".to_string(), written(), ms!["B1 Include air resistance, or the size or spin of the ball, or a more accurate value of $g$"])], v: eq(h + u * t - G / 2.0 * t * t, 0.0) && eq_tol(deriv(|x: f64| h + u * x - G / 2.0 * x * x, u / G), 0.0, 0.000001) && vg > u }
}
fn kin_var(r: &mut Rng) -> Q {
    let [p, q] = r.until(|r| [r.int(1.0, 3.0), r.int(2.0, 6.0)], |&[p, q]| q > p && (p + q) % 2.0 == 0.0);
    let T1 = q + r.int(0.0, 2.0);
    let s = |t: f64| pw(t, 3.0) - 3.0 * (p + q) / 2.0 * t * t + 3.0 * p * q * t;
    let ta = q + 1.0;
    let D1 = s(p) + (s(p) - s(q)) + (s(T1) - s(q));
    let v = [3.0, -3.0 * (p + q), 3.0 * p * q];
    Q { q: t!(r#"A particle $P$ moves along the $x$-axis. At time $t$ seconds, $t\ge 0$, its velocity is $v$ m s⁻¹, where $v=${poly_in(&v, "t")}$. When $t=0$, $P$ is at the origin $O$."#), parts: vec![
            P("Find the times at which $P$ is instantaneously at rest.".to_string(), set(vals![p, q]).pre("t="), ms![t!(r#"M1 $${poly_in(&v, "t")}=0$"#), t!(r"A1 $t=${p}$ and $t=${q}$")]),
            P(t!(r"Find the acceleration of $P$ when $t=${ta}$."), num(6.0 * ta - 3.0 * (p + q)).unit("m s⁻²"), ms![t!(r#"M1 $a=\frac{dv}{dt}=${poly_in(&[6.0, v[1]], "t")}$"#), t!(r"A1 $${6.0 * ta - 3.0 * (p + q)}$ m s⁻²")]),
            P(t!(r"Find the total distance travelled by $P$ in the first ${T1} seconds."), num(D1).unit("m"), ms![t!(r#"M1 Integrates: $x=${poly_in(&[1.0, v[1] / 2.0, v[2], 0.0], "t")}$"#), t!(r"A1 $x(${p})=${nm(s(p))}$ and $x(${q})=${nm(s(q))}$"), t!(r"M1 Splits the motion where the direction changes"), t!(r"A1 $${nm(D1)}$ m")]).traps(if (s(T1) - D1).abs() > 1e-9 { traps![(s(T1), "That is the displacement. The particle turns round, so split the motion where v = 0.")] } else { traps![] })], v: eq(integrate(|t: f64| (3.0 * (t - p) * (t - q)).abs(), 0.0, p) + integrate(|t: f64| (3.0 * (t - p) * (t - q)).abs(), p, q) + integrate(|t: f64| (3.0 * (t - p) * (t - q)).abs(), q, T1), D1) }
}
// ================================================================ Forces & Newton's laws
fn frc_lift(r: &mut Rng) -> Q {
    let m = 5.0 * r.int(9.0, 18.0);
    let a = r.pick(&[0.5f64, 0.8, 1.2, 1.5, 2.0]);
    let up = r.bool();
    let R = m * (G + (if up { a } else { -a }));
    Q { q: t!(r#"A person of mass ${m} kg stands on the floor of a lift. The lift is accelerating ${if up { "upwards" } else { "downwards" }} at ${a} m s⁻²."#), parts: vec![
            P("Find the magnitude of the normal reaction of the floor on the person.".to_string(), mech(R, "N"), ms![t!(r#"M1 Resolves vertically: $${if up { t!(r"R-${m}g=${m}\times ${a}") } else { t!(r"${m}g-R=${m}\times ${a}") }}$"#), "A1 Correct equation", t!(r"A1 $R=${sf(R, 3.0)}$ N")]).traps(traps![(m * G, "That ignores the acceleration."), (m * (G + (if up { -a } else { a })), "Check the direction of the acceleration in your equation.")])], v: eq((R - m * G) / m, if up { a } else { -a }) }
}
fn frc_tow(r: &mut Rng) -> Q {
    let [M, m, R1, R2, D0] = r.until(|r| [100.0 * r.int(9.0, 16.0), 100.0 * r.int(3.0, 8.0), 50.0 * r.int(5.0, 12.0), 50.0 * r.int(3.0, 8.0), 100.0 * r.int(14.0, 34.0)], |&[M, m, R1, R2, D0]| { let a = (D0 - R1 - R2) / (M + m); a > 0.3 && (a * 100.0 - rnd(a * 100.0)).abs() < 1e-9 });
    let a = (D0 - R1 - R2) / (M + m);
    let Tn = R2 + m * a;
    Q { q: t!(r"A car of mass ${M} kg tows a trailer of mass ${m} kg along a straight horizontal road by a light horizontal tow-bar. The resistances to motion of the car and the trailer are constant, of magnitude ${R1} N and ${R2} N respectively. The engine of the car produces a driving force of ${D0} N."), parts: vec![
            P("Find the acceleration of the car and trailer.".to_string(), num(a).tol(0.006).show(nm(a)).unit("m s⁻²"), ms![t!(r"M1 Whole system: $${D0}-${R1}-${R2}=(${M}+${m})a$"), "A1 Correct equation", t!(r"A1 $a=${nm(a)}$ m s⁻²")]),
            P("Find the tension in the tow-bar.".to_string(), num(Tn).tol(Tn * 0.006).show(nm(round(Tn, 2.0))).unit("N"), ms![t!(r"M1 Trailer only: $T-${R2}=${m}\times ${nm(a)}$"), t!(r"A1 Correct equation"), t!(r"A1 $T=${nm(round(Tn, 2.0))}$ N")]).traps(traps![(m * a, "Include the resistance on the trailer.")]),
            P("The tow-bar breaks. Find the deceleration of the trailer, assuming the resistance on it is unchanged.".to_string(), num(R2 / m).tol(R2 / m * 0.012).show(sf(R2 / m, 3.0)).unit("m s⁻²"), ms![t!(r"M1 $${R2}=${m}a$"), t!(r"A1 $${sf(R2 / m, 3.0)}$ m s⁻²")])], v: eq(D0 - Tn - R1, M * a) }
}
fn frc_pulley(r: &mut Rng) -> Q {
    let [m1, m2] = r.until(|r| [r.int(3.0, 9.0), r.int(2.0, 7.0)], |&[a, b]| a > b);
    let a = (m1 - m2) * G / (m1 + m2);
    let Tn = m2 * (G + a);
    let d = r.pick(&[0.5f64, 0.8, 1.0, 1.2, 1.5]);
    let v = (2.0 * a * d).sqrt();
    Q { q: t!(r#"Two particles $P$ and $Q$, of mass ${m1} kg and ${m2} kg, are attached to the ends of a light inextensible string that passes over a small smooth fixed pulley. The particles are released from rest with the string taut and the hanging parts vertical. Take $g=9.8$ m s⁻².${dia::pulley(&t!(r"${m1} kg"), &t!(r"${m2} kg"))}"#), parts: vec![
            P("Find the acceleration of $P$.".to_string(), mech(a, "m s⁻²"), ms![t!(r"M1 Equation for $P$: $${m1}g-T=${m1}a$"), t!(r"A1 Equation for $Q$: $T-${m2}g=${m2}a$"), "M1 Adds the equations to eliminate $T$", t!(r"A1 $a=${sf(a, 3.0)}$ m s⁻²")]),
            P("Find the tension in the string.".to_string(), mech(Tn, "N"), ms!["M1 Substitutes $a$ into one equation", t!(r"A1 $T=${sf(Tn, 3.0)}$ N")]),
            P(t!(r"Find the speed of $P$ when it has moved ${d} m."), mech(v, "m s⁻¹"), ms![t!(r"M1 $v^2=2\times ${sf(a, 3.0)}\times ${d}$"), t!(r"A1 $${sf(v, 3.0)}$ m s⁻¹")]),
            P("How have you used the fact that the string is inextensible?".to_string(), written(), ms!["B1 The two particles have accelerations of equal magnitude"])], v: eq(m1 * G - Tn, m1 * a) && eq(m1 * G * d - m2 * G * d, 0.5 * (m1 + m2) * v * v) }
}
fn frc_vec(r: &mut Rng) -> Q {
    let m = r.pick(&[2.0f64, 4.0, 5.0]);
    let [ax, ay, p, q] = r.until(|r| [r.nz(-4.0, 4.0), r.nz(-4.0, 4.0), r.nz(-9.0, 9.0), r.nz(-9.0, 9.0)], |&[ax, ay, p, q]| m * ax - p != 0.0 && m * ay - q != 0.0);
    let F = ax.hypot(ay);
    Q { q: t!(r"Two forces, $(${ijk(&[p, q])})$ N and $(${ijk(&[m * ax - p, m * ay - q])})$ N, act on a particle of mass ${m} kg."), parts: vec![
            P("Find the acceleration of the particle as a vector.".to_string(), vec_(&[ax, ay]).unit("m s⁻²"), ms![t!(r"M1 Resultant force $(${ijk(&[m * ax, m * ay])})$ N, then divides by ${m}"), t!(r"A1 $(${ijk(&[ax, ay])})$ m s⁻²")]),
            P("Find the magnitude of the acceleration, to 3 significant figures.".to_string(), num(F).sf(3.0).unit("m s⁻²"), ms![t!(r"M1 $\sqrt{${ax * ax}+${ay * ay}}$"), t!(r"A1 $${sf(F, 3.0)}$ m s⁻²")])], v: eq(m * F, (m * ax).hypot(m * ay)) }
}
// ================================================================ Regression & correlation
fn reg_line(r: &mut Rng) -> Q {
    let a = r.int(12.0, 40.0);
    let b = r.pick(&[1.8f64, 2.4, 3.1, 4.6]);
    let lo = r.int(2.0, 5.0);
    let hi = r.int(14.0, 20.0);
    let x = r.int(lo + 2.0, hi - 2.0);
    let far = hi + r.int(15.0, 30.0);
    let n = r.pick(&[10.0f64, 12.0, 15.0]);
    let cv = match n as i32 { 10 => 0.5494, 12 => 0.4973, _ => 0.4409 };
    let rr = r.pick(&[0.62f64, 0.71, 0.83, 0.35, 0.28, 0.41]);
    let rej = rr > cv;
    Q { q: t!(r"A shop records the daily hours of sunshine, $x$, and the number of ice creams sold, $y$, on ${n} summer days. Values of $x$ range from ${lo} to ${hi}. The equation of the regression line of $y$ on $x$ is $y=${a}+${b}x$, and the product moment correlation coefficient is ${rr}."), parts: vec![
            P(t!(r"Interpret the value ${b} in context."), written(), ms![t!(r"B1 Each extra hour of sunshine is associated with about ${b} more ice creams sold, on average")]),
            P(t!(r"Estimate the number of ice creams sold on a day with ${x} hours of sunshine."), num(a + b * x).tol(0.55).show(nm(round(a + b * x, 1.0))), ms![t!(r"B1 $${a}+${b}\times ${x}=${nm(round(a + b * x, 1.0))}$")]),
            P(t!(r"Why would it be unwise to use the line to predict sales when $x=${far}$?"), mcq(r, "It is outside the range of the data, so this is extrapolation", ms!["The regression line only predicts $x$ from $y$", "The correlation is not equal to 1", t!(r"The sample of ${n} days is too large")]), ms!["B1 Extrapolation: outside the range of the data"]),
            P(t!(r"Test, at the 5% level, whether there is positive correlation. The critical value for a one-tailed test with $n=${n}$ is ${cv}."), mcq(r, if rej { t!(r"$H_1:\rho>0$. Since $${rr}>${cv}$, reject $H_0$: there is evidence of positive correlation") } else { t!(r"$H_1:\rho>0$. Since $${rr}<${cv}$, do not reject $H_0$: there is insufficient evidence of positive correlation") }, ms![if rej { t!(r"$H_1:\rho>0$. Since $${rr}>${cv}$, do not reject $H_0$: there is insufficient evidence of positive correlation") } else { t!(r"$H_1:\rho>0$. Since $${rr}<${cv}$, reject $H_0$: there is evidence of positive correlation") }, t!(r"$H_1:\rho\ne 0$. Since $${rr}>0.05$, reject $H_0$: there is evidence of correlation")]), ms![r"B1 $H_0:\rho=0$, $H_1:\rho>0$", t!(r"M1 Compares ${rr} with ${cv}"), t!(r#"A1 ${if rej { "Reject $H_0$: evidence" } else { "Do not reject $H_0$: insufficient evidence" }} of positive correlation"#)])], v: rr != cv }
}
fn reg_log(r: &mut Rng) -> Q {
    let m = r.pick(&[0.4f64, 0.7, 1.3, 1.6, 2.1]);
    let c = r.pick(&[0.25f64, 0.48, 0.65, 1.1]);
    let k = pw(10.0, c);
    let x = r.int(5.0, 30.0);
    let y = k * pw(x, m);
    Q { q: t!(r"A biologist records the body length, $x$ cm, and mass, $y$ g, of a sample of fish. The relationship is modelled by $y=kx^n$. Using $Y=\log_{10}y$ and $X=\log_{10}x$, the regression line of $Y$ on $X$ is $Y=${c}+${m}X$."), parts: vec![
            P("State the value of $n$.".to_string(), num(m).pre("n="), ms![t!(r"B1 $n=${m}$, the gradient")]),
            P("Find the value of $k$, to 3 significant figures.".to_string(), num(k).sf(3.0).pre("k="), ms![t!(r"M1 $\log_{10}k=${c}$"), t!(r"A1 $k=${sf(k, 3.0)}$")]).traps(traps![(c.exp(), "These are logs to base 10.")]),
            P(t!(r"Estimate the mass of a fish of length ${x} cm, to 2 significant figures."), num(y).tol(y * 0.035).show(sf(y, 2.0)).unit("g"), ms!["M1 Substitutes into the model", t!(r"A1 $${sf(y, 2.0)}$ g")])], v: eq(y.log10(), c + m * x.log10()) }
}
fn reg_pmcc(r: &mut Rng) -> Q {
    let n = r.pick(&[8.0f64, 10.0, 12.0, 20.0]);
    let cv = match n as i32 { 8 => 0.7067, 10 => 0.6319, 12 => 0.5760, _ => 0.4438 };
    let rr = r.pick(&[-0.52f64, -0.61, -0.69, -0.78, 0.48, 0.66, 0.74, 0.39]);
    let rej = rr.abs() > cv;
    Q { q: t!(r"A random sample of ${n} pairs of values has product moment correlation coefficient $r=${rr}$. A test for correlation is carried out with hypotheses $H_0:\rho=0$ and $H_1:\rho\ne 0$ at the 5% significance level. The critical values are $\pm ${cv}$."), parts: vec![
            P("What is the correct conclusion?".to_string(), mcq(r, if rej { "Reject $H_0$: there is evidence of correlation" } else { "Do not reject $H_0$: there is insufficient evidence of correlation" }, ms![if rej { "Do not reject $H_0$: there is insufficient evidence of correlation" } else { "Reject $H_0$: there is evidence of correlation" }, "Reject $H_0$: one variable causes the other to change", "Accept $H_1$: the correlation is perfect"]), ms![t!(r"M1 Compares $|r|=${rr.abs()}$ with ${cv}"), t!(r#"A1 ${if rej { "In the critical region: reject" } else { "Not in the critical region: do not reject" }} $H_0$"#)]),
            P("A value of $r$ close to $-1$ tells you that the points lie close to what?".to_string(), mcq(r, "A straight line with negative gradient", ms!["The line $y=-x$", "A curve with negative gradient", "A horizontal line"]), ms!["B1 $r$ measures linear correlation"])], v: rej == (rr.abs() > cv) }
}
// ================================================================ Conditional probability
fn cpr_tree(r: &mut Rng) -> Q {
    let [a, b] = r.until(|r| [5.0 * r.int(5.0, 11.0), 5.0 * r.int(3.0, 9.0)], |&[a, b]| a + b <= 90.0);
    let c = 100.0 - a - b;
    let d = r.shuffle(vec![2.0, 3.0, 4.0, 5.0, 6.0, 8.0])[0..3].to_vec();
    let tot = a * d[0] + b * d[1] + c * d[2];
    let w = r.int(0.0, 2.0);
    let one = [a, b, c][(w) as usize] * d[(w) as usize];
    Q { q: t!(r"A factory has three machines, $A$, $B$ and $C$, which make ${a}%, ${b}% and ${c}% of its components respectively. Of the components made by $A$, $B$ and $C$, ${d[0]}%, ${d[1]}% and ${d[2]}% respectively are faulty. A component is chosen at random."), parts: vec![
            P("Find the probability that the component was made by $A$ and is faulty.".to_string(), num(a * d[0] / 10000.0), ms![t!(r"M1 $${nm(a / 100.0)}\times ${nm(d[0] / 100.0)}$"), t!(r"A1 $${nm(a * d[0] / 10000.0)}$")]),
            P("Find the probability that the component is faulty.".to_string(), num(tot / 10000.0).tol(tot / 10000.0 * 0.004).show(nm(tot / 10000.0)), ms!["M1 Adds three products", t!(r"A1 $${nm(tot / 10000.0)}$")]),
            P(t!(r#"Given that the component is faulty, find the probability that it was made by $${["A", "B", "C"][w as usize]}$, to 3 significant figures."#), num(one / tot).sf(3.0), ms![t!(r#"M1 $\frac{P(${["A", "B", "C"][w as usize]}\cap\text{faulty})}{P(\text{faulty})}$"#), t!(r"M1 $\frac{${nm(one / 10000.0)}}{${nm(tot / 10000.0)}}$"), t!(r"A1 $${sf(one / tot, 3.0)}$")]).traps(traps![(d[(w) as usize] / 100.0, "That is the probability it is faulty given the machine: the condition is the other way round.")])], v: a + b + c == 100.0 && eq(a * d[0] + b * d[1] + c * d[2], tot) }
}
fn cpr_venn(r: &mut Rng) -> Q {
    let [pb, pab, pa] = r.until(|r| [5.0 * r.int(5.0, 12.0), 10.0 * r.int(2.0, 7.0), 5.0 * r.int(5.0, 13.0)], |&[pb, pab, pa]| { let i = pb * pab / 100.0; i < pa && pa + pb - i < 96.0 && pa != pab });
    let i = pb * pab / 100.0;
    let f = |x: f64| nm(x / 100.0);
    let ba = (pb - i) / (100.0 - pa);
    Q { q: t!(r"The events $A$ and $B$ are such that $P(A)=${f(pa)}$, $P(B)=${f(pb)}$ and $P(A\,|\,B)=${f(pab)}$."), parts: vec![
            P(r"Find $P(A\cap B)$.".to_string(), num(i / 100.0), ms![t!(r"M1 $P(A\,|\,B)\times P(B)$"), t!(r"A1 $${f(i)}$")]).traps(traps![(pa * pb / 10000.0, "A and B are not given as independent: use the conditional probability.")]),
            P(r"Find $P(A\cup B)$.".to_string(), num((pa + pb - i) / 100.0), ms![t!(r"M1 $${f(pa)}+${f(pb)}-${f(i)}$"), t!(r"A1 $${f(pa + pb - i)}$")]),
            P(r"Find $P(B\,|\,A')$, to 3 significant figures.".to_string(), num(ba).sf(3.0), ms![t!(r"M1 $\frac{P(B\cap A')}{P(A')}=\frac{${f(pb - i)}}{${f(100.0 - pa)}}$"), t!(r"A1 $${sf(ba, 3.0)}$")])], v: eq(ba * (100.0 - pa) + i, pb) }
}
fn cpr_table(r: &mut Rng) -> Q {
    let a = r.int(8.0, 30.0);
    let b = r.int(8.0, 30.0);
    let c = r.int(8.0, 30.0);
    let d = r.int(8.0, 30.0);
    let n = a + b + c + d;
    Q { q: t!(r#"The table shows whether ${n} students study French and whether they play a sport.${dia::table(&[cells!["", "Sport", "No sport"], cells!["French", a, b], cells!["Not French", c, d]])}A student is chosen at random."#), parts: vec![
            P("Given that the student plays a sport, find the probability that they study French.".to_string(), num(frs(a, a + c)), ms![t!(r"M1 Restricts to the ${a + c} students who play a sport"), t!(r"A1 $${fr(a, a + c)}$")]).traps(traps![(frs(a, a + b), "That is P(sport | French): the condition is the other way round."), (frs(a, n), "“Given that” means you only consider students who play a sport.")]),
            P("Find the probability that the student studies French or plays a sport, or both.".to_string(), num(frs(a + b + c, n)), ms![t!(r"M1 $\frac{${a}+${b}+${c}}{${n}}$"), t!(r"A1 $${fr(a + b + c, n)}$")]).traps(traps![(frs(2.0 * a + b + c, n), "You have counted the students in both groups twice.")])], v: eq((a + b) / n + (a + c) / n - a / n, (a + b + c) / n) }
}
// ================================================================ The normal distribution
fn nor_core(r: &mut Rng) -> Q {
    let mu = 5.0 * r.int(8.0, 40.0);
    let s = r.int(3.0, 12.0);
    let a = mu + r.pick(&[-1.0f64, 1.0]) * r.int(2.0, 2.0 * s);
    let lt = r.bool();
    let p = if lt { normCdf(a, mu, s) } else { 1.0 - normCdf(a, mu, s) };
    Q { q: t!(r"$X\sim N(${mu},\,${s * s})$."), parts: vec![
            P(t!(r#"Find $P(X${if lt { "<" } else { ">" }}${a})$, to 4 decimal places."#), num(p).tol(0.00052).show(dp(p, 4.0)), ms![t!(r"B1 Standard deviation is $\sqrt{${s * s}}=${s}$"), t!(r#"M1 $P\left(Z${if lt { "<" } else { ">" }}\frac{${a}-${mu}}{${s}}\right)$"#), t!(r"A1 $${dp(p, 4.0)}$")]).traps(traps![(if lt { normCdf(a, mu, s * s) } else { 1.0 - normCdf(a, mu, s * s) }, "The second parameter is the variance: take its square root for σ."), (1.0 - p, "That is the probability on the other side.")])], v: eq_tol(integrate_n(|x: f64| (-pw(x - mu, 2.0) / 2.0 / s / s).exp() / s / (2.0 * PI).sqrt(), if lt { mu - 12.0 * s } else { a }, if lt { a } else { mu + 12.0 * s }, 20000.0), p, 0.000001) }
}
fn nor_prob(r: &mut Rng) -> Q {
    let mu = 10.0 * r.int(20.0, 60.0);
    let s = r.int(6.0, 20.0);
    let a = mu - r.int((s / 2.0).ceil(), 2.0 * s);
    let b = mu + r.int((s / 2.0).ceil(), 2.0 * s);
    let p1 = normCdf(a, mu, s);
    let p2 = normCdf(b, mu, s) - p1;
    let t = r.pick(&[0.05f64, 0.1, 0.02, 0.15]);
    let k = mu + s * invPhi(1.0 - t);
    let n = 100.0 * r.int(2.0, 9.0);
    Q { q: t!(r"The mass, $X$ grams, of a loaf of bread is modelled by $X\sim N(${mu},\,${s}^2)$."), parts: vec![
            P(t!(r"Find $P(X<${a})$, to 3 significant figures."), num(p1).tol(p1 * 0.007).show(sf(p1, 3.0)), ms![t!(r"B1 $${sf(p1, 3.0)}$")]),
            P(t!(r"Find $P(${a}<X<${b})$, to 3 significant figures."), num(p2).tol(p2 * 0.006).show(sf(p2, 3.0)), ms![t!(r"M1 $P(X<${b})-P(X<${a})$"), t!(r"A1 $${sf(p2, 3.0)}$")]),
            P(t!(r"The heaviest ${nm(t * 100.0)}% of loaves are sold as “large”. Find the minimum mass of a large loaf, to 3 significant figures."), num(k).tol(0.8f64.max(k * 0.0012)).show(sf(k, 4.0)).unit("g"), ms![t!(r"M1 $P(X<k)=${nm(1.0 - t)}$, so $z=${sf(invPhi(1.0 - t), 5.0)}$"), t!(r"A1 $k=${sf(k, 4.0)}$ g")]).traps(traps![(2.0 * mu - k, "That is the lightest: the probability below k should be large.")]),
            P(t!(r"In a batch of ${n} loaves, how many would you expect to have a mass less than ${a} g? Give the nearest whole number."), num(n * p1).tol(1.01f64.max(n * p1 * 0.01)).show(js(rnd(n * p1))), ms![t!(r"M1 $${n}\times ${sf(p1, 3.0)}$"), t!(r"A1 ${rnd(n * p1)}")])], v: eq_tol(1.0 - normCdf(k, mu, s), t, 1e-9) }
}
fn nor_unk(r: &mut Rng) -> Q {
    let p = r.pick(&[0.9f64, 0.95, 0.85, 0.8, 0.975]);
    let s = r.int(3.0, 12.0);
    let mu = r.int(30.0, 90.0);
    let z = invPhi(p);
    let a = round(mu + z * s, 1.0);
    let sg0 = (a - mu) / z;
    Q { q: t!(r"The random variable $X\sim N(${mu},\,\sigma^2)$. Given that $P(X<${a})=${p}$, find the value of $\sigma$ to 3 significant figures."), parts: vec![
            P("".to_string(), num(sg0).tol(sg0 * 0.007).show(sf(sg0, 3.0)).pre(r"\sigma="), ms![t!(r"M1 Standardises: $\frac{${a}-${mu}}{\sigma}$"), t!(r"B1 $z=${sf(z, 5.0)}$"), t!(r"A1 $\frac{${nm(round(a - mu, 2.0))}}{\sigma}=${sf(z, 5.0)}$"), t!(r"A1 $\sigma=${sf(sg0, 3.0)}$")]).traps(traps![((a - mu) / p, "Use the z-value for that probability, not the probability itself.")])], v: eq_tol(normCdf(a, mu, sg0), p, 1e-9) }
}
fn nor_approx(r: &mut Rng) -> Q {
    let n = 10.0 * r.int(10.0, 30.0);
    let p = r.pick(&[0.4f64, 0.45, 0.5, 0.55, 0.6]);
    let mu = n * p;
    let s = (n * p * (1.0 - p)).sqrt();
    let k = rnd(mu + s * r.pick(&[-1.5f64, -1.0, 1.0, 1.5]));
    let q = 1.0 - normCdf(k - 0.5, mu, s);
    Q { q: t!(r"It is known that ${nm(p * 100.0)}% of the adults in a town support a proposal. In a random sample of ${n} adults, $X$ is the number who support it."), parts: vec![
            P("Give two reasons why a normal distribution is a suitable approximation to the distribution of $X$.".to_string(), written(), ms![t!(r"B1 $n=${n}$ is large"), t!(r"B1 $p=${p}$ is close to 0.5 (or $np$ and $n(1-p)$ are both large)")]),
            P(t!(r"Use a normal approximation to estimate $P(X\ge ${k})$, to 3 significant figures."), num(q).tol(0.0015f64.max(q * 0.006)).show(sf(q, 3.0)), ms![t!(r"B1 $N(${nm(mu)},\,${nm(round(s * s, 4.0))})$"), t!(r"M1 Continuity correction: $P(Y>${k - 0.5})$"), t!(r"M1 Standardises: $z=${dp((k - 0.5 - mu) / s, 3.0)}$"), t!(r"A1 $${sf(q, 3.0)}$")]).traps(traps![(1.0 - normCdf(k + 0.5, mu, s), t!(r"X ≥ ${k} includes ${k}, so the correction is ${k} − 0.5.")), (1.0 - normCdf(k, mu, s), "Use a continuity correction, because X is discrete.")])], v: (1.0 - binCdf(n, p, k - 1.0) - q).abs() < 0.01 }
}
fn nor_test(r: &mut Rng) -> Q {
    let mu = 10.0 * r.int(5.0, 50.0);
    let s = r.int(4.0, 15.0);
    let n = r.int(15.0, 60.0);
    let up = r.bool();
    let zz = r.pick(&[1.1f64, 1.35, 1.9, 2.2, 2.6]);
    let xb = round(mu + (if up { 1.0 } else { -1.0 }) * zz * s / n.sqrt(), 1.0);
    let z = (xb - mu) / (s / n.sqrt());
    let pv = 1.0 - Phi(z.abs());
    let rej = pv < 0.05;
    if (pv - 0.05).abs() < 0.008 || xb == mu { return Q::retry(); }
    let w = if up { "increased" } else { "decreased" };
    Q { q: t!(r"The lifetimes of a type of battery have been normally distributed with mean ${mu} hours and standard deviation ${s} hours. After a change in the manufacturing process, a random sample of ${n} batteries has mean lifetime ${xb} hours. Assume the standard deviation is unchanged. A test is carried out at the 5% level to see whether the mean lifetime has ${w}."), parts: vec![
            P("State the hypotheses for the test.".to_string(), mcq(r, t!(r#"$H_0:\mu=${mu}$, $H_1:\mu${if up { ">" } else { "<" }}${mu}$"#), ms![t!(r"$H_0:\mu=${mu}$, $H_1:\mu\ne ${mu}$"), t!(r#"$H_0:\mu=${xb}$, $H_1:\mu${if up { ">" } else { "<" }}${xb}$"#), t!(r#"$H_0:\bar{x}=${mu}$, $H_1:\bar{x}${if up { ">" } else { "<" }}${mu}$"#)]), ms![t!(r#"B1 $H_0:\mu=${mu}$, $H_1:\mu${if up { ">" } else { "<" }}${mu}$"#)]),
            P("Find the probability of a sample mean at least as extreme as this if $H_0$ is true, to 3 significant figures.".to_string(), num(pv).tol(0.0006f64.max(pv * 0.02)).show(sf(pv, 3.0)), ms![t!(r"M1 $\bar{X}\sim N\left(${mu},\,\frac{${s * s}}{${n}}\right)$"), t!(r"M1 $z=\frac{${xb}-${mu}}{${s}\div\sqrt{${n}}}=${dp(z, 3.0)}$"), t!(r"A1 $${sf(pv, 3.0)}$")]).traps(traps![(1.0 - Phi((xb - mu).abs() / s), "For a sample mean, divide the standard deviation by √n.")]),
            P("State the conclusion of the test.".to_string(), mcq(r, if rej { t!(r"Reject $H_0$: there is evidence that the mean lifetime has ${w}") } else { t!(r"Do not reject $H_0$: there is insufficient evidence that the mean lifetime has ${w}") }, ms![if rej { t!(r"Do not reject $H_0$: there is insufficient evidence that the mean lifetime has ${w}") } else { t!(r"Reject $H_0$: there is evidence that the mean lifetime has ${w}") }, if rej { t!(r"Reject $H_0$: the mean lifetime has definitely ${w}") } else { "Accept $H_0$: the mean lifetime has definitely not changed".to_string() }]), ms![t!(r"M1 Compares $${sf(pv, 3.0)}$ with 0.05"), t!(r#"A1 ${if rej { "Reject" } else { "Do not reject" }} $H_0$, with a non-definite conclusion in context"#)])], v: eq(if up { 1.0 - normCdf(xb, mu, s / n.sqrt()) } else { normCdf(xb, mu, s / n.sqrt()) }, pv) }
}
// ================================================================ Moments
fn mom_beam(r: &mut Rng) -> Q {
    let [L, c, d, M, m, x] = r.until(|r| [r.int(6.0, 10.0), r.int(1.0, 2.0), r.int(1.0, 3.0), 5.0 * r.int(4.0, 12.0), 5.0 * r.int(6.0, 15.0), r.int(1.0, 5.0)], |&[L, c, d, _, _, x]| L - c - d >= 3.0 && x > c && x < L - d && L / 2.0 > c && L / 2.0 < L - d);
    let sp = L - c - d;
    let RD = G * (M * (L / 2.0 - c) + m * (x - c)) / sp;
    let RC = (M + m) * G - RD;
    let over = M * (L - d - L / 2.0) / m;
    if over >= d { return Q::retry(); }
    Q { q: t!(r#"A uniform beam $AB$ has length ${L} m and mass ${M} kg. It rests horizontally on supports at $C$ and $D$, where $AC=${c}$ m and $DB=${d}$ m. A person of mass ${m} kg stands on the beam at a distance ${x} m from $A$. Take $g=9.8$ m s⁻².${dia::beam(L, &[(c, 's', "C".to_string()), (L - d, 's', "D".to_string()), (x, 'l', t!(r"${m}g")), (L / 2.0, 'w', t!(r"${M}g"))])}"#), parts: vec![
            P("Find the magnitude of the reaction at $D$.".to_string(), mech(RD, "N"), ms![t!(r"M1 Moments about $C$: $R_D\times ${sp}=\ldots$"), t!(r"A1 $${M}g\times ${nm(L / 2.0 - c)}+${m}g\times ${x - c}$"), t!(r"A1 $R_D=${sf(RD, 3.0)}$ N")]),
            P("Find the magnitude of the reaction at $C$.".to_string(), mech(RC, "N"), ms![t!(r"M1 Vertical equilibrium: $R_C+R_D=${M + m}g$"), t!(r"A1 $R_C=${sf(RC, 3.0)}$ N")]),
            P("The person walks towards $B$. Find how far beyond $D$ they can walk before the beam tilts.".to_string(), num(over).tol((over * 0.012).max(0.002)).show(sf(over, 3.0)).unit("m"), ms!["M1 On the point of tilting, $R_C=0$", t!(r"M1 Moments about $D$: $${M}g\times ${nm(L / 2.0 - d)}=${m}g\times y$"), t!(r"A1 $y=${sf(over, 3.0)}$ m")])], v: eq(RC * c + RD * (L - d), G * (M * L / 2.0 + m * x)) }
}
fn mom_non(r: &mut Rng) -> Q {
    let [L, x, W] = r.until(|r| [r.int(4.0, 9.0), r.int(2.0, 7.0), 10.0 * r.int(8.0, 30.0)], |&[L, x, W]| x < L && 2.0 * x != L && W * x % L == 0.0);
    let RB = W * x / L;
    Q { q: t!(r"A non-uniform plank $AB$ of length ${L} m and weight ${W} N rests horizontally on supports at $A$ and $B$. The reaction at $B$ has magnitude ${RB} N."), parts: vec![
            P("Find the distance of the centre of mass of the plank from $A$.".to_string(), num(x).unit("m"), ms![t!(r"M1 Takes moments about $A$"), t!(r"A1 $${W}x=${RB}\times ${L}$"), t!(r"A1 $x=${x}$ m")]).traps(traps![(L - x, "That is the distance from B."), (L / 2.0, "The plank is non-uniform, so its weight does not act at the middle.")])], v: eq(W * x, RB * L) }
}
fn mom_ladder(r: &mut Rng) -> Q {
    let L = 2.0 * r.int(2.0, 4.0);
    let M = 5.0 * r.int(3.0, 8.0);
    let m = 5.0 * r.int(10.0, 17.0);
    let th = r.int(60.0, 72.0);
    let d = L * r.pick(&[0.5f64, 0.75, 1.0]);
    let S = G * (M * L / 2.0 + m * d) / (L * dtan(th));
    let R = (M + m) * G;
    let mu = S / R;
    Q { q: t!(r"A uniform ladder $AB$, of length ${L} m and mass ${M} kg, rests with $A$ on rough horizontal ground and $B$ against a smooth vertical wall. The ladder makes an angle of ${th}° with the ground. A person of mass ${m} kg stands on the ladder ${nm(d)} m from $A$, and the ladder is on the point of slipping. Take $g=9.8$ m s⁻².${dia::ladder(th)}"), parts: vec![
            P("Find the magnitude of the normal reaction of the wall on the ladder at $B$.".to_string(), mech(S, "N"), ms![t!(r"M1 Takes moments about $A$"), t!(r"A1 $S\times ${L}\sin ${th}°$"), t!(r"A1 $=${M}g\times ${L / 2.0}\cos ${th}°+${m}g\times ${nm(d)}\cos ${th}°$"), t!(r"A1 $S=${sf(S, 3.0)}$ N")]),
            P("Find the coefficient of friction between the ladder and the ground.".to_string(), mech(mu, ""), ms![t!(r"B1 Vertically: $R=${M + m}g$"), r"M1 Horizontally: $F=S$, with $F=\mu R$", t!(r"A1 $\mu=${sf(mu, 3.0)}$")]),
            P("State how you have used the assumption that the wall is smooth.".to_string(), written(), ms!["B1 There is no friction at $B$, so the force from the wall is horizontal"])], v: eq(S * L * dsin(th), G * dcos(th) * (M * L / 2.0 + m * d)) }
}
// ================================================================ Projectiles
fn prj_max(r: &mut Rng) -> Q {
    let U = r.int(12.0, 35.0);
    let th = 5.0 * r.int(5.0, 14.0);
    let H = pw(U * dsin(th), 2.0) / (2.0 * G);
    Q { q: t!(r"A particle is projected from horizontal ground with speed ${U} m s⁻¹ at an angle of ${th}° above the horizontal. Take $g=9.8$ m s⁻²."), parts: vec![
            P("Find the greatest height reached by the particle.".to_string(), mech(H, "m"), ms![t!(r"B1 Vertical component $${U}\sin ${th}°$"), t!(r"M1 $0=(${U}\sin ${th}°)^2-2\times 9.8\times h$"), t!(r"A1 $h=${sf(H, 3.0)}$ m")]).traps(traps![(pw(U * dcos(th), 2.0) / (2.0 * G), "Use the vertical component: U sin θ, not U cos θ."), (U * U / 2.0 / G, "Use only the vertical component of the velocity.")])], v: (|| { let t = U * dsin(th) / G; eq(U * dsin(th) * t - G / 2.0 * t * t, H) })() }
}
fn prj_horiz(r: &mut Rng) -> Q {
    let U = r.int(8.0, 25.0);
    let h = r.int(15.0, 80.0);
    let t = (2.0 * h / G).sqrt();
    let x = U * t;
    let v = (U * U + 2.0 * G * h).sqrt();
    let an = ((2.0 * G * h).sqrt() / U).atan() * DEG;
    Q { q: t!(r"A stone is thrown horizontally with speed ${U} m s⁻¹ from the top of a vertical cliff ${h} m above the sea. Take $g=9.8$ m s⁻²."), parts: vec![
            P("Find the time taken for the stone to reach the sea.".to_string(), mech(t, "s"), ms![t!(r"M1 Vertically: $${h}=\frac{1}{2}\times 9.8\times t^2$"), t!(r"A1 $t=${sf(t, 3.0)}$ s")]),
            P("Find the horizontal distance from the foot of the cliff to the point where the stone enters the sea.".to_string(), mech(x, "m"), ms![t!(r"M1 $${U}\times t$"), t!(r"A1 $${sf(x, 3.0)}$ m")]),
            P("Find the angle below the horizontal at which the stone enters the sea.".to_string(), num(an).tol(0.8).show(sf(an, 3.0)).unit("degrees"), ms![t!(r"M1 Vertical speed $\sqrt{2\times 9.8\times ${h}}=${sf((2.0 * G * h).sqrt(), 3.0)}$"), t!(r"M1 $\tan\alpha=\frac{${sf((2.0 * G * h).sqrt(), 3.0)}}{${U}}$"), t!(r"A1 $${sf(an, 3.0)}°$")]).traps(traps![(90.0 - an, "That is the angle with the vertical.")])], v: eq(v * dcos(an), U) && eq(G * t, v * dsin(an)) }
}
fn prj_angle(r: &mut Rng) -> Q {
    let U = 5.0 * r.int(3.0, 8.0);
    let [s, c] = r.pick(&[[3.0f64, 4.0], [4.0, 3.0]]);
    let vy = U * s / 5.0;
    let vx = U * c / 5.0;
    let h = r.int(1.0, 12.0);
    let t = (vy + (vy * vy + 2.0 * G * h).sqrt()) / G;
    let t1 = r.pick(&[0.5f64, 1.0]);
    let sp = vx.hypot(vy - G * t1);
    Q { q: t!(r"A ball is struck from a point $A$, ${h} m above horizontal ground, with speed ${U} m s⁻¹ at an angle $\alpha$ above the horizontal, where $\tan\alpha=${fr(s, c)}$. It first hits the ground at $B$. Take $g=9.8$ m s⁻²."), parts: vec![
            P("Find the time taken for the ball to travel from $A$ to $B$.".to_string(), mech(t, "s"), ms![t!(r"B1 $\sin\alpha=${fr(s, 5.0)}$, so the vertical component is ${nm(vy)} m s⁻¹"), t!(r"M1 $-${h}=${nm(vy)}t-4.9t^2$"), "M1 Solves the quadratic", t!(r"A1 $t=${sf(t, 3.0)}$ s")]).traps(traps![(2.0 * vy / G, t!(r"The ball starts ${h} m above the ground, so the flight is not symmetrical."))]),
            P("Find the horizontal distance between $A$ and $B$.".to_string(), mech(vx * t, "m"), ms![t!(r"M1 $${U}\times ${fr(c, 5.0)}\times t$"), t!(r"A1 $${sf(vx * t, 3.0)}$ m")]),
            P(t!(r"Find the speed of the ball ${t1} s after it is struck."), mech(sp, "m s⁻¹"), ms![t!(r"M1 Vertical component $${nm(vy)}-9.8\times ${t1}=${nm(round(vy - G * t1, 2.0))}$"), t!(r"M1 $\sqrt{${nm(vx)}^2+(${nm(round(vy - G * t1, 2.0))})^2}$"), t!(r"A1 $${sf(sp, 3.0)}$ m s⁻¹")])], v: eq(h + vy * t - G / 2.0 * t * t, 0.0) && eq(0.5 * sp * sp + G * (vy * t1 - G / 2.0 * t1 * t1), U * U / 2.0) }
}
fn prj_eqn(r: &mut Rng) -> Q {
    let U = 7.0 * r.int(2.0, 5.0);
    let th = r.pick(&[30.0f64, 45.0, 60.0]);
    let k = match th as i32 { 30 => r"\frac{1}{\sqrt{3}}", 45 => "", _ => r"\sqrt{3}" };
    let tn = dtan(th);
    let cs = pw(dcos(th), 2.0);
    let co2 = G / (2.0 * U * U * cs);
    let [d, wall] = r.until(|r| [r.int(5.0, 40.0), r.int(2.0, 15.0)], |&[d, w]| { let y = d * tn - co2 * d * d; y > 1.5 && (y - w).abs() > 0.5 });
    let y = d * tn - co2 * d * d;
    let cl = y > wall;
    Q { q: t!(r"A particle is projected from a point $O$ on horizontal ground with speed ${U} m s⁻¹ at ${th}° above the horizontal. At time $t$ seconds its horizontal and vertical displacements from $O$ are $x$ m and $y$ m."), parts: vec![
            P(t!(r#"Show that $y=${if !k.is_empty() { t!(r"${k}x") } else { "x".to_string() }}-\frac{g x^2}{${nm(round(2.0 * U * U * cs, 6.0))}}$."#), written(), ms![t!(r"B1 $x=${U}\cos ${th}°\,t$"), t!(r"B1 $y=${U}\sin ${th}°\,t-\frac{1}{2}gt^2$"), "M1 Eliminates $t$", t!(r"A1 Simplifies to the given result using exact values for ${th}°")]),
            P(t!(r"Find the height of the particle when it has travelled ${d} m horizontally. Take $g=9.8$ m s⁻²."), mech(y, "m"), ms![t!(r"M1 Substitutes $x=${d}$"), t!(r"A1 $y=${sf(y, 3.0)}$ m")]),
            P(t!(r"There is a vertical wall of height ${wall} m, at a distance ${d} m from $O$. Does the particle pass over it?"), mcq(r, if cl { "Yes" } else { "No" }, ms![if cl { "No" } else { "Yes" }]), ms![t!(r#"B1 Compares ${sf(y, 3.0)} m with ${wall} m: ${if cl { "yes" } else { "no" }}"#)])], v: (|| { let t = d / (U * dcos(th)); eq(U * dsin(th) * t - G / 2.0 * t * t, y) })() }
}
// ================================================================ Friction & slopes
fn fri_push(r: &mut Rng) -> Q {
    let m = r.int(4.0, 20.0);
    let th = 5.0 * r.int(3.0, 8.0);
    let mu = r.pick(&[0.2f64, 0.25, 0.3, 0.35, 0.4]);
    let F = mu * m * G / (dcos(th) + mu * dsin(th));
    Q { q: t!(r"A box of mass ${m} kg rests on rough horizontal ground. The coefficient of friction between the box and the ground is ${mu}. The box is pulled by a rope inclined at ${th}° above the horizontal, and is on the point of moving. Take $g=9.8$ m s⁻²."), parts: vec![
            P("Find the tension in the rope.".to_string(), mech(F, "N"), ms![t!(r"B1 Horizontally: $T\cos ${th}°=F$"), t!(r"M1 Vertically: $R+T\sin ${th}°=${m}g$"), t!(r"M1 Uses $F=${mu}R$ to form an equation in $T$"), t!(r"A1 $T=${sf(F, 3.0)}$ N")]).traps(traps![(mu * m * G / dcos(th), "The vertical part of the tension reduces the normal reaction.")])], v: eq(F * dcos(th), mu * (m * G - F * dsin(th))) }
}
fn fri_slope(r: &mut Rng) -> Q {
    let m = r.int(2.0, 12.0);
    let [s, c, mu] = r.until(|r| { let [s, c] = r.pick(&[[3.0f64, 4.0], [4.0, 3.0]]); [s, c, r.pick(&[0.1f64, 0.2, 0.25, 0.3, 0.4, 0.5])] }, |&[s, c, mu]| s / c > mu + 0.1);
    let a = G * (s - mu * c) / 5.0;
    let d = r.int(2.0, 9.0);
    let v = (2.0 * a * d).sqrt();
    let R = m * G * c / 5.0;
    Q { q: t!(r#"A block of mass ${m} kg is released from rest on a rough plane inclined at an angle $\alpha$ to the horizontal, where $\tan\alpha=${fr(s, c)}$. The coefficient of friction between the block and the plane is ${mu}. Take $g=9.8$ m s⁻².${dia::slope(s / c, &t!(r"${m} kg"), false)}"#), parts: vec![
            P("Find the normal reaction of the plane on the block.".to_string(), mech(R, "N"), ms![t!(r"M1 $R=${m}g\cos\alpha$"), t!(r"A1 $R=${sf(R, 3.0)}$ N")]).traps(traps![(m * G * s / 5.0, "Perpendicular to the plane the component is mg cos α."), (m * G, "Resolve perpendicular to the plane: R is not mg on a slope.")]),
            P("Find the acceleration of the block down the plane.".to_string(), mech(a, "m s⁻²"), ms![t!(r"M1 Resolves along the plane"), t!(r"A1 $${m}g\sin\alpha-F=${m}a$"), t!(r"M1 Uses $F=${mu}R$"), t!(r"A1 $a=${sf(a, 3.0)}$ m s⁻²")]).traps(traps![(G * s / 5.0, "You have left out friction.")]),
            P(t!(r"Find the speed of the block when it has moved ${d} m."), mech(v, "m s⁻¹"), ms![t!(r"M1 $v^2=2\times a\times ${d}$"), t!(r"A1 $${sf(v, 3.0)}$ m s⁻¹")])], v: eq(0.5 * m * v * v, m * G * d * s / 5.0 - mu * R * d) }
}
fn fri_pull(r: &mut Rng) -> Q {
    let [mA, mB, mu, s, c] = r.until(|r| { let (a, b, mu) = (r.int(2.0, 6.0), r.int(3.0, 9.0), r.pick(&[0.1f64, 0.2, 0.25, 0.4, 0.5])); let [s, c] = r.pick(&[[3.0f64, 4.0], [4.0, 3.0]]); [a, b, mu, s, c] }, |&[a, b, mu, s, c]| b - a * (s + mu * c) / 5.0 > 0.5);
    let a = G * (mB - mA * (s + mu * c) / 5.0) / (mA + mB);
    let Tn = mB * (G - a);
    Q { q: t!(r#"Two particles, $A$ of mass ${mA} kg and $B$ of mass ${mB} kg, are connected by a light inextensible string. $A$ lies on a rough plane inclined at angle $\alpha$ to the horizontal, where $\tan\alpha=${fr(s, c)}$. The string passes over a small smooth pulley at the top of the plane and $B$ hangs freely. The coefficient of friction between $A$ and the plane is ${mu}. The system is released from rest with the string taut. Take $g=9.8$ m s⁻².${dia::slope(s / c, "A", true)}"#), parts: vec![
            P("Find the magnitude of the friction force acting on $A$.".to_string(), mech(mu * mA * G * c / 5.0, "N"), ms![t!(r"M1 $R=${mA}g\cos\alpha$ and $F=\mu R$"), t!(r"A1 $F=${sf(mu * mA * G * c / 5.0, 3.0)}$ N")]),
            P("Find the acceleration of $B$.".to_string(), mech(a, "m s⁻²"), ms![t!(r"M1 Equation for $B$: $${mB}g-T=${mB}a$"), "M1 Equation for $A$ along the plane", t!(r"A1 $T-${mA}g\sin\alpha-F=${mA}a$"), "M1 Eliminates $T$", t!(r"A1 $a=${sf(a, 3.0)}$ m s⁻²")]),
            P("Find the tension in the string.".to_string(), mech(Tn, "N"), ms!["M1 Substitutes $a$ into either equation", t!(r"A1 $T=${sf(Tn, 3.0)}$ N")])], v: eq(Tn - mA * G * s / 5.0 - mu * mA * G * c / 5.0, mA * a) }
}
// ================================================================ Vector kinematics
fn kn2_suvat(r: &mut Rng) -> Q {
    let u = [r.nz(-5.0, 5.0), r.nz(-5.0, 5.0)];
    let a = [r.nz(-3.0, 3.0), r.nz(-3.0, 3.0)];
    let t = r.int(2.0, 5.0);
    let v = [u[0] + a[0] * t, u[1] + a[1] * t];
    let sp = hyp(&v);
    if sp < 1.0 { return Q::retry(); }
    Q { q: t!(r"A particle moves with constant acceleration $(${ijk(&a)})$ m s⁻². At time $t=0$ its velocity is $(${ijk(&u)})$ m s⁻¹."), parts: vec![
            P(t!(r"Find the velocity of the particle when $t=${t}$."), vec_(&v).unit("m s⁻¹"), ms![t!(r"M1 $\mathbf{v}=\mathbf{u}+${t}\mathbf{a}$"), t!(r"A1 $(${ijk(&v)})$ m s⁻¹")]),
            P("Find the speed of the particle at this time, to 3 significant figures.".to_string(), num(sp).sf(3.0).unit("m s⁻¹"), ms![t!(r"M1 $\sqrt{(${v[0]})^2+(${v[1]})^2}$"), t!(r"A1 $${sf(sp, 3.0)}$ m s⁻¹")])], v: eq(sp * sp, pw(v[0], 2.0) + pw(v[1], 2.0)) }
}
fn kn2_calc(r: &mut Rng) -> Q {
    let a = r.int(1.0, 2.0);
    let b = 3.0 * r.int(1.0, 5.0);
    let c = r.int(1.0, 4.0);
    let t0 = r.int(1.0, 4.0);
    let d = 2.0 * c * t0;
    let t1 = r.int(1.0, 3.0);
    let ac = [6.0 * a * t1, 2.0 * c];
    let m = hyp(&ac);
    let vi = 3.0 * a * t0 * t0 - b;
    if !(vi != 0.0) { return Q::retry(); }
    Q { q: t!(r"At time $t$ seconds, $t\ge 0$, a particle $P$ has position vector $\mathbf{r}$ metres relative to a fixed origin, where $$\mathbf{r}=(${co(a)}t^3-${b}t)\mathbf{i}+(${co(c)}t^2-${d}t)\mathbf{j}$$"), parts: vec![
            P(r"Find the value of $t$ when $P$ is moving parallel to $\mathbf{i}$.".to_string(), num(t0).pre("t="), ms![t!(r"M1 Differentiates: $\mathbf{v}=(${3.0 * a}t^2-${b})\mathbf{i}+(${2.0 * c}t-${d})\mathbf{j}$"), r"M1 Sets the $\mathbf{j}$ component equal to zero", t!(r"A1 $t=${t0}$")]),
            P("Find the velocity of $P$ at this time, as a vector.".to_string(), vec_(&[vi, 0.0]).unit("m s⁻¹"), ms![t!(r"B1 $${ijk(&[vi, 0.0])}$ m s⁻¹")]),
            P(t!(r"Find the magnitude of the acceleration of $P$ when $t=${t1}$, to 3 significant figures."), num(m).sf(3.0).unit("m s⁻²"), ms![t!(r"M1 $\mathbf{a}=${6.0 * a}t\mathbf{i}+${2.0 * c}\mathbf{j}$"), t!(r"M1 $\sqrt{${ac[0]}^2+${ac[1]}^2}$"), t!(r"A1 $${sf(m, 3.0)}$ m s⁻²")])], v: deriv(|t: f64| c * t * t - d * t, t0).abs() < 1e-7 && eq_tol(deriv(|t: f64| a * pw(t, 3.0) - b * t, t0), vi, 0.000001) && eq_tol(deriv2(|t: f64| a * pw(t, 3.0) - b * t, t1), ac[0], 0.0001) }
}
fn kn2_int(r: &mut Rng) -> Q {
    let p = 2.0 * r.int(1.0, 4.0);
    let q = r.nz(-5.0, 5.0);
    let u = [r.nz(-4.0, 4.0), r.nz(-4.0, 4.0)];
    let t = 3.0 * r.int(1.0, 2.0);
    let v = [p / 2.0 * t * t + u[0], q * t + u[1]];
    let s = [p / 6.0 * pw(t, 3.0) + u[0] * t, q / 2.0 * t * t + u[1] * t];
    Q { q: t!(r#"A particle $P$ moves so that at time $t$ seconds its acceleration is $(${p}t\mathbf{i}${if q > 0.0 { "+" } else { "" }}${ijk(&[0.0, q])})$ m s⁻². When $t=0$, $P$ is at the origin $O$ and has velocity $(${ijk(&u)})$ m s⁻¹."#), parts: vec![
            P(t!(r"Find the velocity of $P$ when $t=${t}$."), vec_(&v).unit("m s⁻¹"), ms![t!(r"M1 Integrates: $\mathbf{v}=${co(p / 2.0)}t^2\mathbf{i}${sc(q)}t\mathbf{j}+\mathbf{c}$"), t!(r"A1 $\mathbf{c}=${ijk(&u)}$"), t!(r"A1 $(${ijk(&v)})$ m s⁻¹")]),
            P(t!(r"Find the position vector of $P$ when $t=${t}$."), vec_(&s).unit("m"), ms!["M1 Integrates the velocity", t!(r#"A1 $\mathbf{r}=\left(${if fr(p, 6.0) == "1" { "".to_string() } else { fr(p, 6.0) }}t^3${sc(u[0])}t\right)\mathbf{i}+\left(${if fr(q, 2.0) == "1" { "".to_string() } else { fr(q, 2.0) }}t^2${sc(u[1])}t\right)\mathbf{j}$"#), t!(r"A1 $(${ijk(&s)})$ m")])], v: eq(integrate(|x: f64| p / 2.0 * x * x + u[0], 0.0, t), s[0]) && eq(integrate(|x: f64| q * x + u[1], 0.0, t), s[1]) }
}

pub const LIST: &[T] = &[
    T("dat-sum", 2, 'e', dat_sum),
    T("dat-hist", 2, 'e', dat_hist),
    T("dat-samp", 1, 'c', dat_samp),
    T("dat-box", 2, 'e', dat_box),
    T("dat-grp", 1, 'c', dat_grp),
    T("prb-venn", 2, 'e', prb_venn),
    T("prb-bin", 2, 'e', prb_bin),
    T("prb-dist", 1, 'c', prb_dist),
    T("hyp-one", 2, 'e', hyp_one),
    T("hyp-cr", 3, 'e', hyp_cr),
    T("hyp-crit", 1, 'c', hyp_crit),
    T("kin-suvat", 1, 'c', kin_suvat),
    T("kin-vt", 2, 'e', kin_vt),
    T("kin-throw", 2, 'e', kin_throw),
    T("kin-var", 3, 'e', kin_var),
    T("frc-lift", 1, 'c', frc_lift),
    T("frc-tow", 2, 'e', frc_tow),
    T("frc-pulley", 2, 'e', frc_pulley),
    T("frc-vec", 1, 'c', frc_vec),
    T("reg-line", 2, 'e', reg_line),
    T("reg-log", 2, 'e', reg_log),
    T("reg-pmcc", 1, 'c', reg_pmcc),
    T("cpr-tree", 2, 'e', cpr_tree),
    T("cpr-venn", 2, 'e', cpr_venn),
    T("cpr-table", 1, 'c', cpr_table),
    T("nor-core", 1, 'c', nor_core),
    T("nor-prob", 2, 'e', nor_prob),
    T("nor-unk", 2, 'c', nor_unk),
    T("nor-approx", 3, 'e', nor_approx),
    T("nor-test", 3, 'e', nor_test),
    T("mom-beam", 2, 'e', mom_beam),
    T("mom-non", 1, 'c', mom_non),
    T("mom-ladder", 3, 'e', mom_ladder),
    T("prj-max", 1, 'c', prj_max),
    T("prj-horiz", 2, 'e', prj_horiz),
    T("prj-angle", 3, 'e', prj_angle),
    T("prj-eqn", 3, 'e', prj_eqn),
    T("fri-push", 1, 'c', fri_push),
    T("fri-slope", 2, 'e', fri_slope),
    T("fri-pull", 3, 'e', fri_pull),
    T("kn2-suvat", 1, 'c', kn2_suvat),
    T("kn2-calc", 2, 'e', kn2_calc),
    T("kn2-int", 2, 'e', kn2_int),
];
