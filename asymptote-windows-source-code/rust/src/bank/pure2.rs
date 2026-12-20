//! Pure: second-year topics.
use super::*;

// ================================================================ Functions & modulus
fn fun_comp(r: &mut Rng) -> Q {
    let b = r.nz(-6.0, 8.0);
    let a = r.int(2.0, 5.0);
    let c = r.nz(-6.0, 6.0);
    let x0 = r.int(1.0, 5.0);
    let K = a * (x0 * x0 + b) + c;
    Q { q: t!(r"The functions $f$ and $g$ are defined by $$f(x)=x^2${sg(b)},\; x\ge 0\qquad g(x)=${a}x${sg(c)},\; x\in\mathbb{R}$$"), parts: vec![
            P("State the range of $f$. Write it as an inequality in $y$.".to_string(), ineq(t!(r"y >= ${b}"), "y"), ms![t!(r"B1 $f(x)\ge ${b}$")]),
            P("Find $gf(x)$, in its simplest form.".to_string(), expr(t!(r"${a}x^2${sg(a * b + c)}")).show(poly(&[a, 0.0, a * b + c])), ms![t!(r"M1 Applies $f$ first, then $g$: $${a}(x^2${sg(b)})${sg(c)}$"), t!(r"A1 $${poly(&[a, 0.0, a * b + c])}$")]).traps(traps![(t!(r"(${a}x${sg(c)})^2${sg(b)}"), "That is fg(x). In gf(x), f acts first.")]),
            P(t!(r"Solve $gf(x)=${K}$."), num(x0).pre("x="), ms![t!(r"M1 $${a}x^2=${K - a * b - c}$"), t!(r"A1 $x=${x0}$ only, since the domain of $f$ is $x\ge 0$")]),
            P("Find $f^{-1}(x)$.".to_string(), expr(t!(r"sqrt(x${sg(-b)})")).lo(0.1f64.max(b + 0.1)).hi(3.0f64.max(b + 6.0)).pre("f^{-1}(x)="), ms![t!(r"M1 $y=x^2${sg(b)}$ gives $x^2=y${sg(-b)}$"), t!(r"A1 $f^{-1}(x)=\sqrt{x${sg(-b)}}$, taking the positive root")])], v: eq(a * (x0 * x0 + b) + c, K) && eq((x0 * x0 + b - b).sqrt(), x0) }
}
fn fun_mod(r: &mut Rng) -> Q {
    let [a, b, c, d] = r.until(|r| [r.int(2.0, 5.0), r.nz(-9.0, 9.0), r.int(1.0, 3.0), r.int(1.0, 9.0)], |&[a, b, c, d]| c < a && (d - b) % (a - c) == 0.0 && (-d - b) % (a + c) == 0.0 && c * (d - b) / (a - c) + d > 0.0 && c * (-d - b) / (a + c) + d > 0.0 && (d - b) / (a - c) != (-d - b) / (a + c));
    let x1 = (d - b) / (a - c);
    let x2 = (-d - b) / (a + c);
    Q { q: t!(r"Solve the equation $|${a}x${sg(b)}|=${co(c)}x+${d}$."), parts: vec![
            P("".to_string(), set(vals![x1, x2]), ms![t!(r"M1 $${a}x${sg(b)}=${co(c)}x+${d}$"), t!(r"A1 $x=${x1}$"), t!(r"M1 $${a}x${sg(b)}=-(${co(c)}x+${d})$"), t!(r"A1 $x=${x2}$")])], v: [x1, x2].iter().all(|&x| eq((a * x + b).abs(), c * x + d)) }
}
fn fun_modineq(r: &mut Rng) -> Q {
    let [a, b, d] = r.until(|r| [r.int(2.0, 5.0), r.nz(-9.0, 9.0), r.int(1.0, 11.0)], |&[a, b, _]| gcd(a, b) == 1.0);
    let gt = r.bool();
    let lo = frs(-d - b, a);
    let hi = frs(d - b, a);
    Q { q: t!(r#"Find the set of values of $x$ for which $|${a}x${sg(b)}|${if gt { ">" } else { r"\le" }} ${d}$."#), parts: vec![
            P("".to_string(), ineq(if gt { t!(r"x < ${lo} or x > ${hi}") } else { t!(r"${lo} <= x <= ${hi}") }, "x"), ms![t!(r"M1 Solves $${a}x${sg(b)}=${d}$ or $${a}x${sg(b)}=${-d}$"), t!(r"A1 Critical values $${fr(-d - b, a)}$ and $${fr(d - b, a)}$"), t!(r#"A1 $${if gt { t!(r"x<${fr(-d - b, a)}\text{ or }x>${fr(d - b, a)}") } else { t!(r"${fr(-d - b, a)}\le x\le ${fr(d - b, a)}") }}$"#)])], v: eq((a * (d - b) / a + b).abs(), d) && eq((a * (-d - b) / a + b).abs(), d) }
}
fn fun_inv(r: &mut Rng) -> Q {
    let [a, b, c] = r.until(|r| [r.int(2.0, 5.0), r.nz(-6.0, 9.0), r.int(1.0, 4.0)], |&[a, b, c]| b + a * c != 0.0 && a != c);
    let gr = b + a * c > 0.0;
    let k = c + r.int(1.0, 2.0);
    let gk = (a * k + b) / (k - c);
    if !(gk > c) { return Q::retry(); }
    Q { q: t!(r"The function $g$ is defined by $g(x)=\frac{${a}x${sg(b)}}{x-${c}}$, $x\in\mathbb{R}$, $x>${c}$."), parts: vec![
            P("Find $g^{-1}(x)$.".to_string(), expr(t!(r"(${c}x${sg(b)})/(x-${a})")).lo(a + 0.5).hi(a + 5.0).pre("g^{-1}(x)="), ms![t!(r"M1 $y(x-${c})=${a}x${sg(b)}$"), t!(r"M1 Collects $x$ terms: $x(y-${a})=${co(c)}y${sg(b)}$"), t!(r"A1 $g^{-1}(x)=\frac{${co(c)}x${sg(b)}}{x-${a}}$")]),
            P("State the range of $g$ as an inequality in $y$.".to_string(), ineq(if gr { t!(r"y > ${a}") } else { t!(r"y < ${a}") }, "y"), ms![t!(r"M1 Writes $g(x)=${a}+\frac{${b + a * c}}{x-${c}}$, or considers large $x$"), t!(r#"A1 $g(x)${if gr { ">" } else { "<" }}${a}$"#)]),
            P(t!(r"Find the value of $gg(${k})$."), num(frs(a * (a * k + b) + b * (k - c), a * k + b - c * (k - c))), ms![t!(r"M1 $g(${k})=${fr(a * k + b, k - c)}$, then applies $g$ again"), t!(r"A1 $${fr(a * (a * k + b) + b * (k - c), a * k + b - c * (k - c))}$")])], v: (|| { let g = |x: f64| (a * x + b) / (x - c);
    let y = g(c + 1.7); eq((c * y + b) / (y - a), c + 1.7) && eq(g(g(k)), (a * (a * k + b) + b * (k - c)) / (a * k + b - c * (k - c))) })() }
}
// ================================================================ Partial fractions & contradiction
fn par_two(r: &mut Rng) -> Q {
    let [a, b, M, N] = r.until(|r| [r.nz(-5.0, 5.0), r.nz(-5.0, 5.0), r.nz(-6.0, 6.0), r.nz(-6.0, 6.0)], |&[a, b, M, N]| a < b && M + N != 0.0);
    Q { q: t!(r"Given that $\frac{${poly(&[M + N, -(M * b + N * a)])}}{(x${sg(-a)})(x${sg(-b)})}\equiv\frac{A}{x${sg(-a)}}+\frac{B}{x${sg(-b)}}$, find the values of the constants $A$ and $B$."), parts: vec![
            P("Enter $(A, B)$.".to_string(), pt(vals![M, N]), ms![t!(r"M1 $${poly(&[M + N, -(M * b + N * a)])}\equiv A(x${sg(-b)})+B(x${sg(-a)})$"), t!(r"M1 Substitutes $x=${a}$ or $x=${b}$, or compares coefficients"), t!(r"A1 $A=${M}$"), t!(r"A1 $B=${N}$")])], v: eq(((M + N) * 9.0 - (M * b + N * a)) / ((9.0 - a) * (9.0 - b)), M / (9.0 - a) + N / (9.0 - b)) }
}
fn par_rep(r: &mut Rng) -> Q {
    let [a, b, K, L, M] = r.until(|r| [r.nz(-4.0, 4.0), r.nz(-4.0, 4.0), r.nz(-4.0, 4.0), r.nz(-4.0, 4.0), r.nz(-5.0, 5.0)], |&[a, b, K, L, _]| a != b && K + L != 0.0);
    let c = [K + L, -2.0 * b * K - (a + b) * L + M, K * b * b + L * a * b - M * a];
    Q { q: t!(r"Given that $\frac{${poly(&c)}}{(x${sg(-a)})(x${sg(-b)})^2}\equiv\frac{A}{x${sg(-a)}}+\frac{B}{x${sg(-b)}}+\frac{C}{(x${sg(-b)})^2}$, find $A$, $B$ and $C$."), parts: vec![
            P("Enter $(A, B, C)$.".to_string(), pt(vals![K, L, M]), ms![t!(r"M1 $${poly(&c)}\equiv A(x${sg(-b)})^2+B(x${sg(-a)})(x${sg(-b)})+C(x${sg(-a)})$"), t!(r"A1 $x=${a}$ gives $A=${K}$"), t!(r"A1 $x=${b}$ gives $C=${M}$"), t!(r"A1 Comparing $x^2$: $A+B=${K + L}$, so $B=${L}$")])], v: (|| { let x = 7.3; eq((c[0] * x * x + c[1] * x + c[2]) / ((x - a) * pw(x - b, 2.0)), K / (x - a) + L / (x - b) + M / pw(x - b, 2.0)) })() }
}
fn par_contra(r: &mut Rng) -> Q {
    let n = r.pick(&[2.0f64, 3.0, 5.0]);
    let o = r.pick(&[(t!(r"Prove by contradiction that $\sqrt{${n}}$ is irrational."), vec![t!(r"M1 Assumes $\sqrt{${n}}=\frac{a}{b}$ with $a$, $b$ integers having no common factor"), t!(r"M1 $a^2=${n}b^2$, so $a$ is a multiple of ${n}; writes $a=${n}k$"), t!(r"A1 $b^2=${n}k^2$, so $b$ is also a multiple of ${n}"), t!(r"A1 This contradicts $a$ and $b$ having no common factor, so $\sqrt{${n}}$ is irrational")]), ("Prove by contradiction that there are infinitely many prime numbers.".to_string(), vec![r"M1 Assumes there is a finite list of all primes $p_1,\,p_2,\,\ldots,\,p_n$".to_string(), r"M1 Considers $N=p_1p_2\ldots p_n+1$".to_string(), "A1 $N$ leaves remainder 1 on division by every prime in the list".to_string(), "A1 So $N$ is prime or has a prime factor not in the list: a contradiction, so there are infinitely many primes".to_string()]), ("Prove by contradiction that if $n^2$ is even, then $n$ is even, where $n$ is an integer.".to_string(), vec!["M1 Assumes $n^2$ is even and $n$ is odd".to_string(), "M1 Writes $n=2k+1$".to_string(), "A1 $n^2=4k^2+4k+1=2(2k^2+2k)+1$, which is odd".to_string(), "A1 This contradicts $n^2$ being even, so $n$ must be even".to_string()]), ("Prove by contradiction that there are no integers $a$ and $b$ for which $21a+14b=1$.".to_string(), vec!["M1 Assumes integers $a$ and $b$ exist with $21a+14b=1$".to_string(), r"M1 Divides by 7: $3a+2b=\frac{1}{7}$".to_string(), "A1 The left-hand side is an integer but the right-hand side is not".to_string(), "A1 This is a contradiction, so no such integers exist".to_string()])]);
    Q { q: o.0.clone(), parts: vec![
            P("".to_string(), written(), ms_of(&o.1))], v: true }
}
fn par_imp(r: &mut Rng) -> Q {
    let [K, a, b, M, N] = r.until(|r| [r.int(2.0, 4.0), r.int(1.0, 5.0), r.nz(-5.0, 4.0), r.nz(-6.0, 6.0), r.nz(-6.0, 6.0)], |&[_, a, b, _, _]| a != b && a + b != 0.0);
    let c = [K, K * (a + b) + M + N, K * a * b + M * b + N * a];
    Q { q: t!(r"$$\frac{${poly(&c)}}{(x+${a})(x${sg(b)})}\equiv A+\frac{B}{x+${a}}+\frac{C}{x${sg(b)}}$$"), parts: vec![
            P("Find the values of the constants. Enter $(A, B, C)$.".to_string(), pt(vals![K, M, N]), ms![t!(r"B1 $A=${K}$ from comparing $x^2$ terms or dividing"), t!(r"M1 $${poly(&c)}\equiv A(x+${a})(x${sg(b)})+B(x${sg(b)})+C(x+${a})$"), t!(r"M1 Substitutes $x=${-a}$ or $x=${-b}$"), t!(r"A1 $B=${M}$"), t!(r"A1 $C=${N}$")])], v: (|| { let x = 6.1; eq((c[0] * x * x + c[1] * x + c[2]) / ((x + a) * (x + b)), K + M / (x + a) + N / (x + b)) })() }
}
// ================================================================ Sequences & series
fn seq_ar(r: &mut Rng) -> Q {
    let a = r.int(3.0, 20.0);
    let d = r.int(2.0, 9.0);
    let p = r.int(4.0, 7.0);
    let q = p + r.int(4.0, 8.0);
    let N = r.int(20.0, 40.0);
    let S = |n: f64| n * (2.0 * a + (n - 1.0) * d) / 2.0;
    let lim = 100.0 * r.int(15.0, 60.0);
    let mut n = 1.0;
    while S(n) <= lim { n += 1.0; }
    let root = (-(2.0 * a - d) + (pw(2.0 * a - d, 2.0) + 8.0 * d * lim).sqrt()) / (2.0 * d);
    Q { q: t!(r"An arithmetic series has ${p}th term ${a + (p - 1.0) * d} and ${q}th term ${a + (q - 1.0) * d}."), parts: vec![
            P("Find the first term $a$ and the common difference $d$. Enter $(a, d)$.".to_string(), pt(vals![a, d]), ms![t!(r"M1 $a+${p - 1.0}d=${a + (p - 1.0) * d}$ and $a+${q - 1.0}d=${a + (q - 1.0) * d}$"), t!(r"A1 $a=${a}$, $d=${d}$")]),
            P(t!(r"Find the sum of the first ${N} terms."), num(S(N)), ms![t!(r"M1 $\frac{${N}}{2}\left(2\times ${a}+${N - 1.0}\times ${d}\right)$"), t!(r"A1 $${S(N)}$")]),
            P(t!(r"Find the least number of terms for which the sum exceeds ${lim}."), num(n), ms![t!(r"M1 $\frac{n}{2}\left(${2.0 * a}+${d}(n-1)\right)>${lim}$"), t!(r"M1 Solves the quadratic: $n>${sf(root, 4.0)}$"), t!(r"A1 $n=${n}$")]).traps(traps![(n - 1.0, "Round up: the sum has to exceed the target.")])], v: (|| { let mut s = 0.0; { let mut i = 0.0; while i < N { s += a + i * d; i += 1.0; } } s == S(N) && S(n) > lim && S(n - 1.0) <= lim && root.ceil() == (if is_int(root) { n - 1.0 } else { n }) })() }
}
fn seq_geo(r: &mut Rng) -> Q {
    let [m, k] = r.pick(&[[3.0f64, 4.0], [2.0, 3.0], [4.0, 5.0], [3.0, 5.0], [1.0, 2.0]]);
    let s = r.int(1.0, 3.0);
    let a = s * pw(k, 4.0) / (if k == 2.0 { 1.0 } else { k });
    let u2 = a * m / k;
    let u5 = a * pw(m / k, 4.0);
    let R = m / k;
    let Sinf = a / (1.0 - R);
    let e = r.pick(&[0.1f64, 0.5, 1.0, 0.01]);
    let root = (e / Sinf).ln() / R.ln();
    let n = root.floor() + 1.0;
    if (root - rnd(root)).abs() < 0.000001 { return Q::retry(); }
    Q { q: t!(r#"A geometric series has second term ${nm(u2)} and fifth term ${if fr(rnd(u5 * pw(k, 4.0)), pw(k, 4.0)).starts_with('\\') { t!(r"$${fr(rnd(u5 * pw(k, 4.0)), pw(k, 4.0))}$") } else { nm(u5) }}."#), parts: vec![
            P("Find the common ratio.".to_string(), num(frs(m, k)).pre("r="), ms![t!(r"M1 $ar=${nm(u2)}$ and $ar^4=${fr(rnd(u5 * pw(k, 4.0)), pw(k, 4.0))}$, so $r^3=${fr(pw(m, 3.0), pw(k, 3.0))}$"), t!(r"A1 $r=${fr(m, k)}$")]),
            P("Find the first term.".to_string(), num(nm(a)).pre("a="), ms![t!(r"B1 $a=${nm(a)}$")]),
            P("Find the sum to infinity.".to_string(), num(nm(Sinf)), ms![t!(r"M1 $\frac{${nm(a)}}{1-${fr(m, k)}}$"), t!(r"A1 $${nm(Sinf)}$")]),
            P(t!(r"Find the smallest value of $n$ for which the difference between $S_\infty$ and $S_n$ is less than ${e}."), num(n).pre("n="), ms![t!(r"M1 $S_\infty-S_n=${nm(Sinf)}\times\left(${fr(m, k)}\right)^n<${e}$"), t!(r"M1 Takes logs and reverses the inequality when dividing by $\log ${fr(m, k)}$: $n>${sf(root, 4.0)}$"), t!(r"A1 $n=${n}$")]).traps(traps![(n - 1.0, "log r is negative, so dividing by it reverses the inequality: round up.")])], v: (|| { let mut s = 0.0; { let mut i = 0.0; while i < n { s += a * pw(R, i); i += 1.0; } } let s1 = s - a * pw(R, n - 1.0); Sinf - s < e && Sinf - s1 >= e && eq(a * R, u2) })() }
}
fn seq_rec(r: &mut Rng) -> Q {
    let a = r.int(2.0, 5.0);
    let m = r.int(5.0, 20.0);
    let N = 3.0 * m + 1.0;
    let u2 = [1.0, 1.0 - a];
    let u3 = [a - 1.0, a];
    let num = a * a * (1.0 - a) + a + (a - 1.0) * (1.0 - a);
    let den = a * (1.0 - a);
    let totN = m * num + a * den;
    Q { q: t!(r"A sequence is defined by $u_1=${a}$ and $u_{n+1}=\frac{1}{1-u_n}$ for $n\ge 1$."), parts: vec![
            P("Find $u_2$, $u_3$ and $u_4$. Enter $(u_2, u_3, u_4)$.".to_string(), pt(vals![frs(u2[0], u2[1]), frs(u3[0], u3[1]), a]), ms![t!(r"M1 Substitutes $u_1=${a}$ into the formula"), t!(r"A1 $u_2=${fr(u2[0], u2[1])}$, $u_3=${fr(u3[0], u3[1])}$"), t!(r"A1 $u_4=${a}$, so the sequence is periodic with order 3")]),
            P(t!(r"Hence find the exact value of $\sum_{r=1}^{${N}}u_r$."), ans(frs(totN, den)), ms![t!(r"M1 ${N} terms make ${m} complete cycles plus the first term"), t!(r"M1 One cycle adds to $${fr(num, den)}$"), t!(r#"A1 $${m}\times ${if num / den < 0.0 { r"\left(" } else { "" }}${fr(num, den)}${if num / den < 0.0 { r"\right)" } else { "" }}+${a}=${fr(totN, den)}$"#)])], v: (|| { let mut u = a;
    let mut s = 0.0; { let mut i = 0.0; while i < N { { s += u; u = 1.0 / (1.0 - u); } i += 1.0; } } eq(s, totN / den) })() }
}
fn seq_sig(r: &mut Rng) -> Q {
    let a = r.int(2.0, 7.0);
    let b = r.nz(-9.0, 9.0);
    let p = r.int(3.0, 9.0);
    let q = p + r.int(10.0, 25.0);
    let n = q - p + 1.0;
    let s = n * (a * p + b + a * q + b) / 2.0;
    Q { q: t!(r"Find the value of $\sum_{r=${p}}^{${q}}(${a}r${sg(b)})$."), parts: vec![
            P("".to_string(), num(s), ms![t!(r"M1 Arithmetic series with first term $${a * p + b}$ and last term $${a * q + b}$"), t!(r"B1 Number of terms is $${q}-${p}+1=${n}$"), t!(r"A1 $\frac{${n}}{2}(${a * p + b}${sg(a * q + b)})=${s}$")]).traps(traps![((n - 1.0) * (a * p + b + a * q + b) / 2.0, "There is one more term than you counted: last − first + 1.")])], v: (|| { let mut t = 0.0; { let mut i = p; while i <= q { t += a * i + b; i += 1.0; } } t == s })() }
}
fn seq_save(r: &mut Rng) -> Q {
    let D = 100.0 * r.int(5.0, 20.0);
    let i = r.pick(&[2.0f64, 3.0, 4.0, 5.0]);
    let R = 1.0 + i / 100.0;
    let n = r.int(8.0, 15.0);
    let T1 = D * R * (pw(R, n) - 1.0) / (R - 1.0);
    let goal = (T1 * r.pick(&[1.5f64, 2.0, 2.5]) / 1000.0).ceil() * 1000.0;
    let root = (goal * (R - 1.0) / (D * R) + 1.0).ln() / R.ln();
    let N = root.ceil();
    if (root - rnd(root)).abs() < 0.0001 { return Q::retry(); }
    Q { q: t!(r"At the start of each year Priya pays £${D} into a savings account. Interest of ${i}% is added at the end of each year to the whole balance."), parts: vec![
            P(t!(r"Show that the total in the account at the end of year 2 is $${D}\times ${R}+${D}\times ${R}^2$ pounds."), written(), ms![t!(r"M1 End of year 1: $${D}\times ${R}$, then adds ${D} and multiplies by ${R}"), "A1 Expands to reach the given expression"]),
            P(t!(r"Find the total in the account at the end of year ${n}, to the nearest pound."), num(T1).tol(1.01).show(t!(r"\text{£}${rnd(T1)}")), ms![t!(r"M1 Geometric series: $a=${D}\times ${R}$, $r=${R}$, ${n} terms"), t!(r"M1 $\frac{${D}\times ${R}(${R}^{${n}}-1)}{${R}-1}$"), t!(r"A1 £${rnd(T1)}")]).traps(traps![(D * (pw(R, n) - 1.0) / (R - 1.0), "Each payment also earns interest in its own first year, so the first term is the payment times the multiplier.")]),
            P(t!(r"Find the number of complete years needed for the total to exceed £${goal}."), num(N), ms![t!(r"M1 $\frac{${D}\times ${R}(${R}^n-1)}{${nm(R - 1.0)}}>${goal}$"), t!(r"M1 Uses logs: $n>${sf(root, 4.0)}$"), t!(r"A1 ${N} years")])], v: (|| { let mut b = 0.0; { let mut y = 0.0; while y < n { b = (b + D) * R; y += 1.0; } } let mut c = 0.0;
    let mut y = 0.0; while c <= goal { c = (c + D) * R; y += 1.0; } eq(b, T1) && y == N })() }
}
// ================================================================ Further binomial expansion
fn bi2_exp(r: &mut Rng) -> Q {
    let s = r.int(2.0, 5.0);
    let b = r.pick(&[-6.0f64, -5.0, -4.0, -3.0, -2.0, -1.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
    let A0 = s * s;
    let c1 = [b, 2.0 * s];
    let c2 = [-b * b, 8.0 * pw(s, 3.0)];
    let x = 0.1;
    let est = s + c1[0] / c1[1] * x + c2[0] / c2[1] * x * x;
    Q { q: "".to_string(), parts: vec![
            P(t!(r"Find the expansion of $\sqrt{${A0}${sc(b)}x}$ in ascending powers of $x$, up to and including the term in $x^2$, simplifying each coefficient."), expr(t!(r"${s}+(${frs(c1[0], c1[1])})*x+(${frs(c2[0], c2[1])})*x^2")).show(t!(r#"${s}${if b > 0.0 { "+" } else { "" }}${fr(c1[0], c1[1])}x${fr(c2[0], c2[1])}x^2"#)), ms![t!(r#"B1 Takes out the factor: $${s}\left(1${if b > 0.0 { "+" } else { "-" }}\frac{${b.abs()}}{${A0}}x\right)^{\frac{1}{2}}$"#), r"M1 $1+\frac{1}{2}(\ldots)+\frac{\frac{1}{2}\left(-\frac{1}{2}\right)}{2}(\ldots)^2$", "A1 Correct unsimplified expansion of the bracket", t!(r#"A1 $${s}${if b > 0.0 { "+" } else { "" }}${fr(c1[0], c1[1])}x${fr(c2[0], c2[1])}x^2$"#)]).traps(traps![(t!(r"1+(${frs(b, 2.0 * A0)})*x+(${frs(-b * b, 8.0 * A0 * A0)})*x^2"), t!(r"You have left out the factor of ${s} in front of the bracket."))]),
            P("State the range of values of $x$ for which the expansion is valid.".to_string(), ineq(t!(r"${frs(-A0, b.abs())} < x < ${frs(A0, b.abs())}"), "x"), ms![t!(r"B1 $|x|<${fr(A0, b.abs())}$")]),
            P(t!(r"Use $x=0.1$ to find an approximation to $\sqrt{${nm(A0 + b / 10.0)}}$, giving your answer to 5 decimal places."), num(est).tol(0.000011).show(dp(est, 5.0)), ms!["M1 Substitutes $x=0.1$ into the expansion", t!(r"A1 $${dp(est, 5.0)}$")])], v: ((A0 + b * x).sqrt() - est).abs() < pw((b * x / A0).abs(), 3.0) * s * 0.2 }
}
fn bi2_recip(r: &mut Rng) -> Q {
    let a = r.pick(&[-4.0f64, -3.0, -2.0, 2.0, 3.0, 4.0]);
    let n = r.int(1.0, 3.0);
    let c = [1.0, -n * a, n * (n + 1.0) / 2.0 * a * a, -n * (n + 1.0) * (n + 2.0) / 6.0 * pw(a, 3.0)];
    Q { q: t!(r#"Find the binomial expansion of $\frac{1}{(1${sc(a)}x)^{${if n == 1.0 { "".to_string() } else { js(n) }}}}$, $|x|<${fr(1.0, a.abs())}$, in ascending powers of $x$ up to and including the term in $x^3$."#).replacen("^{}", "", 1), parts: vec![
            P("".to_string(), expr(t!(r"1${sg(c[1])}x${sg(c[2])}x^2${sg(c[3])}x^3")).lo(0.1).hi(1.5), ms![t!(r"M1 $(1${sc(a)}x)^{-${n}}$ with the binomial formula, $n=-${n}$"), t!(r"A1 $1${sg(c[1])}x$"), t!(r"A1 $${sg(c[2])}x^2$"), t!(r"A1 $${sg(c[3])}x^3$")]).traps(traps![(t!(r"1${sg(-c[1])}x${sg(c[2])}x^2${sg(-c[3])}x^3"), "Check the signs: both the power and the x term contribute a sign.")])], v: (|| { let x = 0.002; (pw(1.0 + a * x, -n) - (c[0] + c[1] * x + c[2] * x * x + c[3] * pw(x, 3.0))).abs() < 2e-7 })() }
}
fn bi2_pf(r: &mut Rng) -> Q {
    let [a, b, M, N] = r.until(|r| [r.int(1.0, 4.0), r.int(1.0, 4.0), r.nz(-4.0, 5.0), r.nz(-4.0, 5.0)], |&[a, b, M, N]| a != b && M + N != 0.0 && M * b - N * a != 0.0);
    let c = [M + N, M * a - N * b, M * a * a + N * b * b];
    let mx = a.max(b);
    if !(c[1] != 0.0) || !(c[2] != 0.0) { return Q::retry(); }
    Q { q: t!(r"$f(x)=\frac{${poly(&[M * b - N * a, 0.0])}${sg(M + N)}}{(1-${co(a)}x)(1+${co(b)}x)}$"), parts: vec![
            P(t!(r"Express $f(x)$ in the form $\frac{A}{1-${co(a)}x}+\frac{B}{1+${co(b)}x}$. Enter $(A, B)$."), pt(vals![M, N]), ms![t!(r"M1 $${poly(&[M * b - N * a, M + N])}\equiv A(1+${co(b)}x)+B(1-${co(a)}x)$"), t!(r"A1 $A=${M}$"), t!(r"A1 $B=${N}$")]),
            P("Hence find the expansion of $f(x)$ in ascending powers of $x$, up to and including the term in $x^2$.".to_string(), expr(t!(r"${c[0]}${sg(c[1])}x${sg(c[2])}x^2")), ms![t!(r"M1 Writes each fraction as a bracket to the power $-1$"), t!(r"A1 $(1-${co(a)}x)^{-1}=1+${co(a)}x+${co(a * a)}x^2+\ldots$"), t!(r"A1 $(1+${co(b)}x)^{-1}=1-${co(b)}x+${co(b * b)}x^2-\ldots$"), t!(r"A1 $${c[0]}${sc(c[1])}x${sc(c[2])}x^2$")]),
            P("State the range of values of $x$ for which the expansion is valid.".to_string(), ineq(t!(r"${frs(-1.0, mx)} < x < ${frs(1.0, mx)}"), "x"), ms![t!(r"B1 $|x|<${fr(1.0, mx)}$, the stricter of the two conditions")]).traps(traps![])], v: (|| { let f = |x: f64| ((M * b - N * a) * x + M + N) / ((1.0 - a * x) * (1.0 + b * x)); eq(f(0.07), M / (1.0 - a * 0.07) + N / (1.0 + b * 0.07)) && (f(0.001) - (c[0] + c[1] / 1000.0 + c[2] / 1000000.0)).abs() < 0.00001 })() }
}
// ================================================================ Radians
fn rad_sec(r: &mut Rng) -> Q {
    let R = r.int(4.0, 15.0);
    let th = r.int(6.0, 24.0) / 10.0;
    Q { q: t!(r#"The diagram shows a sector $OAB$ of a circle with centre $O$ and radius ${R} cm. Angle $AOB=${th}$ radians. The shaded segment is bounded by the arc $AB$ and the chord $AB$.${dia::sector(th, &t!(r"${R} cm"), &t!(r"${th} rad"))}"#), parts: vec![
            P("Find the perimeter of the sector $OAB$.".to_string(), num(R * th + 2.0 * R).sf(3.0).unit("cm"), ms![t!(r"M1 Arc length $=${R}\times ${th}=${nm(R * th)}$"), t!(r"A1 $${nm(R * th)}+2\times ${R}=${nm(R * th + 2.0 * R)}$ cm")]).traps(traps![(R * th, "Include the two radii as well as the arc.")]),
            P("Find the area of the sector $OAB$.".to_string(), num(R * R * th / 2.0).sf(3.0).unit("cm²"), ms![t!(r"M1 $\frac{1}{2}\times ${R}^2\times ${th}$"), t!(r"A1 $${nm(R * R * th / 2.0)}$ cm²")]),
            P("Find the area of the shaded segment, to 3 significant figures.".to_string(), num(R * R * (th - th.sin()) / 2.0).sf(3.0).unit("cm²"), ms![t!(r"M1 Subtracts the triangle: $\frac{1}{2}\times ${R}^2\times\sin ${th}$"), t!(r"A1 $${sf(R * R * (th - th.sin()) / 2.0, 3.0)}$ cm²")]).traps(traps![(R * R * (th - dsin(th)) / 2.0, "Your calculator is in degrees: switch to radians.")])], v: eq_tol(R * R * (th - th.sin()) / 2.0, integrate_n(|x: f64| 2.0 * 0.0f64.max(R * R - x * x).sqrt(), if th < PI { R * (th / 2.0).cos() } else { 0.0 }, R, 200000.0), 0.0001) }
}
fn rad_small(r: &mut Rng) -> Q {
    let a = r.int(2.0, 6.0);
    let b = r.int(2.0, 6.0);
    Q { q: t!(r"Given that $\theta$ is small and measured in radians, use the small angle approximations to find an approximate value of $\frac{1-\cos ${a}\theta}{\theta\sin ${b}\theta}$."), parts: vec![
            P("".to_string(), num(frs(a * a, 2.0 * b)), ms![t!(r"M1 $\cos ${a}\theta\approx 1-\frac{(${a}\theta)^2}{2}$"), t!(r"M1 $\frac{${fr(a * a, 2.0)}\theta^2}{${b}\theta^2}$"), t!(r"A1 $${fr(a * a, 2.0 * b)}$")]).traps(traps![(frs(a, 2.0 * b), "Square the coefficient inside the cosine as well."), (frs(a * a, b), "cos x ≈ 1 − x²/2: do not lose the half.")])], v: eq_tol((1.0 - (a * 0.001).cos()) / (0.001 * (b * 0.001).sin()), a * a / (2.0 * b), 0.0001) }
}
fn rad_eq(r: &mut Rng) -> Q {
    let f = r.pick(&vec!["sin", "cos"]);
    let (pn, pd, vt) = r.pick(&if f == "sin" { [(1.0, 6.0, r"\frac{1}{2}"), (1.0, 3.0, r"\frac{\sqrt{3}}{2}"), (1.0, 4.0, r"\frac{1}{\sqrt{2}}")] } else { [(1.0, 3.0, r"\frac{1}{2}"), (1.0, 6.0, r"\frac{\sqrt{3}}{2}"), (1.0, 4.0, r"\frac{1}{\sqrt{2}}")] });
    let base = if f == "sin" { [[pn, pd], [pd - pn, pd]] } else { [[pn, pd], [2.0 * pd - pn, pd]] };
    let sol = base.iter().map(|&[n, d]| [n, 2.0 * d]).collect::<Vec<_>>();
    Q { q: t!(r"Solve $\${f} 2x=${vt}$ for $0\le x\le\pi$, giving your answers as exact multiples of $\pi$."), parts: vec![
            P("Type pi for π, for example pi/12.".to_string(), set(vals_of(&sol.iter().map(|&s| pis(s[0], s[1])).collect::<Vec<_>>())), ms![t!(r"M1 $2x=${pit(pn, pd)}$"), t!(r"M1 Second value: $2x=${pit(base[1][0], base[1][1])}$, using $0\le 2x\le 2\pi$"), t!(r"A1 $x=${pit(sol[0][0], sol[0][1])}$"), t!(r"A1 $x=${pit(sol[1][0], sol[1][1])}$")])], v: (|| { let w = trig(f, pn * PI / pd); sol.iter().all(|&[n, d]| eq(trig(f, 2.0 * n * PI / d), w)) && len(&roots(|x: f64| trig(f, 2.0 * x) - w, 0.0, PI)) == 2.0 })() }
}
fn rad_per(r: &mut Rng) -> Q {
    let [r1, r2] = r.until(|r| [r.int(3.0, 9.0), r.int(4.0, 14.0)], |&[a, b]| a < b && b / a < 2.9);
    let p = 2.0 * (r1 + r2);
    let a = r1 * r2;
    Q { q: t!(r"A sector of a circle of radius $r$ cm and angle $\theta$ radians has perimeter ${p} cm and area ${a} cm²."), parts: vec![
            P(t!(r"Show that $r^2-${r1 + r2}r+${a}=0$."), written(), ms![t!(r"M1 $2r+r\theta=${p}$ and $\frac{1}{2}r^2\theta=${a}$"), t!(r"M1 Eliminates $\theta$: $\frac{1}{2}r(${p}-2r)=${a}$"), "A1 Rearranges to the given equation"]),
            P("Find the two possible values of $r$.".to_string(), set(vals![r1, r2]).pre("r="), ms![t!(r"M1 $(r-${r1})(r-${r2})=0$"), t!(r"A1 $r=${r1}$ or $r=${r2}$")]),
            P(r"Find the angle $\theta$ for the larger value of $r$, to 3 significant figures.".to_string(), num(2.0 * r1 / r2).sf(3.0).unit("radians"), ms![t!(r"B1 $\theta=\frac{${p}-2\times ${r2}}{${r2}}=${sf(2.0 * r1 / r2, 3.0)}$")])], v: [[r1, 2.0 * r2 / r1], [r2, 2.0 * r1 / r2]].iter().all(|&[q, t]| eq(2.0 * q + q * t, p) && eq(q * q * t / 2.0, a) && t < 2.0 * PI) }
}
// ================================================================ Trig identities
fn tr2_sec(r: &mut Rng) -> Q {
    let [p, q] = r.until(|r| [r.int(1.0, 5.0), r.nz(-5.0, 4.0)], |&[p, q]| p != q && p + q != 0.0 && p * q != 1.0);
    let tp = p.atan() * DEG;
    let tq = (q.atan() * DEG + 180.0) % 180.0;
    let sols = sorted(&[tp, tp + 180.0, tq, tq + 180.0]);
    Q { q: t!(r"Solve, for $0\le x<360°$, the equation $\sec^2x=${co(p + q)}\tan x${sg(1.0 - p * q)}$."), parts: vec![
            P("Give your answers to 1 decimal place where necessary.".to_string(), set(vals_of(&sols)).tol(0.15), ms![t!(r"M1 Uses $\sec^2x=1+\tan^2x$"), t!(r"A1 $\tan^2x${sc(-(p + q))}\tan x${sg(p * q)}=0$"), t!(r"M1 $(\tan x-${p})(\tan x${sg(-q)})=0$"), t!(r"A1 $\tan x=${p}$ or $\tan x=${q}$"), t!(r#"A1 $x=${sols.iter().map(|&s| t!(r"${dp(s, 1.0)}°")).collect::<Vec<_>>().join(r",\; ")}$"#)])], v: sols.iter().all(|&x| eq_tol(1.0 / pw(dcos(x), 2.0), (p + q) * dtan(x) + 1.0 - p * q, 0.000001)) }
}
fn tr2_R(r: &mut Rng) -> Q {
    let [a, b] = r.pick(&[[3.0f64, 4.0], [4.0, 3.0], [5.0, 12.0], [12.0, 5.0], [8.0, 6.0], [2.0, 3.0], [3.0, 2.0], [1.0, 2.0], [2.0, 1.0], [4.0, 1.0]]);
    let R2 = a * a + b * b;
    let R = R2.sqrt();
    let al = (b / a).atan();
    let c = r.until(|r| r.int(1.0, R.floor()), |&c| (R - c).abs() > 0.1);
    let g = |x: f64| a * x.sin() + b * x.cos() - c;
    let sols = roots(&g, 0.0, 2.0 * PI);
    if len(&sols) != 2.0 || sols[0] < 0.02 { return Q::retry(); }
    Q { q: t!(r"$f(x)=${co(a)}\sin x+${co(b)}\cos x$"), parts: vec![
            P(r"Express $f(x)$ in the form $R\sin(x+\alpha)$, where $R>0$ and $0<\alpha<\frac{\pi}{2}$. State the exact value of $R$.".to_string(), num(t!(r"sqrt(${R2})")).show(surdTex(R2)).pre("R="), ms![t!(r"B1 $R=\sqrt{${a}^2+${b}^2}=${surdTex(R2)}$")]),
            P(r"Find the value of $\alpha$ in radians, to 4 significant figures.".to_string(), num(al).sf(4.0).pre(r"\alpha="), ms![t!(r"M1 $\tan\alpha=${fr(b, a)}$"), t!(r"A1 $\alpha=${sf(al, 4.0)}$")]).traps(traps![(al * DEG, "That is in degrees: the question asks for radians."), ((a / b).atan(), "tan α is the cos coefficient over the sin coefficient here.")]),
            P("Find the smallest positive value of $x$ for which $f(x)$ is a maximum, to 3 significant figures.".to_string(), num(PI / 2.0 - al).sf(3.0).pre("x="), ms![t!(r"M1 $x+\alpha=\frac{\pi}{2}$"), t!(r"A1 $x=${sf(PI / 2.0 - al, 3.0)}$")]),
            P(t!(r"Solve $f(x)=${c}$ for $0\le x<2\pi$, giving answers to 2 decimal places."), set(vals_of(&sols)).tol(0.012), ms![t!(r"M1 $\sin(x+${sf(al, 4.0)})=\frac{${c}}{${surdTex(R2)}}$"), "M1 Finds a second value of the bracket in range", r"M1 Subtracts $\alpha$", t!(r#"A1 $x=${sols.iter().map(|&s| dp(s, 2.0)).collect::<Vec<_>>().join(r",\; ")}$"#)])], v: [0.4f64, 2.2].iter().all(|&x| eq(a * x.sin() + b * x.cos(), R * (x + al).sin())) && deriv(&g, PI / 2.0 - al).abs() < 1e-7 }
}
fn tr2_dbl(r: &mut Rng) -> Q {
    let q = r.pick(&[-1.0f64, 1.0]);
    let k = r.int(2.0, 4.0);
    let B = 2.0 * k - q;
    let C = 1.0 - q * k;
    let sols = if q > 0.0 { [30.0, 150.0] } else { [210.0, 330.0] };
    let con = 1.0 + -q * k;
    let eqn = t!(r"\cos 2x=${co(B)}\sin x${sg(con)}");
    Q { q: t!(r"Solve the equation $${eqn}$ for $0\le x<360°$."), parts: vec![
            P("".to_string(), set(vals_of(&sols)), ms![r"M1 Uses $\cos 2x=1-2\sin^2x$", t!(r"A1 $2\sin^2x+${B}\sin x${sg(con - 1.0)}=0$"), t!(r"M1 $(2\sin x${sg(-q)})(\sin x+${k})=0$"), t!(r"A1 $\sin x=${fr(q, 2.0)}$ only, since $\sin x=${-k}$ is impossible"), t!(r#"A1 $x=${sols.iter().map(|&x| js(x)).collect::<Vec<_>>().join(r"°,\; ")}°$"#)])], v: eq(C, con) && sols.iter().all(|&x| eq(dcos(2.0 * x), B * dsin(x) + con)) }
}
fn tr2_add(r: &mut Rng) -> Q {
    let tr = [[3.0, 4.0, 5.0], [4.0, 3.0, 5.0], [5.0, 12.0, 13.0], [12.0, 5.0, 13.0], [8.0, 15.0, 17.0], [15.0, 8.0, 17.0]];
    let A1 = r.pick(&tr);
    let B1 = r.until(|r| r.pick(&tr), |&b| b[2] != A1[2]);
    let f = r.pick(&vec!["sin", "cos"]);
    let pl = r.bool();
    let H = A1[2] * B1[2];
    let n = if f == "sin" { A1[0] * B1[1] + (if pl { 1.0 } else { -1.0 }) * A1[1] * B1[0] } else { A1[1] * B1[1] - (if pl { 1.0 } else { -1.0 }) * A1[0] * B1[0] };
    Q { q: t!(r#"The acute angles $A$ and $B$ are such that $\sin A=${fr(A1[0], A1[2])}$ and $\cos B=${fr(B1[1], B1[2])}$. Without finding the angles, find the exact value of $\${f}(A${if pl { "+" } else { "-" }}B)$."#), parts: vec![
            P("".to_string(), num(frs(n, H)), ms![t!(r"B1 $\cos A=${fr(A1[1], A1[2])}$"), t!(r"B1 $\sin B=${fr(B1[0], B1[2])}$"), t!(r##"M1 $${if f == "sin" { t!(r#"\sin A\cos B${if pl { "+" } else { "-" }}\cos A\sin B"#) } else { t!(r#"\cos A\cos B${if pl { "-" } else { "+" }}\sin A\sin B"#) }}$"##), t!(r"A1 $${fr(n, H)}$")]).traps(traps![(frs(if f == "sin" { A1[0] * B1[1] - (if pl { 1.0 } else { -1.0 }) * A1[1] * B1[0] } else { A1[1] * B1[1] + (if pl { 1.0 } else { -1.0 }) * A1[0] * B1[0] }, H), "Check the sign in the addition formula.")])], v: (|| { let a = (A1[0] / A1[2]).asin();
    let b = (B1[1] / B1[2]).acos(); eq(trig(f, a + if pl { b } else { -b }), n / H) })() }
}
fn tr2_proof(r: &mut Rng) -> Q {
    let o = r.pick(&[(r"$\cosec 2\theta-\cot 2\theta\equiv\tan\theta$", vec![r"M1 Writes the left-hand side as $\frac{1-\cos 2\theta}{\sin 2\theta}$", r"M1 Uses $\cos 2\theta=1-2\sin^2\theta$ and $\sin 2\theta=2\sin\theta\cos\theta$", r"A1 $\frac{2\sin^2\theta}{2\sin\theta\cos\theta}$", r"A1 Cancels to $\frac{\sin\theta}{\cos\theta}=\tan\theta$, with no errors"], fx(|t: f64| 1.0 / (2.0 * t).sin() - 1.0 / (2.0 * t).tan() - t.tan())), (r"$\frac{\sin 2\theta}{1+\cos 2\theta}\equiv\tan\theta$", vec![r"M1 Uses $\sin 2\theta=2\sin\theta\cos\theta$", r"M1 Uses $\cos 2\theta=2\cos^2\theta-1$", r"A1 $\frac{2\sin\theta\cos\theta}{2\cos^2\theta}$", r"A1 Cancels to $\tan\theta$, with no errors"], fx(|t: f64| (2.0 * t).sin() / (1.0 + (2.0 * t).cos()) - t.tan())), (r"$\tan\theta+\cot\theta\equiv 2\cosec 2\theta$", vec![r"M1 Writes $\frac{\sin\theta}{\cos\theta}+\frac{\cos\theta}{\sin\theta}$ over a common denominator", r"A1 $\frac{\sin^2\theta+\cos^2\theta}{\sin\theta\cos\theta}=\frac{1}{\sin\theta\cos\theta}$", r"M1 Uses $\sin\theta\cos\theta=\frac{1}{2}\sin 2\theta$", r"A1 Reaches $2\cosec 2\theta$, with no errors"], fx(|t: f64| t.tan() + 1.0 / t.tan() - 2.0 / (2.0 * t).sin())), (r"$\sin 3\theta\equiv 3\sin\theta-4\sin^3\theta$", vec![r"M1 $\sin(2\theta+\theta)=\sin 2\theta\cos\theta+\cos 2\theta\sin\theta$", r"M1 Uses double angle formulae: $2\sin\theta\cos^2\theta+(1-2\sin^2\theta)\sin\theta$", r"A1 Replaces $\cos^2\theta$ with $1-\sin^2\theta$", "A1 Simplifies to the given result, with no errors"], fx(|t: f64| (3.0 * t).sin() - 3.0 * t.sin() + 4.0 * pw(t.sin(), 3.0)))]);
    Q { q: t!(r"Prove the identity ${o.0}."), parts: vec![
            P("".to_string(), written(), ms_of(&o.1))], v: [0.3f64, 0.7, 1.1].iter().all(|&t| (o.2)(t).abs() < 1e-9) }
}
// ================================================================ Parametric equations
fn prm_cart(r: &mut Rng) -> Q {
    let a = r.int(2.0, 6.0);
    let b = r.int(2.0, 6.0);
    let p = r.nz(-5.0, 5.0);
    let q = r.nz(-5.0, 5.0);
    let cir = a == b;
    Q { q: t!(r"A curve has parametric equations $x=${a}\cos t${sg(p)}$, $y=${b}\sin t${sg(q)}$, $0\le t<2\pi$. Find a Cartesian equation of the curve."), parts: vec![
            P("".to_string(), eqn(t!(r"(x${sg(-p)})^2/${a * a}+(y${sg(-q)})^2/${b * b}=1")), ms![t!(r"M1 $\cos t=\frac{x${sg(-p)}}{${a}}$ and $\sin t=\frac{y${sg(-q)}}{${b}}$"), r"M1 Uses $\sin^2t+\cos^2t=1$", t!(r#"A1 $${if cir { t!(r"(x${sg(-p)})^2+(y${sg(-q)})^2=${a * a}") } else { t!(r"\frac{(x${sg(-p)})^2}{${a * a}}+\frac{(y${sg(-q)})^2}{${b * b}}=1") }}$"#)])], v: [0.4f64, 2.0, 5.0].iter().all(|&t| eq(pw(a * t.cos(), 2.0) / a / a + pw(b * t.sin(), 2.0) / b / b, 1.0)) }
}
fn prm_tan(r: &mut Rng) -> Q {
    let a = r.nz(-5.0, 5.0);
    let b = r.nz(-9.0, 9.0);
    let t0 = r.pick(&[-2.0f64, -1.0, 1.0, 2.0]);
    let n = 3.0 * t0 * t0 + b;
    let d = 2.0 * t0;
    let x0 = t0 * t0 + a;
    let y0 = pw(t0, 3.0) + b * t0;
    if !(n != 0.0) { return Q::retry(); }
    let s = if d < 0.0 { -1.0 } else { 1.0 };
    let g = gcd(n, d);
    let N = s * n / g;
    let Dn = s * d / g;
    let C = N * x0 - Dn * y0;
    Q { q: t!(r"A curve has parametric equations $x=t^2${sg(a)}$, $y=t^3${sc(b)}t$."), parts: vec![
            P(r"Find $\frac{dy}{dx}$ in terms of $t$.".to_string(), expr(t!(r"(3t^2${sg(b)})/(2t)")).vars(&["t"]), ms!["M1 Differentiates both $x$ and $y$ with respect to $t$", r"M1 Uses $\frac{dy}{dx}=\frac{dy}{dt}\div\frac{dx}{dt}$", t!(r"A1 $\frac{3t^2${sg(b)}}{2t}$")]).traps(traps![(t!(r"(2t)/(3t^2${sg(b)})"), "Upside down: dy/dt goes on top.")]),
            P(t!(r"Find an equation of the tangent to the curve at the point where $t=${t0}$."), eqn(t!(r"${N}x-${Dn}y=${C}")), ms![t!(r"B1 The point is $(${x0},\,${y0})$"), t!(r"B1 Gradient $${fr(n, d)}$"), "M1 Uses $y-y_1=m(x-x_1)$", t!(r"A1 $${co(N)}x-${co(Dn)}y=${C}$")])], v: (|| { let h = 0.00001;
    let X = |t: f64| t * t + a;
    let Y = |t: f64| pw(t, 3.0) + b * t; eq_tol((Y(t0 + h) - Y(t0 - h)) / (X(t0 + h) - X(t0 - h)), n / d, 0.00001) && eq(N * x0 - Dn * y0, C) })() }
}
fn prm_area(r: &mut Rng) -> Q {
    let a = r.int(1.0, 4.0);
    let k = r.int(2.0, 5.0);
    let m = r.int(1.0, 3.0);
    Q { q: t!(r"The curve $C$ has parametric equations $x=${co(a)}t^2$, $y=${co(m)}t(${k}-t)$, $0\le t\le ${k}$. The region $R$ is bounded by $C$ and the $x$-axis."), parts: vec![
            P("Find the $x$-coordinate of the point, other than the origin, where $C$ meets the $x$-axis.".to_string(), num(a * k * k).pre("x="), ms![t!(r"M1 $y=0$ gives $t=${k}$"), t!(r"A1 $x=${a * k * k}$")]),
            P("Find the exact area of $R$.".to_string(), num(frs(a * m * pw(k, 4.0), 6.0)), ms![t!(r"M1 Uses $\int y\,\frac{dx}{dt}\,dt$"), t!(r"A1 $\int_0^{${k}}${co(m)}t(${k}-t)\times ${2.0 * a}t\,dt$"), t!(r"M1 Expands and integrates: $${2.0 * a * m}\left[\frac{${k}t^3}{3}-\frac{t^4}{4}\right]$"), "M1 Uses limits in $t$", t!(r"A1 $${fr(a * m * pw(k, 4.0), 6.0)}$")]).traps(traps![(frs(m * pw(k, 3.0), 6.0), "Multiply by dx/dt before integrating with respect to t.")])], v: eq_tol(integrate_n(|x: f64| { let t = (x / a).sqrt(); m * t * (k - t) }, 0.0, a * k * k, 400000.0), a * m * pw(k, 4.0) / 6.0, 0.00001) }
}
fn prm_trig(r: &mut Rng) -> Q {
    let a = r.int(2.0, 5.0);
    let b = r.int(1.0, 4.0);
    Q { q: t!(r"A curve has parametric equations $x=${a}\sin t$, $y=${co(b)}\cos 2t$, $-\frac{\pi}{2}\le t\le\frac{\pi}{2}$."), parts: vec![
            P("Find a Cartesian equation of the curve in the form $y=f(x)$.".to_string(), expr(t!(r"${b}-${2.0 * b}x^2/${a * a}")).pre("y=").show(t!(r"${b}-${fr(2.0 * b, a * a)}x^2")), ms![t!(r"M1 Uses $\cos 2t=1-2\sin^2t$"), t!(r"M1 Substitutes $\sin t=\frac{x}{${a}}$"), t!(r"A1 $y=${b}-${fr(2.0 * b, a * a)}x^2$")]),
            P("State the domain of $f$, as an inequality in $x$.".to_string(), ineq(t!(r"-${a} <= x <= ${a}"), "x"), ms![t!(r"B1 $-${a}\le x\le ${a}$")]),
            P(r"Find the exact value of $\frac{dy}{dx}$ when $t=\frac{\pi}{6}$.".to_string(), num(frs(-2.0 * b, a)), ms![t!(r"M1 $\frac{dy}{dx}=\frac{-${2.0 * b}\sin 2t}{${a}\cos t}$, or differentiates $f(x)$"), t!(r"M1 Substitutes $t=\frac{\pi}{6}$ (so $x=${fr(a, 2.0)}$)"), t!(r"A1 $${fr(-2.0 * b, a)}$")])], v: [0.2f64, -1.0].iter().all(|&t| eq(b * (2.0 * t).cos(), b - 2.0 * b * pw(a * t.sin(), 2.0) / a / a)) && eq(-4.0 * b * (a / 2.0) / (a * a), -2.0 * b / a) }
}
// ================================================================ Further differentiation
fn df2_prod(r: &mut Rng) -> Q {
    let n = r.int(2.0, 4.0);
    let k = r.int(2.0, 5.0);
    let (f, d, ms, w) = r.pick(&[(t!(r"x^${n}e^{${k}x}"), t!(r"${n}x^${n - 1.0}*e^(${k}x)+${k}x^${n}*e^(${k}x)"), vec![t!(r"M1 Uses the product rule with $u=x^${n}$, $v=e^{${k}x}$"), t!(r"A1 $${n}x^{${n - 1.0}}e^{${k}x}$"), t!(r"A1 $+${k}x^${n}e^{${k}x}$")], vec![vec![t!(r"${n * k}x^${n - 1.0}*e^(${k}x)"), "You cannot just multiply the two derivatives: use the product rule.".to_string()], vec![t!(r"${n}x^${n - 1.0}*e^(${k}x)+x^${n}*e^(${k}x)"), t!(r"The derivative of e^(${k}x) is ${k}e^(${k}x).")]]), (t!(r"x^${n}\ln x"), t!(r"${n}x^${n - 1.0}*ln(x)+x^${n - 1.0}"), vec![t!(r"M1 Uses the product rule with $u=x^${n}$, $v=\ln x$"), t!(r"A1 $${n}x^{${n - 1.0}}\ln x$"), t!(r"A1 $+x^{${n - 1.0}}$")], vec![vec![t!(r"${n}x^${n - 2.0}"), "You cannot just multiply the two derivatives: use the product rule.".to_string()]]), (t!(r"x^${n}\sin ${k}x"), t!(r"${n}x^${n - 1.0}*sin(${k}x)+${k}x^${n}*cos(${k}x)"), vec![t!(r"M1 Uses the product rule with $u=x^${n}$, $v=\sin ${k}x$"), t!(r"A1 $${n}x^{${n - 1.0}}\sin ${k}x$"), t!(r"A1 $+${k}x^${n}\cos ${k}x$")], vec![vec![t!(r"${n}x^${n - 1.0}*sin(${k}x)+x^${n}*cos(${k}x)"), t!(r"Use the chain rule: the derivative of sin ${k}x is ${k}cos ${k}x.")]])]);
    let src = plain(&f);
    Q { q: t!(r"Differentiate $y=${f}$ with respect to $x$."), parts: vec![
            P("".to_string(), expr(&d).pre(r"\frac{dy}{dx}="), ms_of(&ms)).traps(traps_of(w))], v: eq_tol(deriv(&fn_of(&src), 1.3), fn_of(&d)(1.3), 0.00001) }
}
fn df2_chain(r: &mut Rng) -> Q {
    let a = r.int(2.0, 5.0);
    let b = r.int(1.0, 7.0);
    let n = r.int(3.0, 6.0);
    let (f, src, d, show, w) = r.pick(&[(t!(r"(${a}x^2+${b})^${n}"), t!(r"(${a}x^2+${b})^${n}"), t!(r"${2.0 * a * n}x*(${a}x^2+${b})^${n - 1.0}"), t!(r"${2.0 * a * n}x(${a}x^2+${b})^${n - 1.0}"), vec![vec![t!(r"${n}*(${a}x^2+${b})^${n - 1.0}"), "Multiply by the derivative of the bracket.".to_string()]]), (t!(r"\ln(${a}x^2+${b})"), t!(r"ln(${a}x^2+${b})"), t!(r"${2.0 * a}x/(${a}x^2+${b})"), t!(r"\frac{${2.0 * a}x}{${a}x^2+${b}}"), vec![vec![t!(r"1/(${a}x^2+${b})"), "Multiply by the derivative of the bracket.".to_string()]]), (t!(r"e^{${a}x^2+${b}}"), t!(r"e^(${a}x^2+${b})"), t!(r"${2.0 * a}x*e^(${a}x^2+${b})"), t!(r"${2.0 * a}xe^{${a}x^2+${b}}"), vec![]), (t!(r"\sin^${n}${a}x"), t!(r"sin(${a}x)^${n}"), t!(r"${a * n}*sin(${a}x)^${n - 1.0}*cos(${a}x)"), t!(r"${a * n}\sin^${n - 1.0}${a}x\cos ${a}x"), vec![vec![t!(r"${n}*sin(${a}x)^${n - 1.0}*cos(${a}x)"), t!(r"There are two inner layers: also multiply by ${a}.")]])]);
    Q { q: t!(r"Given that $y=${f}$, find $\frac{dy}{dx}$."), parts: vec![
            P("".to_string(), expr(&d).lo(0.2).hi(1.2).show(&show), ms!["M1 Uses the chain rule", "M1 Multiplies by the derivative of the inner function", t!(r"A1 $${show}$")]).traps(traps_of(w))], v: eq_tol(deriv(&fn_of(&src), 0.6), fn_of(&d)(0.6), 0.00001) }
}
fn df2_quot(r: &mut Rng) -> Q {
    let [b, c] = r.pick(&[[0.0f64, 4.0], [0.0, 9.0], [0.0, 16.0], [1.0, 3.0], [1.0, 8.0], [2.0, 5.0], [3.0, 7.0], [-1.0, 3.0], [-2.0, 5.0], [-1.0, 8.0], [1.0, 15.0], [-3.0, 7.0], [0.0, 25.0], [2.0, 12.0]]);
    let R = (b * b + c).sqrt();
    let p = -b - R;
    let q = -b + R;
    let top = poly(&[1.0, b]);
    Q { q: t!(r"A curve has equation $y=\frac{${top}}{x^2+${c}}$."), parts: vec![
            P(r"Find $\frac{dy}{dx}$, giving your answer as a single fraction.".to_string(), expr(t!(r"(${poly(&[-1.0, -2.0 * b, c])})/(x^2+${c})^2")), ms!["M1 Uses the quotient rule", t!(r#"A1 $\frac{(x^2+${c})-2x${if b != 0.0 { t!(r"(${top})") } else { r"\times x".to_string() }}}{(x^2+${c})^2}$"#), t!(r"A1 $\frac{${poly(&[-1.0, -2.0 * b, c])}}{(x^2+${c})^2}$")]).traps(traps![(t!(r"(${poly(&[1.0, 2.0 * b, -c])})/(x^2+${c})^2"), "The quotient rule is vu′ − uv′: you have subtracted the wrong way round.")]),
            P("Find the $x$-coordinates of the stationary points.".to_string(), set(vals![p, q]), ms![t!(r"M1 Sets the numerator equal to zero"), t!(r"M1 $(x${sg(-p)})(x${sg(-q)})=0$"), t!(r"A1 $x=${p}$ and $x=${q}$")])], v: (|| { let f = |x: f64| (x + b) / (x * x + c); deriv(&f, p).abs() < 1e-9 && deriv(&f, q).abs() < 1e-9 && eq_tol(deriv(&f, 1.2), (-1.44 - 2.4 * b + c) / pw(1.44 + c, 2.0), 0.000001) })() }
}
fn df2_imp(r: &mut Rng) -> Q {
    let [a, b, x0, y0] = r.until(|r| [r.nz(-3.0, 3.0), r.int(1.0, 3.0), r.nz(-3.0, 3.0), r.nz(-3.0, 3.0)], |&[a, b, x, y]| a * x + 2.0 * b * y != 0.0 && 2.0 * x + a * y != 0.0);
    let c = x0 * x0 + a * x0 * y0 + b * y0 * y0;
    let n = -(2.0 * x0 + a * y0);
    let d = a * x0 + 2.0 * b * y0;
    if c <= 0.0 { return Q::retry(); }
    let s = if d < 0.0 { -1.0 } else { 1.0 };
    let g = gcd(n, d);
    let N = s * n / g;
    let Dn = s * d / g;
    let C = N * x0 - Dn * y0;
    Q { q: t!(r"The curve $C$ has equation $x^2${sc(a)}xy+${co(b)}y^2=${c}$."), parts: vec![
            P(r"Find $\frac{dy}{dx}$ in terms of $x$ and $y$.".to_string(), expr(t!(r"-(2x${sg(a)}*y)/(${a}*x+${2.0 * b}y)")).vars(&["x", "y"]).lo(1.0).hi(1.9).show(t!(r"-\frac{2x${sc(a)}y}{${co(a)}x+${2.0 * b}y}")), ms![t!(r"B1 $${co(b)}y^2\to ${2.0 * b}y\frac{dy}{dx}$"), t!(r"M1 Product rule: $${co(a)}xy\to ${co(a)}x\frac{dy}{dx}${sc(a)}y$"), r"M1 Collects the $\frac{dy}{dx}$ terms", t!(r"A1 $\frac{dy}{dx}=-\frac{2x${sc(a)}y}{${co(a)}x+${2.0 * b}y}$")]),
            P(t!(r"Find the gradient of $C$ at the point $P(${x0},\,${y0})$."), num(frs(n, d)), ms![t!(r"B1 $${fr(n, d)}$")]),
            P("Find an equation of the normal to $C$ at $P$.".to_string(), eqn(t!(r#"${Dn}x${if N > 0.0 { "+" } else { "-" }}${N.abs()}y=${Dn * x0 + N * y0}"#)), ms![t!(r"M1 Normal gradient $${fr(-d, n)}$"), "M1 Uses $y-y_1=m(x-x_1)$", t!(r"A1 $${co(Dn)}x${sc(N)}y=${Dn * x0 + N * y0}$")]).traps(traps![])], v: (|| { let F = |x: f64, y: f64| x * x + a * x * y + b * y * y;
    let h = 0.00001;
    let Fx = (F(x0 + h, y0) - F(x0 - h, y0)) / 2.0 / h;
    let Fy = (F(x0, y0 + h) - F(x0, y0 - h)) / 2.0 / h; eq_tol(-Fx / Fy, n / d, 0.00001) && eq(F(x0, y0), c) && eq(N * x0 - Dn * y0, C) })() }
}
fn df2_rate(r: &mut Rng) -> Q {
    let R = r.int(3.0, 12.0);
    let k = r.int(2.0, 9.0) * 10.0;
    let dr = k / (4.0 * PI * R * R);
    let dS = 8.0 * PI * R * dr;
    Q { q: t!(r"A spherical balloon is inflated so that its volume increases at a constant rate of ${k} cm³ s⁻¹. At time $t$ seconds its radius is $r$ cm. [The volume of a sphere is $\frac{4}{3}\pi r^3$ and its surface area is $4\pi r^2$.]"), parts: vec![
            P(t!(r"Find the rate of increase of the radius when $r=${R}$, to 3 significant figures."), num(dr).sf(3.0).unit("cm s⁻¹"), ms![r"B1 $\frac{dV}{dr}=4\pi r^2$", r"M1 $\frac{dr}{dt}=\frac{dV}{dt}\div\frac{dV}{dr}$", t!(r"A1 $\frac{${k}}{4\pi\times ${R}^2}=${sf(dr, 3.0)}$")]),
            P("Find the rate of increase of the surface area at this instant, to 3 significant figures.".to_string(), num(dS).sf(3.0).unit("cm² s⁻¹"), ms![r"M1 $\frac{dS}{dt}=8\pi r\times\frac{dr}{dt}$", t!(r"A1 $${sf(dS, 3.0)}$")])], v: (|| { let rad = |V: f64| (3.0 * V / 4.0 / PI).cbrt();
    let V0 = 4.0 / 3.0 * PI * pw(R, 3.0); eq_tol(deriv_h(|t: f64| rad(V0 + k * t), 0.0, 0.001), dr, 0.00001) && eq_tol(deriv_h(|t: f64| 4.0 * PI * pw(rad(V0 + k * t), 2.0), 0.0, 0.001), dS, 0.00001) })() }
}
fn df2_inflex(r: &mut Rng) -> Q {
    let a = r.nz(-4.0, 4.0);
    let k = r.int(1.0, 2.0);
    let xs = [1.0 - a * k, k];
    let xi = [2.0 - a * k, k];
    let yS = t!(r"e^(${frs(-(1.0 - a * k), 1.0)})/${k}");
    Q { q: t!(r"A curve has equation $y=(x${sg(a)})e^{-${co(k)}x}$."), parts: vec![
            P(r"Find $\frac{dy}{dx}$.".to_string(), expr(t!(r"(1-${k}*(x${sg(a)}))*e^(-${k}x)")).show(t!(r"(${poly(&[-k, 1.0 - a * k])})e^{-${co(k)}x}")), ms!["M1 Uses the product rule", t!(r"A1 $e^{-${co(k)}x}-${co(k)}(x${sg(a)})e^{-${co(k)}x}$")]),
            P("Find the exact coordinates of the stationary point. Enter $(x, y)$.".to_string(), pt(vals![frs(xs[0], xs[1]), &yS]), ms![t!(r"M1 $1-${co(k)}(x${sg(a)})=0$, because $e^{-${co(k)}x}\ne 0$"), t!(r#"A1 $\left(${fr(xs[0], xs[1])},\; ${if k == 1.0 { "" } else { r"\frac{1}{2}" }}e^{${-(1.0 - a * k)}}\right)$"#)]),
            P("Find the $x$-coordinate of the point of inflection.".to_string(), num(frs(xi[0], xi[1])).pre("x="), ms![t!(r"M1 Differentiates again"), t!(r"M1 $\frac{d^2y}{dx^2}=e^{-${co(k)}x}\left(${poly(&[k * k, a * k * k - 2.0 * k])}\right)=0$"), t!(r"A1 $x=${fr(xi[0], xi[1])}$, where the second derivative changes sign")])], v: (|| { let f = |x: f64| (x + a) * (-k * x).exp();
    let s = xs[0] / k;
    let i = xi[0] / k; deriv(&f, s).abs() < 0.000001 && deriv2(&f, i).abs() < 0.001 * (1.0 + f(i).abs()) && eq(f(s), val(&yS)) })() }
}
// ================================================================ Further integration
fn in2_parts(r: &mut Rng) -> Q {
    let k = r.int(2.0, 5.0);
    let (f, F, show, ms) = r.pick(&[(t!(r"xe^{${k}x}"), t!(r"x*e^(${k}x)/${k}-e^(${k}x)/${k * k}"), t!(r"\frac{1}{${k}}xe^{${k}x}-\frac{1}{${k * k}}e^{${k}x}"), vec![t!(r"M1 Parts with $u=x$, $\frac{dv}{dx}=e^{${k}x}$"), t!(r"A1 $\frac{1}{${k}}xe^{${k}x}-\int\frac{1}{${k}}e^{${k}x}\,dx$")]), (t!(r"x\cos ${k}x"), t!(r"x*sin(${k}x)/${k}+cos(${k}x)/${k * k}"), t!(r"\frac{1}{${k}}x\sin ${k}x+\frac{1}{${k * k}}\cos ${k}x"), vec![t!(r"M1 Parts with $u=x$, $\frac{dv}{dx}=\cos ${k}x$"), t!(r"A1 $\frac{1}{${k}}x\sin ${k}x-\int\frac{1}{${k}}\sin ${k}x\,dx$")]), (t!(r"x\sin ${k}x"), t!(r"-x*cos(${k}x)/${k}+sin(${k}x)/${k * k}"), t!(r"-\frac{1}{${k}}x\cos ${k}x+\frac{1}{${k * k}}\sin ${k}x"), vec![t!(r"M1 Parts with $u=x$, $\frac{dv}{dx}=\sin ${k}x$"), t!(r"A1 $-\frac{1}{${k}}x\cos ${k}x+\int\frac{1}{${k}}\cos ${k}x\,dx$")])]);
    let src = plain(&f);
    Q { q: t!(r"Find $\int ${f}\,dx$."), parts: vec![
            P("".to_string(), expr(&F).plus_c().show(&show), cat(&ms, &ms!["M1 Completes the second integral", t!(r"A1 $${show}+c$")]))], v: eq_tol(deriv(&fn_of(&F), 0.8), fn_of(&src)(0.8), 0.000001) }
}
fn in2_pf(r: &mut Rng) -> Q {
    let [a, b, M, N] = r.until(|r| [r.int(1.0, 4.0), r.int(1.0, 5.0), r.nz(-3.0, 4.0), r.nz(-3.0, 4.0)], |&[a, b, M, N]| a < b && M + N != 0.0);
    let p = 0.0;
    let q = r.int(1.0, 4.0);
    let n1 = q + a;
    let d1 = p + a;
    let n2 = q + b;
    let d2 = p + b;
    let top = (if M > 0.0 { pw(n1, M) } else { pw(d1, -M) }) * (if N > 0.0 { pw(n2, N) } else { pw(d2, -N) });
    let bot = (if M > 0.0 { pw(d1, M) } else { pw(n1, -M) }) * (if N > 0.0 { pw(d2, N) } else { pw(n2, -N) });
    if top == bot || top / gcd(top, bot) > 3000.0 || bot / gcd(top, bot) > 3000.0 { return Q::retry(); }
    Q { q: t!(r"$f(x)=\frac{${poly(&[M + N, M * b + N * a])}}{(x+${a})(x+${b})}$"), parts: vec![
            P(t!(r"Express $f(x)$ in the form $\frac{A}{x+${a}}+\frac{B}{x+${b}}$. Enter $(A, B)$."), pt(vals![M, N]), ms![t!(r"M1 $${poly(&[M + N, M * b + N * a])}\equiv A(x+${b})+B(x+${a})$"), t!(r"A1 $A=${M}$"), t!(r"A1 $B=${N}$")]),
            P(t!(r"Hence find the exact value of $\int_0^{${q}}f(x)\,dx$, giving your answer in the form $\ln k$."), num(t!(r"ln(${frs(top, bot)})")).show(t!(r#"\ln ${if fr(top, bot).starts_with('\\') { t!(r"\left(${fr(top, bot)}\right)") } else { fr(top, bot) }}"#)), ms!["M1 Integrates to logarithms", t!(r"A1 $${co(M)}\ln(x+${a})${sc(N)}\ln(x+${b})$"), t!(r"M1 Substitutes limits and uses log laws"), t!(r"A1 $\ln\left(${fr(top, bot)}\right)$")])], v: eq(integrate(|x: f64| ((M + N) * x + M * b + N * a) / ((x + a) * (x + b)), 0.0, q), (top / bot).ln()) }
}
fn in2_sub(r: &mut Rng) -> Q {
    let m = r.int(1.0, 3.0);
    let n = r.int(m + 1.0, 4.0);
    let a = m * m;
    let b = n * n - m * m;
    let num = 6.0 * (pw(n, 5.0) - pw(m, 5.0)) - 10.0 * a * (pw(n, 3.0) - pw(m, 3.0));
    Q { q: t!(r"Use the substitution $u=x+${a}$ to find the exact value of $\int_0^{${b}}x\sqrt{x+${a}}\,dx$."), parts: vec![
            P("".to_string(), ans(frs(num, 15.0)), ms![t!(r"B1 $\frac{du}{dx}=1$ and $x=u-${a}$"), t!(r"B1 New limits: $u=${a}$ and $u=${n * n}$"), t!(r"M1 $\int(u-${a})u^{\frac{1}{2}}\,du=\int\left(u^{\frac{3}{2}}-${co(a)}u^{\frac{1}{2}}\right)du$"), t!(r"A1 $\left[\frac{2}{5}u^{\frac{5}{2}}-${fr(2.0 * a, 3.0)}u^{\frac{3}{2}}\right]$"), "M1 Substitutes the limits in $u$ and subtracts", t!(r"A1 $${fr(num, 15.0)}$")])], v: eq(integrate(|x: f64| x * (x + a).sqrt(), 0.0, b), num / 15.0) }
}
fn in2_trig(r: &mut Rng) -> Q {
    let f = r.pick(&vec!["sin", "cos"]);
    let k = r.int(1.0, 3.0);
    let s = if f == "sin" { -1.0 } else { 1.0 };
    Q { q: t!(r#"Find the exact value of $\int_0^{${pit(1.0, 4.0 * k)}}\${f}^2${if k == 1.0 { "".to_string() } else { js(k) }}x\,dx$."#), parts: vec![
            P("Type pi for π.".to_string(), num(t!(r#"pi/${8.0 * k}${if s > 0.0 { "+" } else { "-" }}1/${4.0 * k}"#)).show(t!(r#"${pit(1.0, 8.0 * k)}${if s > 0.0 { "+" } else { "-" }}\frac{1}{${4.0 * k}}"#)), ms![t!(r#"M1 $\${f}^2${if k == 1.0 { "".to_string() } else { js(k) }}x=\frac{1}{2}(1${if s > 0.0 { "+" } else { "-" }}\cos ${2.0 * k}x)$"#), t!(r#"A1 $\left[\frac{1}{2}x${if s > 0.0 { "+" } else { "-" }}\frac{1}{${4.0 * k}}\sin ${2.0 * k}x\right]$"#), "M1 Substitutes both limits", t!(r#"A1 $${pit(1.0, 8.0 * k)}${if s > 0.0 { "+" } else { "-" }}\frac{1}{${4.0 * k}}$"#)]).traps(traps![(t!(r#"pi/${8.0 * k}${if s > 0.0 { "-" } else { "+" }}1/${4.0 * k}"#), "You have used the identity for the other function: check the sign.")])], v: eq(integrate(|x: f64| pw(trig(f, k * x), 2.0), 0.0, PI / 4.0 / k), PI / 8.0 / k + s / 4.0 / k) }
}
fn in2_log(r: &mut Rng) -> Q {
    let n = r.int(1.0, 4.0);
    let m = n + 1.0;
    Q { q: t!(r#"Find the exact value of $\int_1^e x${if n > 1.0 { t!(r"^${n}") } else { "".to_string() }}\ln x\,dx$."#), parts: vec![
            P("Type e for e, for example (e^2+1)/4.".to_string(), num(t!(r"(${n}*e^${m}+1)/${m * m}")).show(t!(r"\frac{${co(n)}e^${m}+1}{${m * m}}")), ms![t!(r#"M1 Parts with $u=\ln x$, $\frac{dv}{dx}=x${if n > 1.0 { t!(r"^${n}") } else { "".to_string() }}$"#), t!(r"A1 $\left[\frac{x^${m}}{${m}}\ln x\right]-\int\frac{x^${n}}{${m}}\,dx$"), t!(r"A1 $\left[\frac{x^${m}}{${m}}\ln x-\frac{x^${m}}{${m * m}}\right]_1^e$"), t!(r"A1 $\frac{${co(n)}e^${m}+1}{${m * m}}$")])], v: eq(integrate(|x: f64| pw(x, n) * x.ln(), 1.0, std::f64::consts::E), (n * pw(std::f64::consts::E, m) + 1.0) / m / m) }
}
fn in2_rev(r: &mut Rng) -> Q {
    let a = r.int(2.0, 5.0);
    let b = r.int(1.0, 9.0);
    let j = r.int(1.0, 4.0);
    let (f, src, F, show, w) = r.pick(&[(t!(r"\frac{${2.0 * j}x}{x^2+${b}}"), t!(r"${2.0 * j}x/(x^2+${b})"), t!(r"${j}*ln(x^2+${b})"), t!(r"${co(j)}\ln(x^2+${b})"), vec![]), (t!(r"\frac{${a * j}}{${a}x+${b}}"), t!(r"${a * j}/(${a}x+${b})"), t!(r"${j}*ln(${a}x+${b})"), t!(r"${co(j)}\ln|${a}x+${b}|"), vec![vec![t!(r"${a * j}*ln(${a}x+${b})"), t!(r"Divide by ${a}: differentiate your answer to check.")]]), (t!(r"${j * a * 5.0}(${a}x+${b})^4"), t!(r"${j * a * 5.0}*(${a}x+${b})^4"), t!(r"${j}*(${a}x+${b})^5"), t!(r"${co(j)}(${a}x+${b})^5"), vec![]), (t!(r"${2.0 * j}xe^{x^2+${b}}"), t!(r"${2.0 * j}x*e^(x^2+${b})"), t!(r"${j}*e^(x^2+${b})"), t!(r"${co(j)}e^{x^2+${b}}"), vec![])]);
    Q { q: t!(r"Find $\int ${f}\,dx$."), parts: vec![
            P("".to_string(), expr(&F).plus_c().show(&show).hi(1.6), ms!["M1 Recognises the reverse chain rule and gives the correct form", "A1 Correct coefficient", t!(r"A1 $${show}+c$")]).traps(traps_of(w))], v: eq_tol(deriv(&fn_of(&F), 0.9), fn_of(&src)(0.9), 0.000001) }
}
// ================================================================ Differential equations
fn deq_sep(r: &mut Rng) -> Q {
    let y0 = r.int(2.0, 6.0);
    let k = r.int(1.0, 3.0);
    let v1 = r.bool();
    if v1 { Q { q: t!(r"Given that $\frac{dy}{dx}=${2.0 * k}xy$ and that $y=${y0}$ when $x=0$, find $y$ in terms of $x$."), parts: vec![
            P("".to_string(), expr(t!(r"${y0}e^(${k}x^2)")).lo(0.1).hi(1.2).pre("y=").show(t!(r"${y0}e^{${co(k)}x^2}")), ms![t!(r"M1 Separates: $\int\frac{1}{y}\,dy=\int ${2.0 * k}x\,dx$"), t!(r"A1 $\ln y=${co(k)}x^2+c$"), t!(r"M1 Uses $x=0$, $y=${y0}$: $c=\ln ${y0}$"), t!(r"A1 $y=${y0}e^{${co(k)}x^2}$")]).traps(traps![(t!(r"e^(${k}x^2)+${y0 - 1.0}"), "The constant becomes a multiplier, not something you add at the end.")])], v: (|| { let f = |x: f64| y0 * (k * x * x).exp(); eq_tol(deriv(&f, 0.7), 2.0 * k * 0.7 * f(0.7), 0.000001) && f(0.0) == y0 })() } } else { Q { q: t!(r"Given that $\frac{dy}{dx}=-${2.0 * k}xy^2$ and that $y=${fr(1.0, y0)}$ when $x=0$, find $y$ in terms of $x$."), parts: vec![
            P("".to_string(), expr(t!(r"1/(${k}x^2+${y0})")).pre("y="), ms![t!(r"M1 Separates: $\int -y^{-2}\,dy=\int ${2.0 * k}x\,dx$"), t!(r"A1 $\frac{1}{y}=${co(k)}x^2+c$"), t!(r"M1 Uses $x=0$, $y=${fr(1.0, y0)}$: $c=${y0}$"), t!(r"A1 $y=\frac{1}{${co(k)}x^2+${y0}}$")])], v: (|| { let f = |x: f64| 1.0 / (k * x * x + y0); eq_tol(deriv(&f, 0.7), -2.0 * k * 0.7 * pw(f(0.7), 2.0), 0.000001) })() } }
}
fn deq_cool(r: &mut Rng) -> Q {
    let Ts = r.int(18.0, 23.0);
    let T0 = r.int(75.0, 95.0);
    let t1 = r.int(4.0, 9.0);
    let T1 = r.int(55.0, 68.0);
    let k = ((T0 - Ts) / (T1 - Ts)).ln() / t1;
    let T2 = r.int(32.0, 45.0);
    let t2 = ((T0 - Ts) / (T2 - Ts)).ln() / k;
    Q { q: t!(r"A cup of tea cools in a room kept at ${Ts}°C. The rate of decrease of its temperature, $\theta$°C, is proportional to the difference between $\theta$ and the room temperature. Initially $\theta=${T0}$, and $t$ is the time in minutes."), parts: vec![
            P(t!(r"Show that $\theta=${Ts}+${T0 - Ts}e^{-kt}$, where $k$ is a positive constant."), written(), ms![t!(r"B1 $\frac{d\theta}{dt}=-k(\theta-${Ts})$"), t!(r"M1 Separates: $\int\frac{1}{\theta-${Ts}}\,d\theta=-\int k\,dt$"), t!(r"A1 $\ln(\theta-${Ts})=-kt+c$"), t!(r"A1 Uses $t=0$, $\theta=${T0}$ and rearranges to the given result")]),
            P(t!(r"After ${t1} minutes the temperature is ${T1}°C. Find $k$, to 3 significant figures."), num(k).sf(3.0).pre("k="), ms![t!(r"M1 $${T1 - Ts}=${T0 - Ts}e^{-${t1}k}$"), t!(r"A1 $k=${sf(k, 3.0)}$")]).traps(traps![((T0 / T1).ln() / t1, "Subtract the room temperature first.")]),
            P(t!(r"Find the time taken for the tea to cool to ${T2}°C, to 3 significant figures."), num(t2).tol(t2 * 0.012).show(sf(t2, 3.0)).unit("minutes"), ms![t!(r"M1 $${T2 - Ts}=${T0 - Ts}e^{-kt}$"), t!(r"A1 $t=${sf(t2, 3.0)}$ minutes")]),
            P("State the temperature the tea approaches as $t$ becomes large.".to_string(), num(Ts).unit("°C"), ms![t!(r"B1 ${Ts}°C, the room temperature")])], v: (|| { let f = |t: f64| Ts + (T0 - Ts) * (-k * t).exp(); eq(f(t1), T1) && eq(f(t2), T2) && eq_tol(deriv(&f, 3.0), -k * (f(3.0) - Ts), 0.000001) })() }
}
fn deq_tank(r: &mut Rng) -> Q {
    let [H, h] = r.until(|r| [r.int(4.0, 9.0), r.int(2.0, 8.0)], |&[H, h]| h < H);
    let t1 = r.pick(&[5.0f64, 10.0, 20.0]);
    let k = 2.0 * (H - h) / t1;
    let te = 2.0 * H / k;
    Q { q: t!(r"Water drains from a tank through a hole in its base. The depth of water, $h$ cm, after $t$ minutes satisfies $\frac{dh}{dt}=-k\sqrt{h}$, where $k$ is a positive constant. Initially the depth is ${H * H} cm, and after ${t1} minutes it is ${h * h} cm."), parts: vec![
            P(t!(r"Show that $2\sqrt{h}=${2.0 * H}-kt$."), written(), ms![r"M1 Separates: $\int h^{-\frac{1}{2}}\,dh=-\int k\,dt$", r"A1 $2\sqrt{h}=-kt+c$", t!(r"A1 Uses $t=0$, $h=${H * H}$ to find $c=${2.0 * H}$ and reaches the given result")]),
            P("Find the value of $k$.".to_string(), num(frs(2.0 * (H - h), t1)).pre("k="), ms![t!(r"M1 $${2.0 * h}=${2.0 * H}-${t1}k$"), t!(r"A1 $k=${fr(2.0 * (H - h), t1)}$")]),
            P("Find the time taken for the tank to empty.".to_string(), num(frs(t1 * H, H - h)).unit("minutes"), ms![t!(r"M1 Sets $h=0$: $t=\frac{${2.0 * H}}{k}$"), t!(r"A1 $t=${fr(t1 * H, H - h)}$ minutes")])], v: (|| { let f = |t: f64| pw((2.0 * H - k * t) / 2.0, 2.0); eq(f(t1), h * h) && eq_tol(deriv(&f, 1.0), -k * f(1.0).sqrt(), 0.000001) && eq(te, t1 * H / (H - h)) })() }
}
fn deq_log(r: &mut Rng) -> Q {
    let M = r.pick(&[5.0f64, 8.0, 10.0, 12.0]);
    let P0 = r.int(1.0, 2.0);
    let k = r.pick(&[10.0f64, 20.0, 25.0, 40.0]);
    let P1 = r.int((M / 2.0).ceil(), M - 2.0);
    let q = M / k;
    let B = (M - P0) / P0;
    let t = (B * P1 / (M - P1)).ln() / q;
    Q { q: t!(r"The population of a colony of seabirds, $P$ thousand, $t$ years after monitoring began is modelled by $\frac{dP}{dt}=\frac{1}{${k}}P(${M}-P)$. Initially there were ${P0} thousand birds."), parts: vec![
            P(t!(r"Given that $\frac{1}{P(${M}-P)}\equiv\frac{A}{P}+\frac{B}{${M}-P}$, find $A$ and $B$. Enter $(A, B)$."), pt(vals![frs(1.0, M), frs(1.0, M)]), ms![t!(r"M1 $1\equiv A(${M}-P)+BP$"), t!(r"A1 $A=B=${fr(1.0, M)}$")]),
            P(t!(r"Find the time taken for the population to reach ${P1} thousand, to 3 significant figures."), num(t).tol(t * 0.008).show(sf(t, 3.0)).unit("years"), ms![t!(r"M1 Separates the variables: $\int\frac{${k}}{P(${M}-P)}\,dP=\int dt$"), t!(r"M1 Integrates to $${fr(k, M)}\left(\ln P-\ln(${M}-P)\right)=t+c$"), "A1 Correct integration including signs", t!(r"M1 Uses $t=0$, $P=${P0}$ to find $c$"), t!(r"A1 $t=${sf(t, 3.0)}$ years")]),
            P("State the size, in thousands, that the population approaches in the long term.".to_string(), num(M).unit("thousand"), ms![t!(r"B1 ${M} thousand")])], v: eq(integrate(|p: f64| k / (p * (M - p)), P0, P1), t) }
}
// ================================================================ Numerical methods
fn num_newton(r: &mut Rng) -> Q {
    let [a, b] = r.until(|r| [r.int(2.0, 7.0), r.int(1.0, 9.0)], |&[a, b]| { let f = |x: f64| pw(x, 3.0) - a * x - b; [2.0f64, 3.0].iter().any(|&n| f(n) < 0.0 && f(n + 1.0) > 0.0) });
    let f = |x: f64| pw(x, 3.0) - a * x - b;
    let g = |x: f64| 3.0 * x * x - a;
    let n = if f(2.0) < 0.0 && f(3.0) > 0.0 { 2.0 } else { 3.0 };
    let x0 = n + (if r.bool() { 1.0 } else { 0.0 });
    let x1 = x0 - f(x0) / g(x0);
    let x2 = x1 - f(x1) / g(x1);
    Q { q: t!(r"$f(x)=x^3-${a}x-${b}$. The equation $f(x)=0$ has a root $\alpha$ in the interval $[${n},\,${n + 1.0}]$."), parts: vec![
            P("Show that this interval contains a root.".to_string(), written(), ms![t!(r"M1 Evaluates $f(${n})=${f(n)}$ and $f(${n + 1.0})=${f(n + 1.0)}$"), "A1 Change of sign, $f$ is continuous, so there is a root in the interval"]),
            P(t!(r"Taking $x_1=${x0}$ as a first approximation, use the Newton–Raphson method once to find a second approximation, $x_2$, to 4 significant figures."), num(x1).sf(4.0).pre("x_2="), ms![t!(r"B1 $f'(x)=3x^2-${a}$"), t!(r"M1 $${x0}-\frac{${f(x0)}}{${g(x0)}}$"), t!(r"A1 $x_2=${sf(x1, 4.0)}$")]).traps(traps![(x0 + f(x0) / g(x0), "Newton–Raphson subtracts f(x)/f′(x).")]),
            P("Apply the method again to find $x_3$, to 4 significant figures.".to_string(), num(x2).tol(0.0012).show(sf(x2, 4.0)).pre("x_3="), ms![t!(r"M1 Uses $x_2$ in the formula"), t!(r"A1 $x_3=${sf(x2, 4.0)}$")])], v: (|| { let rt = bisect(&f, n, n + 1.0); f(n) < 0.0 && f(n + 1.0) > 0.0 && (x2 - rt).abs() <= (x1 - rt).abs() })() }
}
fn num_trap(r: &mut Rng) -> Q {
    let a = r.int(0.0, 1.0);
    let n = 4.0;
    let h = r.pick(&[0.5f64, 0.25]);
    let (t, f, cx) = r.pick(&[(t!(r"e^{x^2}"), fx(|x: f64| (x * x).exp()), 1.0), (t!(r"\sqrt{x^3+1}"), fx(|x: f64| (pw(x, 3.0) + 1.0).sqrt()), 1.0), (t!(r"\ln(x+2)"), fx(|x: f64| (x + 2.0).ln()), -1.0), (t!(r"\frac{6}{x+1}"), fx(|x: f64| 6.0 / (x + 1.0)), 1.0), (t!(r"2^x"), fx(|x: f64| pw(2.0, x)), 1.0), (t!(r"\sqrt{x+1}"), fx(|x: f64| (x + 1.0).sqrt()), -1.0)]);
    let xs = [0.0f64, 1.0, 2.0, 3.0, 4.0].iter().map(|&i| a + i * h).collect::<Vec<_>>();
    let ys = xs.iter().map(|&x| prec_num(f(x), 4.0)).collect::<Vec<_>>();
    let b = a + n * h;
    let E = |y: &[f64]| h / 2.0 * (y[0] + y[4] + 2.0 * (y[1] + y[2] + y[3]));
    let est = E(&xs.iter().map(|&x| f(x)).collect::<Vec<_>>());
    Q { q: t!(r#"The table shows values of $y=${t}$.${dia::table(&[dia::row("$x$", &xs.iter().map(|&x| nm(x)).collect::<Vec<_>>()), dia::row("$y$", &xs.iter().map(|&x| sf(f(x), 4.0)).collect::<Vec<_>>())])}"#), parts: vec![
            P(t!(r"Use the trapezium rule with all the values in the table to estimate $\int_{${a}}^{${nm(b)}}${t}\,dx$. Give your answer to 3 significant figures."), num(est).tol(0.6 * pw(10.0, est.log10().floor() - 2.0)).show(sf(est, 3.0)), ms![t!(r"B1 $h=${h}$"), t!(r"M1 $\frac{${h}}{2}\left(${sf(ys[0], 4.0)}+${sf(ys[4], 4.0)}+2(\ldots)\right)$"), t!(r"A1 $${sf(est, 3.0)}$")]).traps(traps![(est * 2.0 / 1.0, "Remember the half in h/2."), (h / 2.0 * ys.iter().fold(0.0, |p: f64, &c| p + c), "Double all the middle values.")]),
            P("Is this an over-estimate or an under-estimate, and why?".to_string(), mcq(r, t!(r#"${if cx > 0.0 { "Over" } else { "Under" }}-estimate, because the curve is ${if cx > 0.0 { "convex" } else { "concave" }}, so the trapezia lie ${if cx > 0.0 { "above" } else { "below" }} it"#), ms![t!(r#"${if cx > 0.0 { "Under" } else { "Over" }}-estimate, because the curve is ${if cx > 0.0 { "convex" } else { "concave" }}, so the trapezia lie ${if cx > 0.0 { "below" } else { "above" }} it"#), t!(r#"${if cx > 0.0 { "Under" } else { "Over" }}-estimate, because only four strips were used"#)]), ms![t!(r#"B1 ${if cx > 0.0 { "Over" } else { "Under" }}-estimate: the curve is ${if cx > 0.0 { "convex" } else { "concave" }}"#)])], v: (|| { let I = integrate(&*f, a, b); if cx > 0.0 { est > I } else { est < I } })() }
}
fn num_iter(r: &mut Rng) -> Q {
    let [a, b] = r.until(|r| [r.int(2.0, 8.0), r.int(1.0, 12.0)], |&[a, b]| { 
    let rt = bisect(|x: f64| pw(x, 3.0) - a * x - b, 1.0, 8.0); a / 3.0 / rt / rt < 0.6 });
    let rt = bisect(|x: f64| pw(x, 3.0) - a * x - b, 1.0, 8.0);
    let x1 = rnd(rt);
    let g = |x: f64| (a * x + b).cbrt();
    let x2 = g(x1);
    let x3 = g(x2);
    let x4 = g(x3);
    if (x1 - rt).abs() < 0.06 { return Q::retry(); }
    Q { q: t!(r"The equation $x^3-${a}x-${b}=0$ has one positive root, $\alpha$."), parts: vec![
            P(t!(r"Show that the equation can be rearranged to give $x=\sqrt[3]{${a}x+${b}}$."), written(), ms![t!(r"B1 $x^3=${a}x+${b}$, then takes the cube root")]),
            P(t!(r"Use the iteration $x_{n+1}=\sqrt[3]{${a}x_n+${b}}$ with $x_1=${x1}$ to find $x_2$, $x_3$ and $x_4$ to 4 decimal places. Enter $(x_2, x_3, x_4)$."), pt(vals![x2, x3, x4]).tol(0.00012), ms![t!(r"M1 Substitutes $x_1=${x1}$"), t!(r"A1 $x_2=${dp(x2, 4.0)}$"), t!(r"A1 $x_3=${dp(x3, 4.0)}$, $x_4=${dp(x4, 4.0)}$")]),
            P(r"Continue the iteration to find $\alpha$ correct to 3 decimal places.".to_string(), num(rt).dp(3.0).pre(r"\alpha="), ms!["M1 Continues until successive values agree to 3 decimal places, or uses a sign change", t!(r"A1 $\alpha=${dp(rt, 3.0)}$")])], v: (|| { let mut x = x1; { let mut i = 0.0; while i < 200.0 { x = g(x); i += 1.0; } } eq(x, rt) })() }
}
// ================================================================ Vectors in 3D
fn ve3_dist(r: &mut Rng) -> Q {
    let [A1, d] = r.until(|r| [[r.int(-5.0, 5.0), r.int(-5.0, 5.0), r.int(-5.0, 5.0)], [r.nz(-6.0, 6.0), r.nz(-6.0, 6.0), r.nz(-6.0, 6.0)]], |&[_, d]| !isSq(pw(d[0], 2.0) + pw(d[1], 2.0) + pw(d[2], 2.0)));
    let n = d.iter().fold(0.0, |s: f64, &x| s + x * x);
    let B = A1.iter().enumerate().map(|(i__, &x)| { let i = i__ as f64; x + d[(i) as usize] }).collect::<Vec<_>>();
    Q { q: t!(r#"The points $A$ and $B$ have coordinates $(${A1.iter().map(|&x| js(x)).collect::<Vec<_>>().join(r",\,")})$ and $(${B.iter().map(|&x| js(x)).collect::<Vec<_>>().join(r",\,")})$. Find the exact length of $AB$."#), parts: vec![
            P("".to_string(), num(t!(r"sqrt(${n})")).show(surdTex(n)), ms![t!(r"M1 $\overrightarrow{AB}=${ijk(&d)}$"), t!(r#"M1 $\sqrt{${d.iter().map(|&x| t!(r"${x.abs()}^2")).collect::<Vec<_>>().join("+")}}$"#), t!(r"A1 $${surdTex(n)}$")])], v: eq(hyp(&[B[0] - A1[0], B[1] - A1[1], B[2] - A1[2]]), n.sqrt()) }
}
fn ve3_ang(r: &mut Rng) -> Q {
    let [p, q] = r.until(|r| [[r.nz(-5.0, 5.0), r.int(-5.0, 5.0), r.nz(-5.0, 5.0)], [r.nz(-5.0, 5.0), r.nz(-5.0, 5.0), r.int(-5.0, 5.0)]], |&[p, q]| { let c = dot(&p, &q) / hyp(&p) / hyp(&q); c.abs() < 0.9 && c.abs() > 0.05 });
    let O = [r.int(-3.0, 3.0), r.int(-3.0, 3.0), r.int(-3.0, 3.0)];
    let a = hyp(&p);
    let b = hyp(&q);
    let c = hyp(&[q[0] - p[0], q[1] - p[1], q[2] - p[2]]);
    let th = ((a * a + b * b - c * c) / (2.0 * a * b)).acos();
    let n2 = |v: [f64; 3]| dot(&v, &v);
    let sh = |v: [f64; 3]| [v[0] + O[0], v[1] + O[1], v[2] + O[2]];
    Q { q: t!(r"The points $A$, $B$ and $C$ have position vectors $${ijk(&O)}$, $${ijk(&sh(p))}$ and $${ijk(&sh(q))}$ respectively."), parts: vec![
            P(r"Find $\overrightarrow{AB}$.".to_string(), vec_(&p), ms![t!(r"B1 $${ijk(&p)}$")]),
            P("Find the size of angle $BAC$, to 1 decimal place.".to_string(), num(th * DEG).tol(0.15).show(dp(th * DEG, 1.0)).unit("degrees"), ms![t!(r"M1 $|\overrightarrow{AB}|=\sqrt{${n2(p)}}$, $|\overrightarrow{AC}|=\sqrt{${n2(q)}}$"), t!(r"A1 $|\overrightarrow{BC}|=\sqrt{${rnd(c * c)}}$"), "M1 Uses the cosine rule", t!(r"A1 $${dp(th * DEG, 1.0)}°$")]),
            P("Find the area of triangle $ABC$, to 3 significant figures.".to_string(), num(a * b * th.sin() / 2.0).tol(a * b * th.sin() / 2.0 * 0.006).show(sf(a * b * th.sin() / 2.0, 3.0)), ms![r"M1 $\frac{1}{2}\times AB\times AC\times\sin BAC$", t!(r"A1 $${sf(a * b * th.sin() / 2.0, 3.0)}$")])], v: (|| { let x = [p[1] * q[2] - p[2] * q[1], p[2] * q[0] - p[0] * q[2], p[0] * q[1] - p[1] * q[0]]; eq(hyp(&x) / 2.0, a * b * th.sin() / 2.0) })() }
}
fn ve3_para(r: &mut Rng) -> Q {
    let [a, p, q] = r.until(|r| [[r.int(-4.0, 4.0), r.int(-4.0, 4.0), r.int(-4.0, 4.0)], [r.nz(-5.0, 5.0), r.nz(-5.0, 5.0), r.nz(-5.0, 5.0)], [r.nz(-5.0, 5.0), r.nz(-5.0, 5.0), r.nz(-5.0, 5.0)]], |&[a, p, q]| a != [0.0; 3] && (p[0] * q[1] - p[1] * q[0]).abs() > 1.0 && plus(a, q) != [0.0; 3] && plus(a, p) != [0.0; 3] && plus(plus(a, p), q) != [0.0; 3]);
    let b = plus(a, p);
    let c = plus(b, q);
    let d = plus(a, q);
    let k = r.int(1.0, 4.0);
    let [u, w, L] = r.pick(&[[2.0f64, 3.0, 7.0], [1.0, 4.0, 9.0], [4.0, 4.0, 9.0], [2.0, 6.0, 7.0], [1.0, 2.0, 3.0], [2.0, 2.0, 3.0]]);
    let lam = (L * L - u * u - w * w).sqrt();
    let pk = L * L - u * u - w * w;
    Q { q: t!(r"The points $A$, $B$ and $C$ have position vectors $\mathbf{a}=${ijk(&a)}$, $\mathbf{b}=${ijk(&b)}$ and $\mathbf{c}=${ijk(&c)}$. The quadrilateral $ABCD$ is a parallelogram."), parts: vec![
            P("Find the position vector of $D$.".to_string(), vec_(&d), ms![r"M1 $\overrightarrow{OD}=\overrightarrow{OA}+\overrightarrow{BC}$", t!(r"A1 $${ijk(&d)}$")]),
            P(t!(r"The vector $${ijk(&[u, w])}+p\mathbf{k}$ has magnitude ${L}. Find the possible values of the constant $p$."), if isSq(pk) { set(vals![-lam, lam]).pre("p=") } else { set(vals![t!(r"-sqrt(${pk})"), t!(r"sqrt(${pk})")]).pre("p=") }, ms![t!(r"M1 $${u * u}+${w * w}+p^2=${L * L}$"), t!(r"A1 $p^2=${pk}$"), t!(r"A1 $p=\pm ${surdTex(pk)}$")])], v: [d[0] - b[0], d[1] - b[1], d[2] - b[2]].iter().enumerate().all(|(i__, &x)| { let i = i__ as f64; eq(x, q[(i) as usize] - p[(i) as usize]) }) && eq(hyp(&[u, w, lam]), L) && k > 0.0 }
}

pub const LIST: &[T] = &[
    T("fun-comp", 2, 'e', fun_comp),
    T("fun-mod", 2, 'c', fun_mod),
    T("fun-modineq", 2, 'c', fun_modineq),
    T("fun-inv", 3, 'e', fun_inv),
    T("par-two", 1, 'c', par_two),
    T("par-rep", 2, 'c', par_rep),
    T("par-contra", 2, 'c', par_contra),
    T("par-imp", 2, 'e', par_imp),
    T("seq-ar", 2, 'e', seq_ar),
    T("seq-geo", 2, 'e', seq_geo),
    T("seq-rec", 2, 'e', seq_rec),
    T("seq-sig", 1, 'c', seq_sig),
    T("seq-save", 3, 'e', seq_save),
    T("bi2-exp", 2, 'e', bi2_exp),
    T("bi2-recip", 1, 'c', bi2_recip),
    T("bi2-pf", 3, 'e', bi2_pf),
    T("rad-sec", 1, 'e', rad_sec),
    T("rad-small", 2, 'c', rad_small),
    T("rad-eq", 2, 'c', rad_eq),
    T("rad-per", 2, 'e', rad_per),
    T("tr2-sec", 2, 'e', tr2_sec),
    T("tr2-R", 3, 'e', tr2_R),
    T("tr2-dbl", 2, 'e', tr2_dbl),
    T("tr2-add", 2, 'c', tr2_add),
    T("tr2-proof", 2, 'e', tr2_proof),
    T("prm-cart", 1, 'c', prm_cart),
    T("prm-tan", 2, 'e', prm_tan),
    T("prm-area", 3, 'e', prm_area),
    T("prm-trig", 2, 'e', prm_trig),
    T("df2-prod", 1, 'c', df2_prod),
    T("df2-chain", 1, 'c', df2_chain),
    T("df2-quot", 2, 'e', df2_quot),
    T("df2-imp", 3, 'e', df2_imp),
    T("df2-rate", 2, 'e', df2_rate),
    T("df2-inflex", 2, 'e', df2_inflex),
    T("in2-parts", 2, 'c', in2_parts),
    T("in2-pf", 3, 'e', in2_pf),
    T("in2-sub", 3, 'e', in2_sub),
    T("in2-trig", 2, 'c', in2_trig),
    T("in2-log", 2, 'c', in2_log),
    T("in2-rev", 1, 'c', in2_rev),
    T("deq-sep", 2, 'c', deq_sep),
    T("deq-cool", 3, 'e', deq_cool),
    T("deq-tank", 3, 'e', deq_tank),
    T("deq-log", 3, 'e', deq_log),
    T("num-newton", 2, 'e', num_newton),
    T("num-trap", 1, 'e', num_trap),
    T("num-iter", 2, 'e', num_iter),
    T("ve3-dist", 1, 'c', ve3_dist),
    T("ve3-ang", 2, 'e', ve3_ang),
    T("ve3-para", 2, 'e', ve3_para),
];
