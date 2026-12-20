//! The course map: every chapter and section has questions, and the route can always be finished.
use crate::bank;
use crate::course::*;
use crate::mathml::try_mathml;
use std::collections::HashSet;

#[test]
fn course_map() {
    let mut bad: Vec<String> = vec![]; let ids: HashSet<&str> = CHAPTERS.iter().map(|c| c.id).collect();
    assert_eq!(CHAPTERS.len(), 45); assert_eq!(ids.len(), 45);
    for (b, n) in [("p1", 14), ("s1", 11), ("p2", 12), ("s2", 8)] { let v: Vec<String> = CHAPTERS.iter().filter(|c| c.book().id == b).map(|c| c.n().to_string()).collect(); assert_eq!(v, (1..=n).map(|i| i.to_string()).collect::<Vec<_>>(), "{b}"); }
    let mut seen = HashSet::new(); let mut secs = 0;
    for c in CHAPTERS {
        for (name, ts) in c.secs { secs += 1; if ts.is_empty() { bad.push(format!("{} {name}: no questions", c.id)); } for t in *ts { seen.insert(*t); if bank::find(t).is_none() { bad.push(format!("{} {name}: {t} does not exist", c.id)); } } }
        if types_in(c.id).len() < 2 { bad.push(format!("{} has only {} question types of its own", c.id, types_in(c.id).len())); }
        for p in c.pre { if !ids.contains(p) { bad.push(format!("{} needs {p}", c.id)); } if c.yr() == "AS" && ch(p).yr() != "AS" { bad.push(format!("{} (AS) needs A-level {p}", c.id)); } if needs(p, c.id) { bad.push(format!("{} and {p} need each other", c.id)); } }
        if reward_text(c.reward).1.is_empty() { bad.push(format!("{} reward {:?}", c.id, c.reward)); }
        let st = c.spec_text(); if !st.contains('(') { bad.push(st); }
        for n in c.notes { for (i, m) in n.split('$').enumerate() { if i % 2 == 1 { if let Err(e) = try_mathml(m, false) { bad.push(format!("{}: {e} in {m}", c.id)); } } else if m.contains('\\') { bad.push(format!("{}: maths outside dollars: {m}", c.id)); } } }
    }
    for t in bank::all() { if !seen.contains(t.0) { bad.push(format!("{} is in no section", t.0)); } }
    let r: HashSet<_> = CHAPTERS.iter().map(|c| c.reward).collect(); assert_eq!(r.len(), 45, "rewards must differ");
    for lv in ["AS", "A2"] { let sc: Vec<&Ch> = CHAPTERS.iter().filter(|c| lv == "A2" || c.yr() == "AS").collect(); let mut d: HashSet<&str> = HashSet::new(); for _ in 0..45 { for c in &sc { if c.pre.iter().all(|p| d.contains(p)) { d.insert(c.id); } } } assert_eq!(d.len(), sc.len(), "route {lv}"); }
    println!("45 chapters, {secs} sections, {} question types; own types per chapter: {}", seen.len(), CHAPTERS.iter().map(|c| format!("{} {}", c.id, types_in(c.id).len())).collect::<Vec<_>>().join(", "));
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}