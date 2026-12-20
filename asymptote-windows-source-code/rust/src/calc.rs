//! Calculations and distributions, and how numbers are written. Graphs are in graph.rs.
use crate::expr::*;
use crate::json::J;
use crate::maths::*;
use crate::mathml::mathml;
use std::fmt::Write;

pub fn neat(x: f64, n: f64) -> String { nm(round(x, n)).replace('-', "−") }

pub fn fmt_num(v: f64) -> String { if !v.is_finite() { return "undefined".into(); } let a = v.abs(); if a != 0.0 && (a >= 1e12 || a < 1e-6) { let e = a.log10().floor(); let m = prec_num(v / 10f64.powf(e), 10.0); let (m, e) = if m.abs() >= 10.0 { (m / 10.0, e + 1.0) } else { (m, e) }; return format!("{} × 10<sup>{}</sup>", js(m), js(e)).replace('-', "−"); } nm(v).replace('-', "−") }
/// "1.5e-3" as a calculator would write it, without touching "2e" or "3e^x".
fn powers_of_ten(s: &str) -> String {
    let c: Vec<char> = s.chars().collect(); let (mut o, mut i) = (String::new(), 0);
    while i < c.len() { if (c[i] == 'e' || c[i] == 'E') && i > 0 && (c[i - 1].is_ascii_digit() || c[i - 1] == '.') { let mut k = i + 1; if matches!(c.get(k), Some('+' | '-')) { k += 1; } let st = k; while c.get(k).map_or(false, |d| d.is_ascii_digit()) { k += 1; } if k > st && !c.get(k).map_or(false, |d| d.is_ascii_lowercase() || *d == '(' || *d == '.') && (c[i] == 'E' || st == i + 1 || c[i + 1] == '-') { let _ = write!(o, "*10^({})", c[i + 1..k].iter().collect::<String>().trim_start_matches('+')); i = k; continue; } } o.push(c[i]); i += 1; } o
}
/// One line of the scientific calculator.
pub fn sci(a: &J) -> J {
    let s = powers_of_ten(&a.get("s").s().replace("Ans", &format!("({})", js(a.get("ans").n())))); if s.trim().is_empty() || s.len() > 2000 { return obj! { "h" => "" }; }
    match parse(&s) { Err(e) => obj! { "err" => e }, Ok(t) if !vars(&t).is_empty() => obj! { "err" => "Only numbers here: use the Graph tab for letters" }, Ok(t) => { let v = ev(&t, &Env { v: vec![], deg: a.get("deg").b() }); if !v.is_finite() { return obj! { "err" => "Maths error: undefined result" }; } obj! { "h" => mathml(&tex(&t)), "t" => fmt_num(v), "v" => v } } }
}
pub fn dist(a: &J) -> J {
    let v: Vec<f64> = a.get("v").arr().iter().map(|x| match x.s().trim() { "-∞" => -1e9, "∞" => 1e9, s => val_str(s) }).collect(); let g = |i: usize| v.get(i).copied().unwrap_or(f64::NAN); let f6 = |x: f64| if x.is_finite() { js(prec_num(x, 6.0)).replace('-', "−") } else { "–".into() }; let row = |t: &str, x: f64| obj! { "h" => mathml(t), "v" => f6(x) };
    let (m, s) = (g(0), g(1)); let mut rows = vec![]; let mut note = "";
    match a.get("k").s() {
        "bin" => { let (n, p, x) = (m, s, g(2)); if is_int(n) && n > 0.0 && n <= 1000.0 && (0.0..=1.0).contains(&p) && is_int(x) { rows = vec![row("P(X=x)", binPdf(n, p, x)), row("P(X\\le x)", binCdf(n, p, x)), row("P(X\\ge x)", 1.0 - binCdf(n, p, x - 1.0))]; } else { note = "Needs whole numbers n and x, and p between 0 and 1."; } }
        "nor" => if s > 0.0 { rows = vec![row("P(a<X<b)", normCdf(g(3), m, s) - normCdf(g(2), m, s)), row("P(X<b)", normCdf(g(3), m, s)), row("P(X>a)", 1.0 - normCdf(g(2), m, s))]; } else { note = "Needs σ above 0."; },
        _ => if s > 0.0 && g(2) > 0.0 && g(2) < 1.0 { rows = vec![row("x", m + s * invPhi(g(2))), row("z", invPhi(g(2)))]; } else { note = "Needs σ above 0 and an area between 0 and 1."; },
    } obj! { "rows" => rows, "note" => note }
}
