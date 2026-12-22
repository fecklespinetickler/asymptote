//! What release Turing added: completed levels, boosts, shared quests and what friends can see.
use crate::api;
use crate::course::*;
use crate::json::J;
use crate::social::week;
use crate::state::*;
fn go(a: &mut App, n: &str, b: J) -> J { let r = api::reply(a, n, &b); assert!(r.get("error").is_null(), "{n}: {}", r.get("error").s()); r.get("d").clone() }
fn fill(a: &mut App, id: &str) { let r = a.rec_mut(id); r.set("m", 1.0); r.set("stars", 3.0); r.set("n", 9.0); }

#[test]
fn completed() {
    let mut a = App::new(J::Obj(vec![])); fill(&mut a, "p1-1"); a.save(); let r = api::reply(&mut a, "baseSkip", &J::Null); let t = r.get("toasts").text(); assert!(t.contains("completed") && t.contains("Limit reached"), "{t}"); let xp = a.s.get("xp").n(); assert!(xp >= 180.0);
    let r = api::reply(&mut a, "soc", &obj! { "k" => "on", "v" => true }); assert!(!r.get("toasts").text().contains("completed"), "said once"); let c = go(&mut a, "course", J::Null); assert_eq!(c.get("full").n(), 1.0); assert!(c.get("books").at(0).get("chs").at(0).get("full").b()); assert!(go(&mut a, "chapter", obj! { "id" => "p1-1" }).get("full").b());
    for c in CHAPTERS.iter().filter(|c| c.book().id == "p1") { fill(&mut a, c.id); } a.save(); let r = api::reply(&mut a, "soc", &obj! { "k" => "on", "v" => true }); assert!(r.get("toasts").text().contains("Every level in the book"));
    // A save from 1.3.0 keeps its progress, and levels already mastered are marked without a flood of messages.
    let mut old = a.s.clone(); old.remove("full"); old.remove("soc"); old.remove("discord"); let b = App::new(old); assert_eq!(b.s.get("full").members().len(), 14); assert!(b.toasts.is_empty() && b.s.get("discord").b()); assert_eq!(b.s.get("xp"), a.s.get("xp")); assert!(crate::store::begin(&b.s).is_none());
}
#[test]
fn boosts() {
    let mut a = App::new(J::Obj(vec![])); go(&mut a, "baseSkip", J::Null); let h = 3_600_000.0; let gift = |k: &str, at: f64| obj! { "id" => "abc", "name" => "Ada", "k" => k, "n" => 2, "at" => at };
    assert!(go(&mut a, "gift", gift("boost", 100.0 * h)).get("new").b()); assert!(!go(&mut a, "gift", gift("boost", 100.0 * h)).get("new").b()); assert!(!go(&mut a, "gift", gift("boost", 110.0 * h)).get("new").b(), "one a day"); assert_eq!(a.boosted(), 10.0); assert!(go(&mut a, "gift", gift("cheer", 100.0 * h)).get("new").b());
    let mut seen = vec![]; for _ in 0..12 { let before = a.s.get("xp").n(); go(&mut a, "practice", obj! { "id" => "p1-1", "sec" => 1 }); let v = go(&mut a, "quiz", J::Null); let q = crate::bank::make(crate::bank::find(v.get("q").get("tpl").s()).unwrap(), v.get("q").get("seed").n() as u32); let ans: Vec<String> = q.parts.iter().map(|p| p.a.canon()).collect(); let v = go(&mut a, "check", obj! { "ans" => ans }); let says = v.get("xp").n(); a.s.entry("stat").set("combo", 0.0); go(&mut a, "quizNext", J::Null); assert!(a.s.get("xp").n() > before); seen.push((says, q.marks())); go(&mut a, "quizEnd", J::Null); }
    assert_eq!(a.boosted(), 0.0); assert!(seen[0].0 >= seen[0].1 * 15.0 && seen[11].0 < seen[11].1 * 15.0, "{seen:?}"); for d in 2..9 { go(&mut a, "gift", gift("boost", 100.0 * h + d as f64 * 24.0 * h)); } assert_eq!(a.boosted(), 30.0);
}
#[test]
fn shared_quests() {
    let mut a = App::new(J::Obj(vec![])); let mut b = App::new(J::Obj(vec![])); for x in [&mut a, &mut b] { go(x, "baseSkip", J::Null); } let (ca, cb) = (go(&mut a, "card", J::Null), go(&mut b, "card", J::Null));
    let (qa, qb) = (go(&mut a, "team", obj! { "id" => "u1_u2", "others" => vec![cb.get("week").clone()] }), go(&mut b, "team", obj! { "id" => "u1_u2", "others" => vec![ca.get("week").clone()] })); assert_eq!((qa.get("text"), qa.get("of")), (qb.get("text"), qb.get("of"))); assert!(!qa.get("done").b() && (1.0..=7.0).contains(&qa.get("left").n()));
    for k in ["full", "xp", "sets", "wk"] { a.count(k, 1.0); } let rich = obj! { "w" => week(), "full" => 9e5, "xp" => 9e5, "sets" => 9e5, "wk" => 9e5 }; let stale = { let mut s = rich.clone(); s.set("w", week() - 1.0); s };
    let team = |o: &J| obj! { "id" => "u1_u2", "others" => vec![o.clone()] }; assert!(!go(&mut a, "team", team(&stale)).get("done").b(), "last week does not count"); let x0 = a.s.get("xp").n(); assert!(go(&mut a, "team", team(&rich)).get("done").b()); let x1 = a.s.get("xp").n(); assert!(x1 >= x0 + 120.0); go(&mut a, "team", team(&rich)); assert_eq!(a.s.get("xp").n(), x1, "paid once"); assert!(a.earned("duo1"));
    let mut c = App::new(J::Obj(vec![])); go(&mut c, "team", team(&rich)); assert!(!c.earned("duo1"), "nothing for doing nothing"); assert!((0..40).map(|i| go(&mut c, "team", obj! { "id" => format!("p{i}"), "party" => true, "others" => vec![stale.clone(), stale.clone()] }).get("text").s().to_string()).collect::<std::collections::HashSet<_>>().len() > 5);
    let t = ca.text(); for w in ["email", "exams", "pfp", "types"] { assert!(!t.contains(w)); } for (k, v) in [("code", "a/b"), ("party", "x\"y"), ("nope", "1")] { assert!(!api::reply(&mut a, "soc", &obj! { "k" => k, "v" => v }).get("error").is_null()); }
}

/// Discord's side of the pipe, played by the test: what was sent to it, and what it will say.
struct Pipe { out: Vec<u8>, say: std::io::Cursor<Vec<u8>> }
impl std::io::Read for Pipe { fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> { self.say.read(b) } }
impl std::io::Write for Pipe { fn write(&mut self, b: &[u8]) -> std::io::Result<usize> { self.out.extend(b); Ok(b.len()) } fn flush(&mut self) -> std::io::Result<()> { Ok(()) } }
#[test]
fn discord() {
    use crate::rpc::*; let pipe = |say: Vec<Vec<u8>>| Pipe { out: vec![], say: std::io::Cursor::new(say.concat()) }; let sent = |p: &Pipe| { let mut v = vec![]; let mut b = &p.out[..]; while b.len() >= 8 { let k = u32::from_le_bytes(b[..4].try_into().unwrap()); let n = u32::from_le_bytes(b[4..8].try_into().unwrap()) as usize; v.push((k, J::parse(std::str::from_utf8(&b[8..8 + n]).unwrap()).unwrap())); b = &b[8 + n..]; } v };
    let mut p = pipe(vec![frame(1, &obj! { "evt" => "READY" })]); assert_eq!(greet(&mut p, "123456789012345678").unwrap().get("evt").s(), "READY"); let s = sent(&p); assert_eq!((s[0].0, s[0].1.text().as_str()), (0, "{\"v\":1,\"client_id\":\"123456789012345678\"}"));
    // it answers "are you there?" before carrying on, and accents count as bytes
    let mut p = pipe(vec![frame(3, &obj! { "x" => "y" }), frame(1, &J::Null)]); let say = obj! { "details" => "Practising: Poisson’s", "pic" => "a/b" }; tell(&mut p, Some(activity(&say, 1700000000000.0)), 1.0).unwrap(); let s = sent(&p); let a = s[0].1.get("args").get("activity"); assert_eq!(s[0].0, 1); assert_eq!(s[0].1.get("cmd").s(), "SET_ACTIVITY"); assert_eq!(a.get("details").s(), "Practising: Poisson’s"); assert!(a.get("state").is_null()); assert!(s[0].1.text().contains("\"start\":1700000000000")); assert_eq!(s[1].0, 4); assert!(a.get("assets").get("large_image").s().ends_with("/app/rpc/home.png")); assert!(a.get("assets").get("small_text").is_null()); assert_eq!(a.get("buttons").arr().len(), 1);
    // a paper counts down to its end
    let x = activity(&obj! { "details" => "Mock", "state" => "Question 2 of 9", "pic" => "hades", "me" => "Level 8", "end" => 1700000009000.5 }, 1700000000000.0); assert_eq!(x.get("timestamps").text(), "{\"end\":1700000009000}"); assert!(x.get("assets").get("large_image").s().ends_with("/app/rpc/hades.png")); assert_eq!(x.get("state").s(), "Question 2 of 9");
    let mut p = pipe(vec![frame(1, &J::Null)]); tell(&mut p, None, 2.0).unwrap(); assert!(sent(&p)[0].1.get("args").get("activity").is_null()); assert!(greet(&mut pipe(vec![frame(2, &J::Null)]), "1").is_err()); assert!(greet(&mut pipe(vec![]), "1").is_err());
}

/// The account's shared copy, passed between the two apps the way the screens do it.
#[test]
fn one_account_two_apps() {
    let new = || App::new(J::Obj(vec![])); let (mut a, mut c, mut there) = (new(), new(), J::Null);
    fn sync(x: &mut App, there: &mut J) -> Vec<String> { let r = go(x, "shared", obj! { "there" => there.clone() }); if !r.get("put").is_null() { *there = r.get("put").clone(); let again = go(x, "shared", obj! { "there" => there.clone() }); assert!(again.get("put").is_null(), "settled"); } r.get("changed").arr().iter().map(|k| k.s().to_string()).collect() }
    let set = |x: &mut App, k: &str, v: J| { go(x, "set", obj! { "k" => k, "v" => v }); }; let soc = |x: &mut App, k: &str, v: J| { go(x, "soc", obj! { "k" => k, "v" => v }); };
    let same = |a: &App, c: &App| { for k in ["name", "pfp"] { assert_eq!(a.s.get(k), c.s.get(k), "{k}"); } for k in ["on", "code", "mute", "nick"] { assert_eq!(a.shell().get("soc").get(k), c.shell().get("soc").get(k), "{k}"); } };
    // Asymptote is set up, Cartesian is new. A picture only Asymptote has unlocked goes across too
    set(&mut a, "name", "Ada".into()); a.s.set("pfp", obj! { "k" => "set", "id" => "dragon" }); soc(&mut a, "code", "AAAA2222".into()); soc(&mut a, "on", true.into()); soc(&mut a, "read", obj! { "id" => "u1_u2", "at" => 50.0 }); a.s.set("xp", 900.0);
    assert!(sync(&mut a, &mut there).is_empty()); assert!(!c.pfp_open("dragon")); assert_eq!(sync(&mut c, &mut there), ["name", "pfp", "code", "on"]); same(&a, &c); assert!(a.s.get("xp").n() >= 900.0 && c.s.get("xp").n() < 200.0, "XP stays apart"); assert_eq!(c.shell().get("soc").get("read").get("u1_u2").n(), 50.0);
    let rev = c.dirty; assert!(sync(&mut c, &mut there).is_empty() && sync(&mut a, &mut there).is_empty()); assert_eq!(rev, c.dirty);
    // a change in either app reaches the other, and clearing something counts as a change
    set(&mut c, "name", "Grace".into()); set(&mut a, "pfp", obj! { "k" => "set", "id" => "cat" }); sync(&mut c, &mut there); assert_eq!(sync(&mut a, &mut there), ["name"]); assert_eq!(sync(&mut c, &mut there), ["pfp"]); same(&a, &c);
    soc(&mut a, "code", "".into()); soc(&mut a, "on", false.into()); sync(&mut a, &mut there); assert_eq!(sync(&mut c, &mut there), ["code", "on"]); same(&a, &c);
    // if a send fails, the change is still waiting; both changed at once, the last to arrive wins and they still agree
    set(&mut a, "name", "Emmy".into()); let _lost = go(&mut a, "shared", obj! { "there" => there.clone() }); assert_eq!(go(&mut a, "shared", obj! { "there" => there.clone() }).get("put").get("name").s(), "Emmy"); set(&mut c, "name", "Mary".into()); sync(&mut a, &mut there); sync(&mut c, &mut there); sync(&mut a, &mut there); same(&a, &c); assert_eq!(a.s.get("name").s(), "Mary");
    // both had friends on before they shared: one code is left. Erasing one app's progress brings the profile back
    let (mut x, mut y, mut t) = (new(), new(), J::Null); for (z, code) in [(&mut x, "BBBB3333"), (&mut y, "CCCC4444")] { soc(z, "code", code.into()); soc(z, "on", true.into()); } sync(&mut x, &mut t); assert_eq!(sync(&mut y, &mut t), ["code"]); same(&x, &y); go(&mut y, "reset", J::Null); sync(&mut y, &mut t); same(&x, &y);
    // nothing odd gets in, and a picture this version does not know is left for the app that does
    let odd = obj! { "name" => "N\u{7}ew", "pfp" => "{\"k\":\"set\",\"id\":\"future\"}", "nick" => "", "code" => "../x", "on" => true, "mute" => false, "read" => obj! { "a/b" => 5.0, "ok_1" => 7.0 } }; let mut z = new(); let r = go(&mut z, "shared", obj! { "there" => odd }); assert_eq!(z.s.get("name").s(), "New"); assert!(z.s.get("pfp").is_null() && z.shell().get("soc").get("code").s().is_empty()); assert_eq!(z.shell().get("soc").get("read").members().len(), 1); assert!(r.get("put").get("pfp").s().contains("future"));
}