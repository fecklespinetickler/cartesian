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
    fn week_counts(&mut self) -> &mut J {
        let w = week(); let old = self.s.get("week").clone();
        if old.get("w").n() != w { if old.get("xp").n() > 0.0 { let mut v = self.s.get("weeks").arr().to_vec(); v.push(old); let from = v.len().saturating_sub(26); self.s.set("weeks", v.split_off(from)); } self.s.set("week", obj! { "w" => w }); }
        self.s.entry("week")
    }
    /// The student's own side of the leaderboard: the last twelve weeks, and the bests worth beating.
    pub fn ranks_view(&mut self) -> J {
        let now = self.week_counts().clone(); let w = week(); let mut all = self.s.get("weeks").arr().to_vec(); all.push(now); let top = all.iter().map(|x| x.get("xp").n()).fold(0.0, f64::max).round();
        let weeks: Vec<J> = (0..12).rev().map(|i| { let x = all.iter().find(|x| x.get("w").n() == w - i as f64); let g = |k: &str| x.map_or(0.0, |x| x.get(k).n()).round(); obj! { "ago" => i as f64, "xp" => g("xp"), "full" => g("full"), "sets" => g("sets") } }).collect();
        let (mut run, mut longest) = (0.0, 0.0f64); for d in (0..800).rev() { if self.s.get("days").get(&day_key(today() - d)).n() > 0.0 { run += 1.0; longest = longest.max(run); } else { run = 0.0; } }
        let mut bests: Vec<(String, String)> = vec![]; let mut add = |t: &str, v: String, n: f64| if n > 0.0 { bests.push((t.to_string(), v)); };
        add("Best week", format!("{} XP", group(top)), top); add("Longest streak", plural(longest, "day"), longest); let c = self.stat("bestCombo"); add("Best combo", format!("{c} in a row"), c);
        let m = self.s.get("exams").arr().iter().filter(|x| x.get("state").s() == "done" && x.get("marks").n() > 0.0).map(|x| 100.0 * x.get("score").n() / x.get("marks").n()).fold(0.0, f64::max).round(); add("Best mock", format!("{m}%"), m);
        for (id, name) in MODES.iter().map(|m| (m.0, m.1)) { let n = self.s.get("best").get(id).n(); add(name, format!("{n}"), n); }
        for g in crate::arcade::GAMES { let n = self.arc_best(g.0); add(g.1, format!("{n} of 1,000"), n); }
        obj! { "w" => w, "weeks" => weeks, "left" => (7 - (today() + 3).rem_euclid(7)) as f64, "bests" => bests.iter().map(|b| obj! { "t" => b.0.as_str(), "v" => b.1.as_str() }).collect::<Vec<_>>() }
    }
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
        match k { "on" | "mute" | "all" => s.set(k, v.b()), "nick" => s.set(k, v.s().trim().chars().filter(|c| !c.is_control()).take(24).collect::<String>()), "code" | "party" => { let t = text(40)?; s.set(k, t); } "read" => { let id = v.get("id").s(); if id.is_empty() || id.len() > 260 || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') { return Err("That did not look right.".into()); } s.entry("read").set(id, v.get("at").n()); } "friends" => { let n = v.n(); let was = self.stat("friends"); if n > was { self.s.entry("stat").set("friends", n); } } _ => return Err("Unknown setting".into()) }
        self.save(); Ok(())
    }

    // ---------------------------------------------------------------- one account, two apps
    /// Your name, picture, nickname and how friends are set up, as text, so that both sides can be compared.
    fn mine(&self, k: &str) -> String { let soc = self.s.get("soc"); match k { "name" => self.s.get("name").s().into(), "pfp" => { let p = self.s.get("pfp"); if p.is_null() { String::new() } else { p.text() } } "on" | "mute" => if soc.get(k).b() { "1".into() } else { String::new() }, _ => soc.get(k).s().into() } }
    /// Bring these into line with `there`, the copy that both apps share. What has changed here since they last matched
    /// goes there; anything else comes from there. Gives what to send, if anything, and what changed here. Call it again
    /// with what was sent once that has worked: until then nothing here counts as shared.
    pub fn shared(&mut self, there: &J) -> J {
        let new = there.is_null(); let mark = |t: &str| format!("{:016x}", t.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3)));
        let (mut put, mut send, mut changed) = (J::Obj(vec![]), new, vec![]);
        for k in ["name", "pfp", "nick", "code", "on", "mute"] {
            let here = self.mine(k); let far = there.get(k); let far = if matches!(far, J::Bool(_)) { if far.b() { "1".into() } else { String::new() } } else { far.s().to_string() }; let was = self.s.get("shared").get(k).s().to_string();
            // the first time, what is there wins unless there is nothing there
            let keep = new || if was.is_empty() { far.is_empty() } else { mark(&here) != was }; let mut now = if keep { here.clone() } else { far.clone() };
            if !keep && far != here {
                let ok = match k { "name" => { self.s.set("name", far.chars().filter(|c| !c.is_control()).take(24).collect::<String>()); true } "pfp" => match if far.is_empty() { Ok(J::Null) } else { J::parse(&far).and_then(|p| crate::game::picture(&p)) } { Ok(p) => { self.s.set("pfp", p); true } Err(_) => false }, "on" | "mute" => { self.s.entry("soc").set(k, !far.is_empty()); true } "code" if !far.is_empty() && (far.len() != 8 || !far.bytes().all(|b| b.is_ascii_alphanumeric())) => false, _ => self.soc_set(k, &far.as_str().into()).is_ok() };
                if !ok { put.set(k, there.get(k).clone()); continue; } changed.push(k); self.dirty = true; now = self.mine(k);
            }
            if now != far { send = true; } else if self.s.get("shared").get(k).s() != mark(&now) { self.s.entry("shared").set(k, mark(&now)); self.dirty = true; }
            if k == "on" || k == "mute" { put.set(k, !now.is_empty()); } else { put.set(k, now); }
        }
        // how far each chat has been read: the later of the two, always
        let good = |m: &&(String, J)| m.0.len() <= 260 && !m.0.is_empty() && m.0.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') && m.1.n() > 0.0; let mut read = J::Obj(self.s.get("soc").get("read").members().iter().filter(good).cloned().collect()); let old = read.clone();
        for (id, at) in there.get("read").members().iter().filter(|m| good(m)) { if at.n() > read.get(id).n() { read.set(id, at.n()); } } if read != old { self.s.entry("soc").set("read", read.clone()); self.dirty = true; }
        if read.members().iter().any(|(id, at)| at.n() > there.get("read").get(id).n()) { send = true; } put.set("read", read);
        obj! { "put" => if send { put } else { J::Null }, "changed" => changed }
    }

    // ---------------------------------------------------------------- finished levels
    /// Full mastery: all three stars.
    pub fn full(&self, id: &str) -> bool { self.shine(id) >= 3.0 }
    /// Full mastery beats a level, however it was reached: its reward and the levels after it open. Gives the levels beaten just now.
    pub fn crown(&mut self) -> Vec<&'static str> {
        let v: Vec<&'static str> = CHAPTERS.iter().filter(|c| self.stars(c.id) == 0.0 && self.full(c.id)).map(|c| c.id).collect();
        for id in &v { let r = self.rec_mut(id); r.set("stars", 3.0); r.set("by", "practice"); self.dirty = true; } v
    }
    /// Note levels, books and courses that have just reached full mastery. The first look at a save says nothing.
    pub fn finish_levels(&mut self, quiet: bool) -> f64 {
        let mut xp = 0.0; let beaten = self.crown();
        for c in CHAPTERS { if self.full(c.id) && self.s.get("full").get(c.id).is_null() {
            self.s.entry("full").set(c.id, crate::maths::now_ms()); self.dirty = true; if quiet { continue; } xp += 100.0; self.toasts.push(obj! { "kind" => "full", "msg" => format!("{} completed", c.title()), "sub" => if beaten.contains(&c.id) { format!("Three stars, so the level is beaten. You unlocked {}. +100 XP", reward_text(c.reward).1) } else { "Full mastery. +100 XP".into() } });
            let b = c.book(); if CHAPTERS.iter().filter(|x| x.book().id == b.id).all(|x| !self.s.get("full").get(x.id).is_null()) { xp += 500.0; self.toasts.push(obj! { "kind" => "full", "msg" => format!("{} completed", b.name), "sub" => "Every level in the book at full mastery. +500 XP" }); }
        } } xp
    }
}
/// 12000 as "12,000".
fn group(n: f64) -> String { let s = format!("{n}"); let k = s.len(); s.chars().enumerate().fold(String::new(), |mut o, (i, c)| { if i > 0 && (k - i) % 3 == 0 { o.push(','); } o.push(c); o }) }