//! Exact algebra for the calculator: simplifying, differentiating and integrating. Numbers are fractions, so
//! thirds, surds and multiples of π stay exact. Solving is in solve.rs.
use crate::expr::{self, Ast, F};
use crate::json::J;
use crate::calc::fmt_num;
use crate::maths::prec_num;
use crate::mathml::mathml;
use std::cell::Cell;
use F::*;

pub type Q = (i128, i128);
#[derive(Clone, Debug)]
pub enum E { Q(Q), V(String), Sum(Vec<E>), Mul(Vec<E>), Pow(Box<E>, Box<E>), Fun(F, Box<E>), /** undefined, or too big to keep exactly */ Bad }
use E::{Bad, Fun, Mul, Pow, Sum, V};

// ---------------------------------------------------------------- fractions
pub fn gcd(a: i128, b: i128) -> i128 { let (mut a, mut b) = (a.unsigned_abs(), b.unsigned_abs()); while b != 0 { (a, b) = (b, a % b); } a as i128 }
pub fn qn(n: i128, d: i128) -> Option<Q> { if d == 0 || n == i128::MIN || d == i128::MIN { return None; } let g = gcd(n, d).max(1) * d.signum(); Some((n / g, d / g)) }
pub fn qa(a: Q, b: Q) -> Option<Q> { let g = gcd(a.1, b.1); qn(a.0.checked_mul(b.1 / g)?.checked_add(b.0.checked_mul(a.1 / g)?)?, (a.1 / g).checked_mul(b.1)?) }
pub fn qm(a: Q, b: Q) -> Option<Q> { let (a, b) = (qn(a.0, b.1)?, qn(b.0, a.1)?); qn(a.0.checked_mul(b.0)?, a.1.checked_mul(b.1)?) }
pub fn qd(a: Q, b: Q) -> Option<Q> { qm(a, qn(b.1, b.0)?) }
pub fn neg(a: Q) -> Q { (-a.0, a.1) }
pub fn qv(a: Q) -> f64 { a.0 as f64 / a.1 as f64 }
/// The fraction a decimal stands for, if it has a small denominator.
pub fn near(v: f64, top: f64, tol: f64) -> Option<Q> {
    if !v.is_finite() || v.abs() > 1e12 { return None; } let (mut h, mut k, mut h0, mut k0, mut x) = (v.floor(), 1.0, 1.0, 0.0, v);
    for _ in 0..24 { if (h / k - v).abs() <= tol * v.abs().max(1.0) { return qn(h as i128, k as i128); } let f = x - x.floor(); if f < 1e-13 { break; } x = 1.0 / f; let a = x.floor(); (h, h0) = (a * h + h0, h); (k, k0) = (a * k + k0, k); if k > top { break; } } None
}

// ---------------------------------------------------------------- building and simplifying
pub fn n(i: i128) -> E { E::Q((i, 1)) }
pub fn fr(a: i128, b: i128) -> E { E::Q((a, b)) }
fn of(q: Option<Q>) -> E { q.map_or(Bad, E::Q) }
pub fn v(s: &str) -> E { V(s.into()) }
pub fn num(e: &E) -> Option<Q> { if let E::Q(q) = e { Some(*q) } else { None } }
pub fn int(e: &E) -> Option<i128> { num(e).filter(|q| q.1 == 1).map(|q| q.0) }
pub fn is(e: &E, k: i128) -> bool { int(e) == Some(k) }
pub fn free(e: &E, x: &str) -> bool { match e { V(a) => a != x, Sum(a) | Mul(a) => a.iter().all(|y| free(y, x)), Pow(a, b) => free(a, x) && free(b, x), Fun(_, a) => free(a, x), _ => true } }
pub fn bad(e: &E) -> bool { match e { Bad => true, Sum(a) | Mul(a) => a.iter().any(bad), Pow(a, b) => bad(a) || bad(b), Fun(_, a) => bad(a), _ => false } }
pub fn names(e: &E, o: &mut Vec<String>) { match e { V(a) => if a != "e" && a != "pi" && !o.contains(a) { o.push(a.clone()) }, Sum(a) | Mul(a) => a.iter().for_each(|y| names(y, o)), Pow(a, b) => { names(a, o); names(b, o); } Fun(_, a) => names(a, o), _ => {} } }
/// The same text for the same expression, whatever order it was written in.
pub fn key(e: &E) -> String {
    let list = |a: &[E], s: &str| { let mut k: Vec<String> = a.iter().map(key).collect(); k.sort(); k.join(s) };
    match e { E::Q(q) => format!("{}/{}", q.0, q.1), V(a) => a.clone(), Sum(a) => format!("[{}]", list(a, "+")), Mul(a) => format!("({})", list(a, "*")), Pow(a, b) => format!("{{{}^{}}}", key(a), key(b)), Fun(f, a) => format!("{f:?}<{}>", key(a)), Bad => "?".into() }
}
pub fn same(a: &E, b: &E) -> bool { key(a) == key(b) }
pub fn terms(e: &E) -> Vec<E> { match e { Sum(a) => a.clone(), E::Q((0, _)) => vec![], _ => vec![e.clone()] } }
/// A term as its number and the rest.
fn coef(e: E) -> (Q, E) { match e { E::Q(q) => (q, n(1)), Mul(mut a) => if let E::Q(q) = a[0] { a.remove(0); (q, if a.len() == 1 { a.pop().unwrap() } else { Mul(a) }) } else { ((1, 1), Mul(a)) }, e => ((1, 1), e) } }
fn times(q: Q, e: E) -> E { if q == (1, 1) { return e; } match e { E::Q(p) => of(qm(p, q)), Mul(mut a) => { a.insert(0, E::Q(q)); Mul(a) } e => Mul(vec![E::Q(q), e]) } }
pub fn add(v: Vec<E>) -> E {
    let mut c: Q = (0, 1); let mut t: Vec<(String, Q, E)> = vec![]; let mut st: Vec<(Q, E)> = v.into_iter().rev().map(|e| ((1, 1), e)).collect();
    while let Some((k, x)) = st.pop() {
        match x { Bad => return Bad, E::Q(q) => match qm(k, q).and_then(|q| qa(c, q)) { Some(q) => c = q, None => return Bad }, Sum(w) => st.extend(w.into_iter().rev().map(|e| (k, e))),
            x => { let (q, r) = coef(x); let Some(q) = qm(q, k) else { return Bad }; if let Sum(_) = r { st.push((q, r)); continue; } let y = key(&r); match t.iter_mut().find(|z| z.0 == y) { Some(z) => match qa(z.1, q) { Some(s) => z.1 = s, None => return Bad }, None => t.push((y, q, r)) } } }
    }
    t.retain(|z| z.1 .0 != 0);
    // sin² + cos² = 1, and 1 - sin² = cos²
    for i in 0..t.len() {
        let (_, f) = parts(&t[i].2); let Some(p) = f.iter().position(|(b, e)| matches!(b, Fun(Sin | Cos, _)) && is(e, 2)) else { continue }; let Fun(g, u) = &f[p].0 else { continue }; let mut other = f.clone(); other[p].0 = Fun(if *g == Sin { Cos } else { Sin }, u.clone());
        let o = join(&other); let y = key(&o); let mut rest = f.clone(); rest.remove(p); let r = join(&rest); let q = t[i].1;
        if let Some(j) = t.iter().position(|z| z.0 == y && z.1 == q) { let mut l: Vec<E> = t.iter().enumerate().filter(|(k, _)| *k != i && *k != j).map(|(_, z)| times(z.1, z.2.clone())).collect(); l.push(times(q, r)); l.push(E::Q(c)); return add(l); }
        if rest.is_empty() && c == neg(q) { let mut l: Vec<E> = t.iter().enumerate().filter(|(k, _)| *k != i).map(|(_, z)| times(z.1, z.2.clone())).collect(); l.push(times(neg(q), o)); return add(l); }
    }
    // ln a + ln b = ln ab
    let l: Vec<usize> = (0..t.len()).filter(|i| matches!(&t[*i].2, Fun(Ln, u) if matches!(**u, E::Q(_)))).collect();
    if l.len() > 1 {
        let go = || { let mut g = t[l[0]].1; for i in &l[1..] { let q = t[*i].1; g = (gcd(g.0, q.0), g.1 / gcd(g.1, q.1) * q.1); } let mut p = (1, 1); for i in &l { let k = int(&of(qd(t[*i].1, g)))?; if k.abs() > 12 { return None; } if let Fun(_, u) = &t[*i].2 { p = qm(p, num(&pow((**u).clone(), n(k)))?)?; } } if p.0 > 1000 || p.1 > 1000 { None } else { Some((g, p)) } };
        if let Some((g, p)) = go() { let (p, g) = if p.0 < p.1 { ((p.1, p.0), neg(g)) } else { (p, g) }; for i in l.iter().rev() { t.remove(*i); } if p != (1, 1) { let (q, r) = coef(fun(Ln, E::Q(p))); if let Some(q) = qm(q, g) { let y = key(&r); t.push((y, q, r)); } else { return Bad; } } }
    }
    let mut o: Vec<E> = t.into_iter().map(|z| times(z.1, z.2)).collect(); if c.0 != 0 || o.is_empty() { o.push(E::Q(c)); } if o.len() == 1 { o.pop().unwrap() } else { Sum(o) }
}
/// The factors of a product as bases and powers, with tan, sec, cosec and cot as powers of sin and cos.
pub fn parts(e: &E) -> (Q, Vec<(E, E)>) {
    let mut c = (1, 1); let mut o = vec![]; let l = if let Mul(a) = e { a.clone() } else { vec![e.clone()] };
    for x in l { let (b, p) = match x { E::Q(q) => { c = qm(c, q).unwrap_or(c); continue; } Pow(b, p) => (*b, *p), x => (x, n(1)) }; split(b, p, &mut o); } (c, o)
}
fn split(b: E, p: E, o: &mut Vec<(E, E)>) {
    if let (Fun(f, u), Some(q)) = (&b, num(&p)) { let (s, c) = (Fun(Sin, u.clone()), Fun(Cos, u.clone())); let m = E::Q(neg(q)); match f { Tan => { o.push((s, p)); return o.push((c, m)); } Cot => { o.push((c, p)); return o.push((s, m)); } Sec => return o.push((c, m)), Cosec => return o.push((s, m)), _ => {} } } o.push((b, p));
}
fn join(f: &[(E, E)]) -> E { mul(f.iter().map(|(b, e)| pow(b.clone(), e.clone())).collect()) }
pub fn mul(v: Vec<E>) -> E {
    let mut c: Q = (1, 1); let mut f: Vec<(String, E, E)> = vec![]; let mut st: Vec<E> = v.into_iter().rev().collect();
    while let Some(x) = st.pop() {
        match x { Bad => return Bad, E::Q(q) => match qm(c, q) { Some(q) => c = q, None => return Bad }, Mul(w) => st.extend(w.into_iter().rev()),
            x => { let (b, p) = if let Pow(b, p) = x { (*b, *p) } else { (x, n(1)) }; let mut o = vec![]; split(b, p, &mut o);
                for (b, p) in o {
                    // √2 × √3 = √6
                    if let (E::Q(q), Some(r)) = (&b, num(&p)) { if r.1 > 1 { if let Some(z) = f.iter_mut().find(|z| num(&z.1).is_some() && num(&z.2) == Some(r)) { let m = num(&z.1).unwrap(); if key(&z.1) != key(&b) { let Some(m) = qm(m, *q) else { return Bad }; z.1 = E::Q(m); z.0 = key(&z.1); continue; } } } }
                    let k = key(&b); match f.iter_mut().find(|z| z.0 == k) { Some(z) => z.2 = add(vec![z.2.clone(), p]), None => f.push((k, b, p)) }
                } } }
    }
    if c.0 == 0 { return n(0); } let mut o: Vec<E> = vec![];
    // put sin and cos back together as tan, sec, cot and cosec
    let mut i = 0; while i < f.len() {
        if let (Fun(g @ (Sin | Cos), u), Some(a)) = (f[i].1.clone(), int(&f[i].2)) {
            let j = f.iter().position(|z| matches!(&z.1, Fun(h, w) if *h != g && matches!(h, Sin | Cos) && same(w, &u)) && int(&z.2).is_some()); let b = j.map_or(0, |j| int(&f[j].2).unwrap()); let (mut s, mut k) = if g == Sin { (a, b) } else { (b, a) };
            if s < 0 || k < 0 {
                let mut put = |g: F, p: i128| if p > 0 { let x = Fun(g, u.clone()); o.push(if p == 1 { x } else { Pow(Box::new(x), Box::new(n(p))) }); };
                if s > 0 && k < 0 { let t = s.min(-k); s -= t; k += t; put(Tan, t); } else if k > 0 && s < 0 { let t = k.min(-s); s += t; k -= t; put(Cot, t); } put(Sin, s); put(Cos, k); put(Cosec, -s); put(Sec, -k);
                if let Some(j) = j { f.remove(i.max(j)); f.remove(i.min(j)); if j < i { i -= 1; } } else { f.remove(i); } continue;
            }
        } i += 1;
    }
    for (_, b, p) in f { match pow(b, p) { Bad => return Bad, E::Q(q) => match qm(c, q) { Some(q) => c = q, None => return Bad }, Mul(w) => for y in w { if let E::Q(q) = y { match qm(c, q) { Some(q) => c = q, None => return Bad } } else { o.push(y); } }, y => o.push(y) } }
    if c.0 == 0 { return n(0); } if c != (1, 1) { o.insert(0, E::Q(c)); } match o.len() { 0 => n(1), 1 => o.pop().unwrap(), _ => Mul(o) }
}
/// The largest k with k^r dividing m, and what is left.
fn pull(m: i128, r: i128) -> (i128, i128) { let (mut k, mut m, mut d) = (1, m, 2i128); while d < 2000 { let Some(p) = d.checked_pow(r as u32) else { break }; if p > m { break; } while m % p == 0 { m /= p; k *= d; } d += 1; } let s = (m as f64).powf(1.0 / r as f64).round() as i128; if s > 1 && s.checked_pow(r as u32) == Some(m) { return (k * s, 1); } (k, m) }
pub fn pow(b: E, p: E) -> E {
    if matches!(b, Bad) || matches!(p, Bad) { return Bad; } let q = num(&p);
    if let Some(q) = q { if q.0 == 0 { return if is(&b, 0) { Bad } else { n(1) }; } if q == (1, 1) { return b; } }
    match (&b, q) {
        (E::Q((1, 1)), _) => return n(1),
        (E::Q((0, _)), Some(q)) => return if q.0 > 0 { n(0) } else { Bad },
        (E::Q(a), Some((k, 1))) => { if k.abs() > 200 { return Bad; } let m = k.unsigned_abs() as u32; return of((|| { let r = (a.0.checked_pow(m)?, a.1.checked_pow(m)?); if k > 0 { qn(r.0, r.1) } else { qn(r.1, r.0) } })()); }
        (E::Q(a), Some((k, r))) => {
            if a.0 < 0 { return if r % 2 == 0 { Bad } else { mul(vec![n(if k % 2 == 0 { 1 } else { -1 }), pow(E::Q(neg(*a)), p)]) }; } if r > 60 || k.abs() > 600 { return Pow(Box::new(b), Box::new(p)); }
            let (w, f) = (k.div_euclid(r), k.rem_euclid(r)); let one = |m: i128, f: i128| -> Vec<E> { if m == 1 || f == 0 { return vec![]; } let (a, l) = pull(m, r); let mut o = vec![pow(n(a), n(f))]; if l > 1 { let g = gcd(f, r); o.push(Pow(Box::new(n(l)), Box::new(fr(f / g, r / g)))); } o };
            let mut o = vec![pow(b.clone(), n(w))]; o.extend(one(a.0, f)); if a.1 > 1 { o.push(fr(1, a.1)); o.extend(one(a.1, r - f)); } let plain = o.iter().filter(|e| matches!(e, Pow(..))).count() < 2; if plain { let mut c = (1, 1); let mut s = vec![]; for x in o { if let E::Q(q) = x { let Some(q) = qm(c, q) else { return Bad }; c = q; } else if matches!(x, Bad) { return Bad; } else { s.push(x); } } return match s.pop() { None => E::Q(c), Some(x) => times(c, x) }; } return mul(o);
        }
        (Pow(a, r), Some(s)) => { let even = int(r).map_or(false, |k| k % 2 == 0); if s.1 == 1 || (!even && num(r).is_some()) || matches!(&**a, V(e) if e == "e") { return pow((**a).clone(), mul(vec![(**r).clone(), p])); } if even { return pow(fun(Abs, (**a).clone()), mul(vec![(**r).clone(), p])); } }
        (Mul(a), Some(s)) => { if s.1 == 1 { return mul(a.iter().map(|x| pow(x.clone(), p.clone())).collect()); } if let E::Q(c) = a[0] { if c.0 > 0 { let r = if a.len() == 2 { a[1].clone() } else { Mul(a[1..].to_vec()) }; return mul(vec![pow(E::Q(c), p.clone()), pow(r, p)]); } } }
        (Fun(Abs, u), Some((k, 1))) if k % 2 == 0 => return pow((**u).clone(), p),
        (Sum(_), Some((_, 2))) => { let (c, r) = content(&b); if c != (1, 1) { if let Some(s) = num(&pow(E::Q(c), p.clone())) { return times(s, Pow(Box::new(r), Box::new(p))); } } }
        (V(e), _) if e == "e" => { let l = terms(&p); if l.iter().any(|t| matches!(coef(t.clone()).1, Fun(Ln, _))) { return mul(l.into_iter().map(|t| match coef(t) { (q, Fun(Ln, u)) => pow(*u, E::Q(q)), (q, r) => Pow(Box::new(v("e")), Box::new(times(q, r))) }).collect()); } }
        _ => {}
    }
    Pow(Box::new(b), Box::new(p))
}
fn minus(e: &E) -> bool { match e { E::Q(q) => q.0 < 0, Mul(a) => minus(&a[0]), Sum(a) => a.iter().all(minus) || (minus(&a[0]) && a.iter().filter(|t| minus(t)).count() * 2 > a.len()), _ => false } }
pub fn minus_of(e: E) -> E { mul(vec![n(-1), e]) }
pub fn sub(a: E, b: E) -> E { add(vec![a, mul(vec![n(-1), b])]) }
pub fn over(a: E, b: E) -> E { mul(vec![a, pow(b, n(-1))]) }
pub fn root(a: E) -> E { pow(a, fr(1, 2)) }
/// Is this positive for every value of its letters?
fn sure(e: &E) -> bool { match e { E::Q(q) => q.0 > 0, V(a) => a == "e" || a == "pi", Sum(a) => a.iter().all(|t| sure(t) || least(t)) && a.iter().any(sure) || above(e), Mul(a) => a.iter().all(sure), Pow(a, _) => sure(a), _ => false } }
/// A quadratic that never reaches zero.
fn above(e: &E) -> bool { let mut l = vec![]; names(e, &mut l); if l.len() != 1 || terms(e).len() > 3 { return false; } let Sum(a) = e else { return false }; if !a.iter().all(|t| parts(t).1.iter().all(|(b, _)| matches!(b, V(_)))) { return false; } match polyq(e, &l[0]) { Some(p) if p.len() == 3 => { let (c, b, a) = (qv(p[0]), qv(p[1]), qv(p[2])); a > 0.0 && b * b - 4.0 * a * c < -1e-9 } _ => false } }
fn least(e: &E) -> bool { match e { Pow(b, p) => sure(b) || int(p).map_or(false, |k| k % 2 == 0), Fun(Abs, _) => true, Mul(a) => a.iter().all(|x| sure(x) || least(x)), e => sure(e) } }
pub fn ln(e: E) -> E { if sure(&e) { fun(Ln, e) } else { fun(Ln, fun(Abs, e)) } }
pub fn fun(f: F, u: E) -> E {
    if matches!(u, Bad) { return Bad; }
    match f { Exp => return pow(v("e"), u), Sqrt => return root(u), Cbrt => return pow(u, fr(1, 3)), Log => return over(fun(Ln, u), fun(Ln, n(10))), _ => {} }
    if matches!(f, Sin | Tan | Cosec | Cot | Arcsin | Arctan) && minus(&u) { return minus_of(fun(f, minus_of(u))); } if matches!(f, Cos | Sec) && minus(&u) { return fun(f, minus_of(u)); }
    match (f, &u) {
        (Ln, E::Q(q)) => { if q.0 <= 0 { return Bad; } if *q == (1, 1) { return n(0); } if q.0 == 1 { return minus_of(fun(Ln, n(q.1))); } if q.1 == 1 { for r in [20i128, 19, 17, 13, 11, 7, 5, 3, 2] { let s = (q.0 as f64).powf(1.0 / r as f64).round() as i128; if s > 1 && s.checked_pow(r as u32) == Some(q.0) { return mul(vec![n(r), fun(Ln, n(s))]); } } } }
        (Ln, V(a)) if a == "e" => return n(1),
        (Ln, Pow(a, p)) if sure(a) => return mul(vec![(**p).clone(), fun(Ln, (**a).clone())]),
        (Abs, E::Q(q)) => return E::Q((q.0.abs(), q.1)),
        (Abs, Mul(a)) => if let E::Q(q) = a[0] { let r = if a.len() == 2 { a[1].clone() } else { Mul(a[1..].to_vec()) }; return mul(vec![E::Q((q.0.abs(), q.1)), fun(Abs, r)]); },
        (Abs, _) if least(&u) => return u,
        (Floor, E::Q(q)) => return n(q.0.div_euclid(q.1)),
        _ => {}
    }
    let mut l = vec![]; names(&u, &mut l);
    if l.is_empty() && !matches!(f, Ln | Abs | Floor) {
        use std::f64::consts::PI; let (a, pi) = (val(&u, &[]), v("pi"));
        if matches!(f, Arcsin | Arccos | Arctan) { let x = f.at(a); if !x.is_finite() { return Bad; } if let Some(q) = near(x / PI, 12.0, 1e-13) { return mul(vec![E::Q(q), pi]); } }
        else if let (_, Some(k)) | (Some(k), _) = (num(&u).filter(|q| q.0 == 0), num(&mul(vec![u.clone(), pow(pi, n(-1)), n(12)])).and_then(|q| if q.1 == 1 { Some(q) } else { None })) {
            let half = |h: i128| -> Option<E> { Some(match h.rem_euclid(24) { 0 | 12 => n(0), 2 | 10 => fr(1, 2), 3 | 9 => over(root(n(2)), n(2)), 4 | 8 => over(root(n(3)), n(2)), 6 => n(1), 14 | 22 => fr(-1, 2), 15 | 21 => over(root(n(2)), n(-2)), 16 | 20 => over(root(n(3)), n(-2)), 18 => n(-1), _ => return None }) };
            if let (Some(s), Some(c)) = (half(k.0), half(k.0 + 6)) { return match f { Sin => s, Cos => c, Tan => over(s, c), Cot => over(c, s), Sec => pow(c, n(-1)), _ => pow(s, n(-1)) }; }
        }
    }
    Fun(f, Box::new(u))
}
/// `deg`: trigonometry works in degrees.
pub fn from(a: &Ast, deg: bool) -> Result<E, String> {
    let g = |x: &Ast| from(x, deg); let too = || "That number is too long to work with exactly".to_string();
    Ok(match a {
        Ast::N(x, s) => { let s = if s.is_empty() { crate::maths::js(*x) } else { s.clone() }; let (i, f) = s.split_once('.').unwrap_or((&s, "")); if i.len() + f.len() > 18 { return Err(too()); } of(qn(format!("{i}{f}").parse().map_err(|_| too())?, 10i128.pow(f.len() as u32))) }
        Ast::V(x) => v(x), Ast::Neg(x) => minus_of(g(x)?), Ast::Add(x, y) => add(vec![g(x)?, g(y)?]), Ast::Sub(x, y) => sub(g(x)?, g(y)?), Ast::Mul(x, y) => mul(vec![g(x)?, g(y)?]), Ast::Div(x, y) => over(g(x)?, g(y)?), Ast::Pow(x, y) => pow(g(x)?, g(y)?),
        Ast::LogB(b, x) => over(fun(Ln, g(x)?), fun(Ln, g(b)?)), Ast::Fact(_) | Ast::Choose(..) => { let x = expr::ev(a, &expr::Env::default()); if x.is_finite() && x.fract() == 0.0 && x.abs() < 1e15 { n(x as i128) } else { return Err("Factorials only work with whole numbers here".into()); } }
        Ast::Fun(f, x) => { let u = g(x)?; if deg && matches!(f, Sin | Cos | Tan | Sec | Cosec | Cot) { fun(*f, mul(vec![u, v("pi"), fr(1, 180)])) } else if deg && matches!(f, Arcsin | Arccos | Arctan) { mul(vec![fun(*f, u), pow(v("pi"), n(-1)), n(180)]) } else { fun(*f, u) } }
    })
}
pub fn val(e: &E, at: &[(&str, f64)]) -> f64 {
    match e { E::Q(q) => qv(*q), V(a) => at.iter().find(|p| p.0 == a).map_or_else(|| match a.as_str() { "e" => std::f64::consts::E, "pi" => std::f64::consts::PI, _ => f64::NAN }, |p| p.1), Sum(a) => a.iter().map(|x| val(x, at)).sum(), Mul(a) => a.iter().map(|x| val(x, at)).product(), Pow(a, b) => { let (a, p) = (val(a, at), &**b); if let Some(k) = int(p).filter(|k| k.abs() < 1000) { a.powi(k as i32) } else { expr::rpow(a, val(p, at)) } } Fun(f, a) => f.at(val(a, at)), Bad => f64::NAN }
}
/// Put something in place of a letter.
pub fn put(e: &E, x: &str, y: &E) -> E { match e { V(a) => if a == x { y.clone() } else { e.clone() }, Sum(a) => add(a.iter().map(|z| put(z, x, y)).collect()), Mul(a) => mul(a.iter().map(|z| put(z, x, y)).collect()), Pow(a, b) => pow(put(a, x, y), put(b, x, y)), Fun(f, a) => fun(*f, put(a, x, y)), _ => e.clone() } }

// ---------------------------------------------------------------- tidier forms
pub fn expand(e: &E) -> E {
    match e {
        Sum(a) => add(a.iter().map(expand).collect()),
        Mul(a) => { let mut o = vec![n(1)]; for f in a { let t = terms(&expand(f)); if o.len() * t.len() > 260 { return e.clone(); } o = terms(&add(o.iter().flat_map(|x| t.iter().map(move |y| mul(vec![x.clone(), y.clone()]))).collect())); } add(o) }
        Pow(b, p) => { let b = expand(b); match (&b, int(p)) { (Sum(a), Some(k)) if (2..=12).contains(&k) && (k < 3 || a.len() < 5) => { let mut r = b.clone(); for _ in 1..k { r = expand(&Mul(vec![r, b.clone()])); } r } _ => pow(b, expand(p)) } }
        Fun(f, a) => fun(*f, expand(a)), _ => e.clone(),
    }
}
fn size(e: &E) -> usize { match e { E::Q(q) => 1 + (q.1 != 1) as usize, V(_) => 1, Sum(a) => a.iter().map(size).sum::<usize>() + a.len() - 1, Mul(a) => a.iter().map(|x| size(x) + if matches!(x, Sum(_)) { 2 } else { 0 }).sum(), Pow(a, b) => size(a) + if num(b).is_some() { 1 } else { size(b) } + matches!(**a, Sum(_)) as usize, Fun(_, a) => 1 + size(a), Bad => 10_000 } }
/// Pull the common number out of a sum.
fn content(e: &E) -> (Q, E) { let Sum(a) = e else { return ((1, 1), e.clone()) }; let mut g: Q = (0, 1); for t in a { let q = coef(t.clone()).0; g = (gcd(g.0, q.0), g.1 / gcd(g.1, q.1) * q.1); } if g.0 == 0 { return ((1, 1), e.clone()); } (g, Sum(a.iter().map(|t| mul(vec![of(qn(g.1, g.0)), t.clone()])).collect())) }
fn factor(e: &E, x: &str) -> E {
    let t = terms(e); if t.len() < 2 { return e.clone(); } let p: Vec<_> = t.iter().map(parts).collect(); let mut all: Vec<(String, E)> = vec![]; for (_, f) in &p { for (b, _) in f { let k = key(b); if num(b).is_none() && !all.iter().any(|a| a.0 == k) { all.push((k, b.clone())); } } }
    let mut com: Vec<(E, E)> = vec![]; for (k, b) in all { let ex: Vec<E> = p.iter().map(|(_, f)| add(f.iter().filter(|z| key(&z.0) == k).map(|z| z.1.clone()).collect())).collect(); if ex.iter().all(|y| num(y).is_some()) { let m = ex.iter().map(|y| num(y).unwrap()).min_by(|a, b| qv(*a).total_cmp(&qv(*b))).unwrap(); if m.0 != 0 && ex.iter().all(|y| qa(num(y).unwrap(), neg(m)).map_or(false, |d| d.1 == 1)) { com.push((b, E::Q(m))); } } else if ex.iter().all(|y| same(y, &ex[0])) { com.push((b, ex[0].clone())); } }
    if com.is_empty() { return e.clone(); } let inv = pow(join(&com), n(-1)); let mut r = expand(&add(t.iter().map(|y| mul(vec![y.clone(), inv.clone()])).collect()));
    for (b, m) in com.iter_mut() { if !matches!(b, Sum(_)) { continue; } while num(m).map_or(false, |q| q.0 < 0) { let d = ratio(&r, b).map(E::Q).or_else(|| { let (a, d) = (polyq(&r, x)?, polyq(b, x)?); let (q, z) = pdiv(&a, &d)?; if z.is_empty() && d.len() > 1 { Some(unpoly(&q, x)) } else { None } }); let Some(d) = d else { break }; r = d; *m = add(vec![m.clone(), n(1)]); } }
    let (mut c, mut r) = content(&r); if let Sum(a) = &r { if a.iter().all(minus) { c = neg(c); r = Sum(a.iter().map(|t| minus_of(t.clone())).collect()); } } mul(vec![join(&com), E::Q(c), r])
}
/// How many times b goes into a, when that is a number.
fn ratio(a: &E, b: &E) -> Option<Q> { let ((p, a), (q, b)) = (content(a), content(b)); let r = qd(p, q)?; if same(&a, &b) { Some(r) } else if same(&a, &minus_of(b)) { Some(neg(r)) } else { None } }
/// The neatest way to write something.
pub fn best(e: &E, x: &str) -> E {
    let w = expand(e); if bad(&w) { return e.clone(); } if poly(&w, x).is_some() && size(&w) <= size(e) + 3 { return w; } let f = [e.clone(), w.clone(), factor(e, x), factor(&w, x)]; let mut b = &f[0]; for c in &f { if !bad(c) && size(c) < size(b) { b = c; } } b.clone()
}

// ---------------------------------------------------------------- polynomials, lowest power first
pub fn poly(e: &E, x: &str) -> Option<Vec<E>> {
    let w = expand(e); if bad(&w) { return None; } let mut o: Vec<Vec<E>> = vec![vec![]]; for t in terms(&w) { let (c, f) = parts(&t); let mut d = 0; let mut r = vec![E::Q(c)]; for (b, p) in f { if matches!(&b, V(a) if a == x) { d = int(&p).filter(|k| (0..=60).contains(k))? as usize; } else if free(&b, x) && free(&p, x) { r.push(pow(b, p)); } else { return None; } } while o.len() <= d { o.push(vec![]); } o[d].push(mul(r)); }
    let mut o: Vec<E> = o.into_iter().map(add).collect(); while o.len() > 1 && is(o.last().unwrap(), 0) { o.pop(); } Some(o)
}
pub fn polyq(e: &E, x: &str) -> Option<Vec<Q>> { let p: Option<Vec<Q>> = poly(e, x)?.iter().map(num).collect(); p.map(trim) }
pub fn trim(mut p: Vec<Q>) -> Vec<Q> { while p.last().map_or(false, |q| q.0 == 0) { p.pop(); } p }
pub fn unpoly(p: &[Q], x: &str) -> E { add(p.iter().enumerate().rev().map(|(k, q)| mul(vec![E::Q(*q), if k == 0 { n(1) } else { pow(v(x), n(k as i128)) }])).collect()) }
pub fn pdiv(a: &[Q], b: &[Q]) -> Option<(Vec<Q>, Vec<Q>)> { let l = *b.last()?; let mut r = a.to_vec(); if a.len() < b.len() { return Some((vec![], r)); } let mut o = vec![(0, 1); a.len() - b.len() + 1]; for i in (0..o.len()).rev() { let k = qd(r[i + b.len() - 1], l)?; o[i] = k; for (j, y) in b.iter().enumerate() { r[i + j] = qa(r[i + j], neg(qm(k, *y)?))?; } } Some((o, trim(r))) }
pub fn pmul(a: &[Q], b: &[Q]) -> Option<Vec<Q>> { if a.is_empty() || b.is_empty() { return Some(vec![]); } let mut o = vec![(0, 1); a.len() + b.len() - 1]; for (i, x) in a.iter().enumerate() { for (j, y) in b.iter().enumerate() { o[i + j] = qa(o[i + j], qm(*x, *y)?)?; } } Some(o) }
pub fn pval(p: &[Q], x: Q) -> Option<Q> { let mut r = (0, 1); for c in p.iter().rev() { r = qa(qm(r, x)?, *c)?; } Some(r) }
/// Whole-number coefficients with no common factor and a positive leading one.
pub fn prim(p: &[Q]) -> Option<Vec<Q>> { let mut g: Q = (0, 1); for q in p { g = (gcd(g.0, q.0), (g.1 / gcd(g.1, q.1)).checked_mul(q.1)?); } let s = p.last()?.0.signum(); p.iter().map(|q| qd(*q, (g.0 * s, g.1))).collect() }
/// (ax + b) as [a, b].
fn line(e: &E, x: &str) -> Option<(E, E)> { if free(e, x) { return None; } let mut p = poly(e, x)?; if p.len() != 2 { return None; } let a = p.pop()?; Some((a, p.pop()?)) }

// ---------------------------------------------------------------- differentiating
pub fn diff(e: &E, x: &str) -> E {
    if free(e, x) { return n(0); }
    match e {
        V(_) => n(1), Sum(a) => add(a.iter().map(|t| diff(t, x)).collect()),
        Mul(a) => add((0..a.len()).map(|i| mul(a.iter().enumerate().map(|(j, f)| if i == j { diff(f, x) } else { f.clone() }).collect())).collect()),
        Pow(b, p) => { let (b, p) = (&**b, &**p); if free(p, x) { mul(vec![p.clone(), pow(b.clone(), sub(p.clone(), n(1))), diff(b, x)]) } else if free(b, x) { mul(vec![e.clone(), fun(Ln, b.clone()), diff(p, x)]) } else { mul(vec![e.clone(), add(vec![mul(vec![diff(p, x), fun(Ln, b.clone())]), mul(vec![p.clone(), diff(b, x), pow(b.clone(), n(-1))])])]) } }
        Fun(f, u) => { let w = &**u; let g = |f| fun(f, w.clone()); let sq = || pow(w.clone(), n(2)); let d = match f { Sin => g(Cos), Cos => minus_of(g(Sin)), Tan => pow(g(Sec), n(2)), Sec => mul(vec![g(Sec), g(Tan)]), Cosec => mul(vec![n(-1), g(Cosec), g(Cot)]), Cot => minus_of(pow(g(Cosec), n(2))), Arcsin => pow(sub(n(1), sq()), fr(-1, 2)), Arccos => minus_of(pow(sub(n(1), sq()), fr(-1, 2))), Arctan => pow(add(vec![sq(), n(1)]), n(-1)), Ln => { if let Fun(Abs, y) = w { return over(diff(y, x), (**y).clone()); } pow(w.clone(), n(-1)) } Abs => over(w.clone(), g(Abs)), _ => Bad }; mul(vec![d, diff(w, x)]) }
        _ => Bad,
    }
}

// ---------------------------------------------------------------- integrating
thread_local! { static FUEL: Cell<u32> = const { Cell::new(0) }; }
/// An antiderivative, checked by differentiating it. None when the usual methods do not reach one.
pub fn integral(e: &E, x: &str) -> Option<E> {
    FUEL.with(|f| f.set(700)); let r = [e.clone(), best(e, x)].iter().find_map(|e| anti(e, x, 7)).filter(|r| !bad(r))?; let r = add(terms(&tidy(&r, x)).into_iter().filter(|t| !free(t, x)).collect()); let d = diff(&r, x); let mut l = vec![]; names(e, &mut l); let mut seen = 0;
    for i in 0..60 { let at: Vec<(&str, f64)> = l.iter().enumerate().map(|(k, y)| (y.as_str(), if y == x { (i as f64 - 29.3) * [0.043, 0.31, 2.17][i % 3] } else { 1.37 + 0.71 * k as f64 })).collect(); let (a, b) = (val(e, &at), val(&d, &at)); if !a.is_finite() || !b.is_finite() || a.abs() > 1e9 { continue; } if (a - b).abs() > 1e-6 * (1.0 + a.abs()) { return None; } seen += 1; } if seen > 3 { Some(r) } else { None }
}
fn tidy(e: &E, x: &str) -> E { let f = factor(e, x); let w = expand(e); let mut b = e.clone(); for c in [w, f] { if !bad(&c) && size(&c) < size(&b) { b = c; } } b }
fn anti(e: &E, x: &str, d: u32) -> Option<E> {
    let left = FUEL.with(|f| { let k = f.get(); f.set(k.saturating_sub(1)); k }); if d == 0 || left == 0 || matches!(e, Bad) { return None; }
    if free(e, x) { return Some(mul(vec![e.clone(), v(x)])); } if let Sum(a) = e { if let Some(r) = a.iter().map(|t| anti(t, x, d)).collect::<Option<Vec<E>>>() { return Some(add(r)); } return swap(e, x, d); }
    let (c, f) = parts(e); let (out, f): (Vec<_>, Vec<_>) = f.into_iter().partition(|(b, p)| free(b, x) && free(p, x)); let k = mul(vec![E::Q(c), join(&out)]); let g = join(&f);
    let r = table(&f, x, d).or_else(|| if let Some(p) = poly(&g, x).filter(|p| p.len() < 9) { Some(add(p.into_iter().enumerate().map(|(i, c)| mul(vec![c, pow(v(x), n(i as i128 + 1)), fr(1, i as i128 + 1)])).collect())) } else { None })
        .or_else(|| fractions(&f, x, d)).or_else(|| swap(&g, x, d)).or_else(|| waves(&f, x, d)).or_else(|| shift(&f, x, d)).or_else(|| by_parts(&f, x, d))
        .or_else(|| { let w = expand(&g); if same(&w, &g) { None } else { anti(&w, x, d - 1) } })
        .or_else(|| { let mut l = vec![]; angles(&g, &mut l); l.iter().find_map(|u| { let two = mul(vec![n(2), u.clone()]); if l.iter().any(|y| same(y, &two)) { anti(&halve(&g, &two, u), x, d - 1) } else { None } }) })?;
    Some(if let Sum(a) = r { add(a.into_iter().map(|t| mul(vec![k.clone(), t])).collect()) } else { mul(vec![k, r]) })
}
fn angles(e: &E, o: &mut Vec<E>) { match e { Fun(f, u) => { if matches!(f, Sin | Cos | Tan | Sec | Cosec | Cot) && !o.iter().any(|y| same(y, u)) { o.push((**u).clone()); } angles(u, o); } Sum(a) | Mul(a) => a.iter().for_each(|y| angles(y, o)), Pow(a, b) => { angles(a, o); angles(b, o); } _ => {} } }
/// sin 2u and cos 2u in terms of u.
fn halve(e: &E, two: &E, u: &E) -> E { let go = |y: &E| halve(y, two, u); match e { Fun(Sin, a) if same(a, two) => mul(vec![n(2), fun(Sin, u.clone()), fun(Cos, u.clone())]), Fun(Cos, a) if same(a, two) => sub(n(1), mul(vec![n(2), pow(fun(Sin, u.clone()), n(2))])), Sum(a) => add(a.iter().map(go).collect()), Mul(a) => mul(a.iter().map(go).collect()), Pow(a, p) => pow(go(a), go(p)), Fun(f, a) => fun(*f, go(a)), _ => e.clone() } }
/// Standard integrals of something in (ax + b).
fn table(f: &[(E, E)], x: &str, d: u32) -> Option<E> {
    let by = |e: E, a: &E| over(e, a.clone()); let one = n(1);
    if let [(b, p)] = f {
        if free(p, x) { if let Some((a, _)) = line(b, x) { return Some(if is(p, -1) { by(ln(b.clone()), &a) } else { let q = add(vec![p.clone(), one]); over(pow(b.clone(), q.clone()), mul(vec![a, q])) }); } }
        if free(b, x) { let (a, _) = line(p, x)?; return Some(over(pow(b.clone(), p.clone()), mul(vec![a, fun(Ln, b.clone())]))); }
        if let (Fun(g, u), true) = (b, is(p, 1)) { if let Some((a, _)) = line(u, x) { let u = (**u).clone(); let s = root(sub(n(1), pow(u.clone(), n(2)))); let r = match g { Ln => sub(mul(vec![u.clone(), b.clone()]), u), Arcsin => add(vec![mul(vec![u, b.clone()]), s]), Arccos => sub(mul(vec![u, b.clone()]), s), Arctan => sub(mul(vec![u.clone(), b.clone()]), mul(vec![fr(1, 2), fun(Ln, add(vec![pow(u, n(2)), n(1)]))])), Abs => mul(vec![fr(1, 2), u, b.clone()]), Sin => minus_of(fun(Cos, u)), Cos => fun(Sin, u), _ => return None }; return Some(by(r, &a)); } }
        // square roots of quadratics
        if let (Sum(_), Some((k, 2))) = (b, num(p)) { if k.abs() == 1 { let q = poly(b, x)?; if q.len() == 3 { let (m, h) = (q[2].clone(), over(q[1].clone(), mul(vec![n(2), q[2].clone()]))); let t = add(vec![v(x), h.clone()]); let c = sub(q[0].clone(), mul(vec![m.clone(), pow(h, n(2))])); let (mv, cv) = (num(&m)?, num(&c)?);
            let r = if mv.0 < 0 && cv.0 > 0 { over(fun(Arcsin, mul(vec![t.clone(), root(of(qd(neg(mv), cv)))])), root(E::Q(neg(mv)))) } else if mv.0 > 0 { over(ln(add(vec![mul(vec![root(m.clone()), t.clone()]), root(b.clone())])), root(m)) } else { return None }; return Some(if k < 0 { r } else { add(vec![mul(vec![fr(1, 2), t, root(b.clone())]), mul(vec![fr(1, 2), c, r])]) }); } } }
    }
    // powers of sin and cos of the same angle
    let trig = |b: &E| if let Fun(g @ (Sin | Cos), u) = b { Some((*g, (**u).clone())) } else { None }; let (_, u) = trig(&f.first()?.0)?;
    if f.len() <= 2 && f.iter().all(|(b, p)| trig(b).map_or(false, |t| same(&t.1, &u)) && int(p).is_some()) {
        let (a, _) = line(&u, x)?; let pw = |g: F| f.iter().find(|(b, _)| trig(b).unwrap().0 == g).map_or(0, |z| int(&z.1).unwrap()); let (s, c) = (pw(Sin), pw(Cos)); if s.abs() + c.abs() > 16 { return None; } let g = |f| fun(f, u.clone()); let sc = |s: i128, c: i128| mul(vec![pow(g(Sin), n(s)), pow(g(Cos), n(c))]);
        let r = match (s, c) {
            (1, -1) => ln(g(Sec)), (-1, 1) => ln(g(Sin)), (0, -1) => ln(add(vec![g(Sec), g(Tan)])), (-1, 0) => minus_of(ln(add(vec![g(Cosec), g(Cot)]))), (0, -2) => g(Tan), (-2, 0) => minus_of(g(Cot)), (1, -2) => g(Sec), (-2, 1) => minus_of(g(Cosec)), (-1, -1) => ln(g(Tan)),
            (s, c) if s >= 0 && s % 2 == 1 => return anti(&expand(&mul(vec![n(-1), pow(sub(n(1), pow(v("U"), n(2))), n((s - 1) / 2)), pow(v("U"), n(c))])), "U", d - 1).map(|r| by(put(&r, "U", &g(Cos)), &a)),
            (s, c) if c >= 0 && c % 2 == 1 => return anti(&expand(&mul(vec![pow(sub(n(1), pow(v("U"), n(2))), n((c - 1) / 2)), pow(v("U"), n(s))])), "U", d - 1).map(|r| by(put(&r, "U", &g(Sin)), &a)),
            (s, c) if s >= 0 && c >= 0 => { let two = fun(Cos, mul(vec![n(2), u.clone()])); let w = |k: E, m: i128| pow(mul(vec![fr(1, 2), add(vec![n(1), mul(vec![k, two.clone()])])]), n(m / 2)); return anti(&expand(&mul(vec![w(n(-1), s), w(n(1), c)])), x, d - 1); }
            (s, c) if c <= -2 && s <= 0 && c % 2 == 0 && s == 0 => return anti(&expand(&pow(add(vec![n(1), pow(v("U"), n(2))]), n(-c / 2 - 1))), "U", d - 1).map(|r| by(put(&r, "U", &g(Tan)), &a)),
            (s, c) if s >= 2 => return Some(sub(anti(&sc(s - 2, c), x, d - 1)?, anti(&sc(s - 2, c + 2), x, d - 1)?)),
            (s, c) if c >= 2 => return Some(sub(anti(&sc(s, c - 2), x, d - 1)?, anti(&sc(s + 2, c - 2), x, d - 1)?)),
            (0, -3) | (-3, 0) => { let (p, q, j) = if s == 0 { (Sec, Tan, 1) } else { (Cosec, Cot, -1) }; mul(vec![fr(j, 2), add(vec![mul(vec![g(p), g(q)]), ln(add(vec![g(p), g(q)]))])]) }
            (s, c) if s < 0 && c < 0 => return Some(add(vec![anti(&sc(s + 2, c), x, d - 1)?, anti(&sc(s, c + 2), x, d - 1)?])), _ => return None,
        }; return Some(by(r, &a));
    } None
}
/// Products of sines, cosines and exponentials of different angles.
fn waves(f: &[(E, E)], x: &str, d: u32) -> Option<E> {
    let w: Vec<(F, E)> = f.iter().filter_map(|(b, p)| if let (Fun(g @ (Sin | Cos), u), true) = (b, is(p, 1)) { line(u, x)?; Some((*g, (**u).clone())) } else { None }).collect();
    if f.len() == 2 && w.len() == 1 { if let Some((b, p)) = f.iter().find(|(b, _)| free(b, x)) { let ((a, _), (g, u)) = (line(p, x)?, &w[0]); let a = mul(vec![a, fun(Ln, b.clone())]); let (c, _) = line(u, x)?; let (s, k) = (fun(Sin, u.clone()), fun(Cos, u.clone())); let t = if *g == Sin { sub(mul(vec![a.clone(), s]), mul(vec![c.clone(), k])) } else { add(vec![mul(vec![a.clone(), k]), mul(vec![c.clone(), s])]) }; return Some(over(mul(vec![pow(b.clone(), p.clone()), t]), add(vec![pow(a, n(2)), pow(c, n(2))]))); } }
    if w.len() < 2 { return None; } let ((g, a), (h, b)) = (&w[0], &w[1]); let (p, m) = (add(vec![a.clone(), b.clone()]), sub(a.clone(), b.clone())); let c = |e: &E| fun(Cos, e.clone()); let s = |e: &E| fun(Sin, e.clone());
    let t = match (g, h) { (Sin, Sin) => sub(c(&m), c(&p)), (Cos, Cos) => add(vec![c(&m), c(&p)]), (Sin, _) => add(vec![s(&p), s(&m)]), _ => sub(s(&p), s(&m)) }; let mut l = vec![fr(1, 2), t]; let mut skip = 2; for (b, p) in f { if skip > 0 && is(p, 1) && matches!(b, Fun(Sin | Cos, _)) { skip -= 1; continue; } l.push(pow(b.clone(), p.clone())); } anti(&expand(&mul(l)), x, d - 1)
}
/// One polynomial over another, by partial fractions.
fn fractions(f: &[(E, E)], x: &str, d: u32) -> Option<E> {
    let (mut top, mut low) = (vec![(1, 1)], vec![(1, 1)]); for (b, p) in f { let k = int(p)?; if k.abs() > 8 { return None; } let q = polyq(b, x)?; for _ in 0..k.abs() { if k > 0 { top = pmul(&top, &q)?; } else { low = pmul(&low, &q)?; } } if top.len() + low.len() > 26 { return None; } } if low.len() < 2 { return None; }
    let (whole, top) = pdiv(&top, &low)?; let mut o = vec![]; if !whole.is_empty() { o.push(anti(&unpoly(&whole, x), x, d)?); } if top.is_empty() { return Some(add(o)); }
    let (c, bits) = crate::solve::factors(&low)?; let deg = low.len() - 1; let mut cols: Vec<(Vec<Q>, E, Vec<Q>)> = vec![]; // each unknown: what it multiplies, the bracket under it, and that bracket's coefficients
    for (p, m) in &bits { if p.len() > 3 || (p.len() == 3 && *m > 1) { return None; } let mut under = vec![(1, 1)]; for i in 1..=*m { under = pmul(&under, p)?; let (r, z) = pdiv(&low, &under)?; if !z.is_empty() { return None; } let b = unpoly(p, x); for k in 0..p.len() - 1 { let mut s = vec![(0, 1); k]; s.extend(&r); cols.push((s, mul(vec![pow(v(x), n(k as i128)), pow(b.clone(), n(-(i as i128)))]), p.clone())); } } } let _ = c;
    if cols.len() != deg { return None; } let mut m: Vec<Vec<Q>> = (0..deg).map(|i| { let mut r: Vec<Q> = cols.iter().map(|c| c.0.get(i).copied().unwrap_or((0, 1))).collect(); r.push(top.get(i).copied().unwrap_or((0, 1))); r }).collect(); let s = crate::solve::gauss(&mut m)?.ok()?;
    let mut i = 0; while i < deg { let p = &cols[i].2; if p.len() == 2 { if s[i].0 != 0 { o.push(mul(vec![E::Q(s[i]), anti(&cols[i].1, x, d)?])); } i += 1; } else { let (b, a) = (s[i], s[i + 1]); let q = unpoly(p, x); let k = qd(a, qm((2, 1), p[2])?)?; if k.0 != 0 { o.push(mul(vec![E::Q(k), ln(q.clone())])); } let r = qa(b, neg(qm(k, p[1])?))?; if r.0 != 0 { o.push(mul(vec![E::Q(r), under(p, x)?])); } i += 2; } } Some(add(o))
}
/// 1 over a quadratic that has no simple factors.
fn under(p: &[Q], x: &str) -> Option<E> {
    let (c, b, a) = (p[0], p[1], p[2]); let dis = qa(qm(b, b)?, neg(qm((4, 1), qm(a, c)?)?))?; let t = unpoly(&[b, qm((2, 1), a)?], x); let s = root(E::Q((dis.0.abs(), dis.1)));
    Some(if dis.0 < 0 { mul(vec![n(2), pow(s.clone(), n(-1)), fun(Arctan, expand(&over(t, s)))]) } else { let h = E::Q(qn(p[2].1, p[2].0 * 2)?); let (t, w) = (expand(&mul(vec![t, h.clone()])), mul(vec![s.clone(), h])); mul(vec![pow(s, n(-1)), fun(Ln, fun(Abs, over(sub(t.clone(), w.clone()), add(vec![t, w]))))]) })
}
pub fn inside(e: &E, x: &str, o: &mut Vec<E>) {
    if free(e, x) || matches!(e, V(_)) { return; } let mut give = |g: &E| if !free(g, x) && line(g, x).is_none() && !o.iter().any(|y| same(y, g)) { o.push(g.clone()) };
    match e { Pow(b, p) => { give(p); give(b); if free(b, x) { give(e); } if let (V(_), Some(k)) = (&**b, int(p)) { for j in 2..k.abs() { if k % j == 0 || (k + 1) % j == 0 { give(&pow((**b).clone(), n(j))); } } } inside(b, x, o); inside(p, x, o); } Fun(f, a) => { give(a); give(e); if matches!(f, Tan | Sec | Cosec | Cot) { for g in [Sin, Cos, Tan, Cot] { give(&fun(g, (**a).clone())); } } inside(a, x, o); } Sum(a) | Mul(a) => a.iter().for_each(|y| inside(y, x, o)), _ => {} }
}
/// Write e in terms of g, calling it U. `c` and `p`: g as a number times a sum with no common factor.
pub fn terms_of(e: &E, g: &E, c: Q, p: &E) -> E {
    if same(e, g) { return v("U"); } if same(e, p) { return of(qn(c.1, c.0)).map2(v("U")); } let go = |y: &E| terms_of(y, g, c, p);
    match e { Sum(a) => add(a.iter().map(go).collect()), Mul(a) => mul(a.iter().map(go).collect()), Fun(f, a) => fun(*f, go(a)), Pow(b, q) => { if let Pow(b0, q0) = g { if same(b, b0) { if let Some(k) = int(&over((**q).clone(), (**q0).clone())) { return pow(v("U"), n(k)); } } } pow(go(b), go(q)) } _ => e.clone() }
}
impl E { fn map2(self, o: E) -> E { mul(vec![self, o]) } }
/// Whole-number brackets pulled into their simplest form, so that (2x + 2) and (x + 1) cancel.
fn level(e: &E) -> E { match e { Mul(a) => mul(a.iter().map(level).collect()), Pow(b, p) if int(p).is_some() && matches!(**b, Sum(_)) => { let (c, r) = signed(b); mul(vec![pow(E::Q(c), (**p).clone()), pow(r, (**p).clone())]) } Sum(_) => { let (c, r) = signed(e); mul(vec![E::Q(c), r]) } _ => e.clone() } }
pub fn signed(e: &E) -> (Q, E) { let (c, r) = content(e); if let Sum(a) = &r { let first = a.iter().max_by_key(|t| key(&coef((*t).clone()).1)).unwrap(); if coef(first.clone()).0 .0 < 0 { return (neg(c), Sum(a.iter().map(|t| minus_of(t.clone())).collect())); } } (c, r) }
/// The chain rule backwards: look for a part whose derivative is also there.
fn swap(e: &E, x: &str, d: u32) -> Option<E> {
    if x == "W" || d < 2 { return None; } let mut l = vec![]; inside(e, x, &mut l); l.truncate(14);
    for g in l { let dg = diff(&g, x); if is(&dg, 0) || bad(&dg) { continue; } let (c, p) = signed(&g); let h = level(&over(level(&best(e, x)), level(&best(&dg, x)))); for h in [h.clone(), level(&over(level(e), level(&dg)))] { let r = terms_of(&h, &g, c, &p); if free(&r, x) && !bad(&r) { let (r, u) = if x == "U" { (put(&r, "U", &v("W")), "W") } else { (r, "U") }; if let Some(i) = anti(&r, u, d - 1) { return Some(put(&i, u, &g)); } } } } None
}
/// x√(x + 1) and the like: use the bracket, or its square root, as the letter.
fn shift(f: &[(E, E)], x: &str, d: u32) -> Option<E> {
    if x != "x" && x.len() == 1 && "UW".contains(x) { return None; } let g = join(f); let mut l: Vec<(E, Q)> = vec![]; fn look(e: &E, x: &str, l: &mut Vec<(E, Q)>) { match e { Pow(b, p) => { if let Some(q) = num(p) { if q.1 > 1 && line(b, x).is_some() && !l.iter().any(|z| same(&z.0, b)) { l.push(((**b).clone(), q)); } } look(b, x, l); look(p, x, l); } Sum(a) | Mul(a) => a.iter().for_each(|y| look(y, x, l)), Fun(_, a) => look(a, x, l), _ => {} } } look(&g, x, &mut l);
    if l.len() != 1 { // a polynomial times a high power of a bracket
        let i = f.iter().position(|(b, p)| matches!(b, Sum(_)) && int(p).map_or(false, |k| k > 3) && line(b, x).is_some())?; let (b, p) = &f[i]; let (a, c) = line(b, x)?; let mut r = f.to_vec(); r.remove(i); poly(&join(&r), x)?; let y = expand(&put(&join(&r), x, &over(sub(v("U"), c), a.clone()))); let t = expand(&mul(vec![y, pow(v("U"), p.clone())])); return anti(&t, "U", d - 1).map(|r| over(put(&r, "U", b), a)); }
    let (b, q) = l.pop()?; let (a, c) = line(&b, x)?; let r = q.1; fn go(e: &E, x: &str, b: &E, r: i128, y: &E) -> E { if let Pow(z, p) = e { if same(z, b) { if let Some(q) = num(p) { return pow(v("U"), of(qm(q, (r, 1)))); } } } if same(e, b) { return pow(v("U"), n(r)); } match e { V(s) if s == x => y.clone(), Sum(a) => add(a.iter().map(|t| go(t, x, b, r, y)).collect()), Mul(a) => mul(a.iter().map(|t| go(t, x, b, r, y)).collect()), Pow(z, p) => pow(go(z, x, b, r, y), go(p, x, b, r, y)), Fun(f, z) => fun(*f, go(z, x, b, r, y)), _ => e.clone() } }
    let y = over(sub(pow(v("U"), n(r)), c), a.clone()); let t = mul(vec![go(&g, x, &b, r, &y), E::Q((r, 1)), pow(v("U"), n(r - 1)), pow(a, n(-1))]); let t = best(&expand(&t), "U"); anti(&t, "U", d - 1).map(|i| put_root(&i, &b, r))
}
fn put_root(e: &E, b: &E, r: i128) -> E { match e { V(u) if u == "U" => pow(b.clone(), fr(1, r)), Pow(a, p) if matches!(&**a, V(u) if u == "U") => pow(b.clone(), mul(vec![(**p).clone(), fr(1, r)])), Sum(a) => add(a.iter().map(|t| put_root(t, b, r)).collect()), Mul(a) => mul(a.iter().map(|t| put_root(t, b, r)).collect()), Pow(a, p) => pow(put_root(a, b, r), put_root(p, b, r)), Fun(f, a) => fun(*f, put_root(a, b, r)), _ => e.clone() } }
fn by_parts(f: &[(E, E)], x: &str, d: u32) -> Option<E> {
    let i = f.iter().position(|(b, p)| matches!(b, Fun(Ln | Arcsin | Arccos | Arctan, _)) && int(p).map_or(false, |k| k > 0)).or_else(|| if f.len() > 1 { f.iter().position(|(b, p)| int(p).map_or(false, |k| k > 0 && k < 9) && poly(b, x).map_or(false, |p| p.len() < 6)) } else { None })?;
    let u = pow(f[i].0.clone(), f[i].1.clone()); let mut r = f.to_vec(); r.remove(i); let w = anti(&join(&r), x, d - 1)?; let t = mul(vec![best(&w, x), diff(&u, x)]); Some(sub(mul(vec![u, w]), anti(&expand(&t), x, d - 1)?))
}

// ---------------------------------------------------------------- back to something to show
fn ast(e: &E) -> Ast {
    let bx = |a: Ast| Box::new(a); let nu = |i: i128| Ast::N(i as f64, i.to_string()); let many = |v: Vec<Ast>| v.into_iter().reduce(|a, b| Ast::Mul(Box::new(a), Box::new(b)));
    match e {
        E::Q((a, b)) => { let m = if *b == 1 { nu(a.abs()) } else { Ast::Div(bx(nu(a.abs())), bx(nu(*b))) }; if *a < 0 { Ast::Neg(bx(m)) } else { m } }
        V(a) => Ast::V(a.clone()), Fun(f, a) => Ast::Fun(*f, bx(ast(a))), Bad => Ast::V("?".into()),
        Pow(b, p) => match num(p) { Some((1, 2)) => Ast::Fun(Sqrt, bx(ast(b))), Some((1, 3)) => Ast::Fun(Cbrt, bx(ast(b))), Some(q) if q.0 < 0 => Ast::Div(bx(nu(1)), bx(ast(&pow((**b).clone(), E::Q(neg(q)))))), _ => if minus(p) && free(b, "x") && !matches!(&**b, V(_) | E::Q(_)) { Ast::Div(bx(nu(1)), bx(ast(&pow((**b).clone(), minus_of((**p).clone()))))) } else { Ast::Pow(bx(ast(b)), bx(ast(p))) } },
        Mul(a) => {
            let (mut c, mut up, mut low) = ((1, 1), vec![], vec![]); for x in a { match x { E::Q(q) => c = *q, Pow(b, p) if num(p).map_or(false, |q| q.0 < 0) => low.push(pow((**b).clone(), E::Q(neg(num(p).unwrap())))), x => up.push(x.clone()) } }
            let rank = |e: &E| { let b = if let Pow(b, p) = e { if matches!(&**b, V(z) if z == "e") && int(p).is_none() { return 5; } &**b } else { e }; match b { E::Q(_) => 1, V(z) if z == "pi" => 0, V(z) if z == "e" => 2, V(_) => 3, Sum(_) => 4, Fun(Abs, _) => 4, _ => 6 } }; up.sort_by_key(rank); low.sort_by_key(rank); let mut sign = c.0 < 0; let (t, b) = (c.0.abs(), c.1);
            if sign { if let Some(Sum(a)) = up.iter_mut().find(|s| matches!(s, Sum(a) if a.iter().any(minus))) { for t in a.iter_mut() { *t = minus_of(t.clone()); } sign = false; } }
            let l = |v: &[E]| v.iter().map(ast).collect::<Vec<_>>(); let r = if low.is_empty() && b > 1 && up.iter().all(|z| { let mut l = vec![]; names(z, &mut l); l.is_empty() }) { let mut w = l(&up); if t > 1 { w.insert(0, nu(t)); } Ast::Div(bx(many(w).unwrap_or(nu(1))), bx(nu(b))) } else if low.is_empty() { let mut w = l(&up); if (t, b) != (1, 1) { w.insert(0, ast(&E::Q((t, b)))); } many(w).unwrap() } else { let mut w = l(&up); if t > 1 || w.is_empty() { w.insert(0, nu(t)); } let mut z = l(&low); if b > 1 { z.insert(0, nu(b)); } Ast::Div(bx(many(w).unwrap()), bx(many(z).unwrap())) }; if sign { Ast::Neg(bx(r)) } else { r }
        }
        Sum(a) => {
            let mut l = vec![]; names(e, &mut l); if l.is_empty() { let d = a.iter().fold(1, |d, t| { let q = coef(t.clone()).0; d / gcd(d, q.1) * q.1 }); if d > 1 { return Ast::Div(bx(ast(&add(a.iter().map(|t| mul(vec![n(d), t.clone()])).collect()))), bx(nu(d))); } }
            if l.is_empty() && a.iter().all(|t| matches!(coef(t.clone()).1, E::Q(_) | Pow(..))) { let mut t = a.clone(); t.sort_by_key(|t| num(t).is_none()); if minus(&t[0]) { if let Some(i) = t.iter().position(|t| !minus(t)) { let y = t.remove(i); t.insert(0, y); } } let mut i = t.into_iter(); let f = ast(&i.next().unwrap()); return i.fold(f, |o, y| if minus(&y) { Ast::Sub(bx(o), bx(ast(&minus_of(y)))) } else { Ast::Add(bx(o), bx(ast(&y))) }); }
            let deg = |t: &E| { let (_, f) = parts(t); let mut s = 0.0; for (b, p) in f { let mut l = vec![]; names(&b, &mut l); names(&p, &mut l); if l.is_empty() { continue; } if let (V(_), Some(q)) = (&b, num(&p)) { s += qv(q); } else { return None; } } Some(s) }; let mut t = a.clone(); let ds: Vec<Option<f64>> = t.iter().map(deg).collect();
            if ds.iter().all(|d| d.is_some()) { t.sort_by(|a, b| deg(b).unwrap().total_cmp(&deg(a).unwrap())); if minus(&t[0]) && !minus(t.last().unwrap()) { t.reverse(); } } else { t.sort_by_key(|t| { let mut l = vec![]; names(t, &mut l); if l.is_empty() { 1000 } else { deg(t).filter(|d| *d > 0.0).map_or(0, |d| -(d * 60.0) as i64) } }); } if minus(&t[0]) { if let Some(i) = t.iter().position(|t| !minus(t)) { let y = t.remove(i); t.insert(0, y); } }
            t.iter().map(|y| (minus(y) && !matches!(y, Sum(_)), y)).fold(None, |o: Option<Ast>, (m, y)| Some(match o { None => ast(y), Some(o) => if m { Ast::Sub(bx(o), bx(ast(&minus_of(y.clone())))) } else { Ast::Add(bx(o), bx(ast(y))) } })).unwrap()
        }
    }
}
pub fn tex(e: &E) -> String { let mut t = expr::tex(&ast(e)); for f in ["sin", "cos", "tan", "sec", "cosec", "cot", "ln", "arcsin", "arccos", "arctan"] { t = t.replace(&format!(" \\{f}"), &format!("\\,\\{f}")); } t }

// ---------------------------------------------------------------- numbers for definite integrals
const NODE: [f64; 8] = [0.991455371120812639206854697526329, 0.949107912342758524526189684047851, 0.864864423359769072789712788640926, 0.741531185599394439863864773280788, 0.586087235467691130294144691693013, 0.405845151377397166906606412076961, 0.207784955007898467600689403773245, 0.0];
const WK: [f64; 8] = [0.022935322010529224963732008058970, 0.063092092629978553290700663189204, 0.104790010322250183839876322541518, 0.140653259715525918745189590510238, 0.169004726639267902826583426598550, 0.190350578064785409913256402421014, 0.204432940075298892414161999234649, 0.209482141084727828012999174891714];
const WG: [f64; 4] = [0.129484966168869693270611432679082, 0.279705391489276667901467771423780, 0.381830050505118944950369775488975, 0.417959183673469387755102040816327];
/// The integral from a to b, halving wherever it is not yet accurate. None if it does not settle.
pub fn area(f: &dyn Fn(f64) -> f64, a: f64, b: f64) -> Option<f64> {
    let rule = |a: f64, b: f64| { let (m, h) = ((a + b) / 2.0, (b - a) / 2.0); let (mut k, mut g) = (0.0, 0.0); for i in 0..8 { let y = if i == 7 { f(m) } else { f(m - h * NODE[i]) + f(m + h * NODE[i]) }; k += WK[i] * y; if i % 2 == 1 { g += WG[i / 2] * y; } } (k * h, (k - g).abs() * h.abs()) };
    let mut st: Vec<(f64, f64, u32)> = (0..8).map(|i| (a + (b - a) * i as f64 / 8.0, a + (b - a) * (i + 1) as f64 / 8.0, 0)).collect(); let (mut s, mut lost, mut steps) = (0.0, 0.0, 0);
    while let Some((p, q, d)) = st.pop() { let (k, e) = rule(p, q); steps += 1; if steps > 30_000 { return None; } if k.is_finite() && e < 1e-13 * (1.0 + k.abs()) { s += k; } else if d >= 46 { if !k.is_finite() { return None; } lost += k.abs(); s += k; } else { let m = (p + q) / 2.0; st.push((p, m, d + 1)); st.push((m, q, d + 1)); } }
    if lost > 1e-5 * (1.0 + s.abs()) || !s.is_finite() { None } else { Some(s) }
}

// ---------------------------------------------------------------- the Calculus tab
/// A letter to work with: the one asked for, x if it is there, or the first one found.
pub fn letter(e: &E, want: &str) -> String { let mut l = vec![]; names(e, &mut l); if l.iter().any(|x| x == want) { want.into() } else if l.iter().any(|x| x == "x") || l.is_empty() { "x".into() } else { l[0].clone() } }
pub fn read(s: &str) -> Result<E, String> { if s.len() > 240 { return Err("That is too long to work with here".into()); } let t = s.trim(); let t = t.split_once('=').filter(|p| { let p = p.0.replace(' ', ""); p == "y" || (p.len() == 4 && p.ends_with(')') && p[1..].starts_with('(')) }).map_or(t, |p| p.1); if t.contains('=') { return Err("Leave out the equals sign here. To solve an equation, use the Solve tab".into()); } let e = from(&expr::parse(t)?, false)?; if bad(&e) { Err("That has no value".into()) } else { Ok(e) } }
/// A row: maths, and its decimal when that says something more.
pub fn row(name: &str, e: Option<&E>, x: f64) -> J { let dec = fmt_num(prec_num(if x.abs() < 1e-13 { 0.0 } else { x }, 10.0)); let whole = e.map_or(false, |e| int(e).is_some()); let long = name.contains("\\int"); /* an integral and its value can go on separate lines */ obj! { "h" => mathml(&match e { Some(e) if !long => format!("{name}={}", tex(e)), _ => name.to_string() }), "r" => match e { Some(e) if long => mathml(&format!("={}", tex(e))), _ => String::new() }, "q" => match e { Some(E::Q((_, d))) => { let mut d = *d; for p in [2, 5] { while d % p == 0 { d /= p; } } if d == 1 { "=" } else { "≈" } } Some(_) => "≈", None => "" }, "t" => if whole { String::new() } else { dec } } }
pub fn calculus(a: &J) -> J { work(a).unwrap_or_else(|e| obj! { "err" => e }) }
fn work(a: &J) -> Result<J, String> {
    let s = a.get("s").s(); if s.trim().is_empty() { return Ok(obj! { "rows" => Vec::<J>::new() }); } let e = read(s)?; let x = letter(&e, a.get("v").s()); let exam = a.get("exam").b(); let mut l = vec![]; names(&e, &mut l); let others = l.iter().any(|y| *y != x); let mut rows = vec![]; let mut note = String::new(); let xt = tex(&v(&x));
    let point = |k: &str| -> Result<Option<E>, String> { let t = a.get(k).s(); if t.trim().is_empty() { return Ok(None); } let p = read(t)?; let mut l = vec![]; names(&p, &mut l); if l.is_empty() { Ok(Some(p)) } else { Err("The limits and values of x must be numbers".replace("x ", &format!("{x} "))) } };
    if a.get("k").s() == "d" {
        let d = best(&diff(&e, &x), &x); if bad(&d) { return Err("That cannot be differentiated here".into()); } let d2 = best(&diff(&d, &x), &x);
        if !exam { rows.push(obj! { "h" => mathml(&format!("\\frac{{dy}}{{d{xt}}}={}", tex(&d))), "big" => true }); if !bad(&d2) { rows.push(obj! { "h" => mathml(&format!("\\frac{{d^2y}}{{d{xt}^2}}={}", tex(&d2))) }); } }
        if let Some(p) = point("at")? { if others { return Err(format!("To find a value, use no letters other than {x}")); } let pv = val(&p, &[]); let at = |e: &E| { let y = val(e, &[(&x, pv)]); let w = best(&put(e, &x, &p), &x); (y, if exam || bad(&w) || size(&w) > 14 { None } else { Some(w) }) }; let (y, ye) = at(&e); let (m, me) = at(&d); if !y.is_finite() || !m.is_finite() { return Err(format!("There is no gradient at {x} = {}", crate::maths::nm(pv))); }
            rows.push(row("y", ye.as_ref(), y)); rows.push(row(&format!("\\frac{{dy}}{{d{xt}}}"), me.as_ref(), m)); if exam { for r in rows.iter_mut().zip(["y".to_string(), format!("\\frac{{dy}}{{d{xt}}}")]) { r.0.set("h", mathml(&format!("{}=", r.1))); } }
            if let (Some(m), Some(y), false) = (me, ye, exam) { let z = v(&x); let through = |m: E| expand(&add(vec![mul(vec![m.clone(), z.clone()]), sub(y.clone(), mul(vec![m, p.clone()]))])); rows.push(obj! { "h" => mathml(&format!("\\text{{Tangent: }}y={}", tex(&through(m.clone())))) }); rows.push(obj! { "h" => mathml(&if is(&m, 0) { format!("\\text{{Normal: }}{xt}={}", tex(&p)) } else { format!("\\text{{Normal: }}y={}", tex(&through(minus_of(pow(m, n(-1)))))) }) }); } }
        else if exam { note = "In a mock, give a value to find the gradient there. Exam calculators cannot show the derivative itself.".into(); }
    } else {
        let f = integral(&e, &x); let (p, q) = (point("from")?, point("to")?); let body = format!("{}\\,d{xt}", if matches!(e, Sum(_)) { format!("\\left({}\\right)", tex(&e)) } else { tex(&e) });
        if !exam { match &f { Some(f) => rows.push(obj! { "h" => mathml(&format!("\\int {body}")), "r" => mathml(&format!("={}+c", tex(f))), "big" => true }), None => note = "This has no antiderivative that the calculator can find. With limits, it can still find the value.".into() } }
        match (p, q) {
            (Some(p), Some(q)) => { if others { return Err(format!("To find a value, use no letters other than {x}")); } let (a, b) = (val(&p, &[]), val(&q, &[])); let y = if a == b { Some(0.0) } else { area(&|t| val(&e, &[(&x, t)]), a, b) }; let dif = f.as_ref().map(|f| best(&sub(put(f, &x, &q), put(f, &x, &p)), &x)).filter(|d| !bad(d)); let dv = dif.as_ref().map_or(f64::NAN, |d| val(d, &[])); let Some(y) = y else { return Err("That integral has no value: the curve is undefined, or shoots off to infinity, between those limits".into()) };
                let close = dv.is_finite() && (dv - y).abs() < 2e-5 * (1.0 + y.abs()); let name = format!("\\int_{{{}}}^{{{}}} {body}", tex(&p), tex(&q)); let d = dif.filter(|d| close && !exam && size(d) < 26); if note.starts_with("This has") { note = "There is no exact form here, so this value is worked out numerically.".into(); } rows.push(match &d { Some(d) => row(&name, Some(d), dv), None => row(&format!("{name}="), None, if close { dv } else { y }) }); }
            (None, None) => if exam { note = "In a mock, give both limits to find the value. Exam calculators cannot show the integral itself.".into(); }, _ => note = "Give both limits, or leave both empty.".into(),
        }
    }
    let mut t = key(&e); t.retain(|c| c.is_ascii_alphabetic()); if ["Sin", "Cos", "Tan", "Sec", "Cot"].iter().any(|k| t.contains(k)) && note.is_empty() { note = "Angles are in radians.".into(); } Ok(obj! { "rows" => rows, "note" => note, "v" => x })
}
