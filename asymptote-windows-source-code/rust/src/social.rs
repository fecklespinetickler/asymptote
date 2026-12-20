//! Friends: what others may see of you, the boosts and encouragement they send, and the quests shared
//! with a friend or a party. Talking to the account service is left to ui/friends.js.
use crate::course::*;
use crate::json::J;
use crate::maths::Rng;
use crate::state::*;

/// What a boost does: this much more XP, for this many questions, up to a few boosts saved up.
pub const BOOST: f64 = 1.5;
const BOOST_FOR: f64 = 10.0;
const BOOST_MOST: f64 = 30.0;
const HOUR: f64 = 3_600_000.0;
/// What the weekly quests count, and how much one person might do in a week.
const TEAM: [(&str, f64, &str); 4] = [("full", 30.0, "get {} questions fully right"), ("xp", 1200.0, "earn {} XP"), ("sets", 5.0, "finish {} practice sets"), ("wk", 15.0, "show working on {} questions")];
/// Ready-made encouragement. Only the number is sent, so the list may grow but not change order.
pub const CHEERS: [&str; 12] = ["You’ve got this!", "Keep going, you’re so close.", "Proud of you.", "Nice streak!", "One more question?", "Break time. You’ve earned it.", "Good luck with the mock!", "You’re on fire.", "Integrate that confidence.", "Don’t forget the + c!", "Your gradient is positive.", "See you at three stars."];

/// Weeks start on Monday.
pub fn week() -> f64 { (today() + 3).div_euclid(7) as f64 }
fn seed(s: &str) -> u32 { s.bytes().fold(0x811c_9dc5, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193)) }

impl App {
    /// This week's counts, started afresh each Monday.
    fn week_counts(&mut self) -> &mut J { let w = week(); if self.s.get("week").get("w").n() != w { self.s.set("week", obj! { "w" => w }); } self.s.entry("week") }
    pub fn count_week(&mut self, k: &str, n: f64) { if k == "mocks" || TEAM.iter().any(|t| t.0 == k) { let w = self.week_counts(); let v = w.get(k).n(); w.set(k, v + n); } }
    /// What friends see. Never an email address, an answer or a mark.
    pub fn card(&mut self) -> J {
        let l = xp_level(self.s.get("xp").n()); let r = crate::game::rank(l); let wk = self.week_counts().clone(); let sc = self.scope();
        obj! { "name" => self.s.get("name").s(), "title" => self.s.get("title").s(), "level" => l, "rank" => r.2, "sym" => r.1, "streak" => self.streak(), "done" => sc.iter().filter(|c| self.stars(c.id) > 0.0).count(), "full" => sc.iter().filter(|c| self.full(c.id)).count(), "week" => wk }
    }
    /// How many more questions earn extra XP.
    pub fn boosted(&self) -> f64 { self.s.get("boost").get("n").n() }
    /// Use up one boosted question. Gives what its XP is multiplied by.
    pub fn use_boost(&mut self) -> f64 { let n = self.boosted(); if n <= 0.0 { return 1.0; } self.s.entry("boost").set("n", n - 1.0); if n == 1.0 { self.toast("Your boost has run out", ""); } BOOST }
    /// Something a friend sent. Each is taken once, and each friend can boost you once a day.
    pub fn gift(&mut self, by: &str, name: &str, k: &str, n: usize, at: f64) -> bool {
        let id = format!("{k}-{by}"); let seen = self.s.entry("soc").entry("seen"); let was = seen.get(&id).n(); if at <= was || (k == "boost" && was > 0.0 && at - was < 20.0 * HOUR) { return false; } seen.set(&id, at);
        let who: String = if name.trim().is_empty() { "A friend".into() } else { name.chars().filter(|c| !c.is_control()).take(24).collect() };
        if k == "boost" { let has = self.boosted(); self.s.set("boost", obj! { "n" => (has + BOOST_FOR).min(BOOST_MOST), "by" => who.as_str() }); self.toasts.push(obj! { "kind" => "gift", "msg" => format!("{who} sent you a boost"), "sub" => format!("Half as much XP again on your next {BOOST_FOR} questions") }); }
        else { self.toasts.push(obj! { "kind" => "gift", "msg" => CHEERS.get(n).copied().unwrap_or(CHEERS[0]), "sub" => format!("From {who}") }); }
        self.save(); true
    }
    /// The week's quest shared by a friendship or party, the same for everyone in it, and who has done what.
    pub fn team(&mut self, id: &str, others: &[J], party: bool) -> J {
        let w = week(); let mut r = Rng::new(seed(id) ^ (w as u32).wrapping_mul(2654435761)); let (k, each, text) = r.pick(&TEAM); let many = others.len() as f64 + 1.0; let share = each * [0.8, 1.0, 1.2][r.below(3)]; let step = if k == "xp" { 100.0 } else if each >= 15.0 { 5.0 } else { 1.0 }; let of = (share * many / step).round() * step;
        let mine = self.week_counts().get(k).n(); let mut parts = vec![mine]; parts.extend(others.iter().map(|o| if o.get("w").n() == w { o.get(k).n().clamp(0.0, 1e6) } else { 0.0 })); let at: f64 = parts.iter().sum(); let done = at >= of;
        let claimed = self.s.get("soc").get("won").get(id).n() == w; let text = format!("Together, {}", text.replace("{}", &group(of))); let prize = if party { 200.0 } else { 120.0 };
        if done && mine > 0.0 && !claimed && !others.is_empty() {
            let won = self.s.entry("soc").entry("won"); won.set(id, w); let old: Vec<String> = won.members().iter().filter(|m| m.1.n() < w).map(|m| m.0.clone()).collect(); for o in old { won.remove(&o); }
            self.count(if party { "party" } else { "duo" }, 1.0); self.toasts.push(obj! { "kind" => "quest", "msg" => if party { "Party quest done" } else { "Friend quest done" }, "sub" => format!("{text}. +{prize} XP") }); self.add_xp(prize);
        }
        obj! { "text" => text, "at" => at.min(of), "of" => of, "parts" => parts, "done" => done, "xp" => prize, "left" => (7 - (today() + 3).rem_euclid(7)) as f64 }
    }
    /// Remember how friends are set up on this account.
    pub fn soc_set(&mut self, k: &str, v: &J) -> Result<(), String> {
        let s = self.s.entry("soc"); let text = |n: usize| { let t = v.s(); if t.len() <= n && t.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') { Ok(t.to_string()) } else { Err("That did not look right.".to_string()) } };
        match k { "on" | "mute" => s.set(k, v.b()), "code" | "party" => { let t = text(40)?; s.set(k, t); } "read" => { let id = v.get("id").s(); if id.is_empty() || id.len() > 260 || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') { return Err("That did not look right.".into()); } s.entry("read").set(id, v.get("at").n()); } "friends" => { let n = v.n(); let was = self.stat("friends"); if n > was { self.s.entry("stat").set("friends", n); } } _ => return Err("Unknown setting".into()) }
        self.save(); Ok(())
    }

    // ---------------------------------------------------------------- finished levels
    /// Full mastery: all three stars.
    pub fn full(&self, id: &str) -> bool { self.shine(id) >= 3.0 }
    /// Note levels, books and courses that have just reached full mastery. The first look at a save says nothing.
    pub fn finish_levels(&mut self, quiet: bool) -> f64 {
        let mut xp = 0.0;
        for c in CHAPTERS { if self.full(c.id) && self.s.get("full").get(c.id).is_null() {
            self.s.entry("full").set(c.id, crate::maths::now_ms()); self.dirty = true; if quiet { continue; } xp += 100.0; self.toasts.push(obj! { "kind" => "full", "msg" => format!("{} completed", c.title()), "sub" => "Full mastery. +100 XP" });
            let b = c.book(); if CHAPTERS.iter().filter(|x| x.book().id == b.id).all(|x| !self.s.get("full").get(x.id).is_null()) { xp += 500.0; self.toasts.push(obj! { "kind" => "full", "msg" => format!("{} completed", b.name), "sub" => "Every level in the book at full mastery. +500 XP" }); }
        } } xp
    }
}
/// 12000 as "12,000".
fn group(n: f64) -> String { let s = format!("{n}"); let k = s.len(); s.chars().enumerate().fold(String::new(), |mut o, (i, c)| { if i > 0 && (k - i) % 3 == 0 { o.push(','); } o.push(c); o }) }