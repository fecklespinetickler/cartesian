//! Everything a screen can ask for, by name. Screens send what was clicked or typed; the reply is
//! what to show next.
use crate::calc;
use crate::course::*;
use crate::feedback::{cap, slip};
use crate::json::J;
use crate::maths::{new_seed, Rng};
use crate::mathml::rich;
use crate::quiz::pick_w;
use crate::state::*;
use crate::view;

/// Commands that need no saved state can run without waiting for it.
pub fn pure(name: &str, a: &J) -> Option<J> {
    Some(match name {
        "plot" => crate::graph::plot(a), "sci" => calc::sci(a), "dist" => calc::dist(a), "table" => calc::table(a), "poly" => calc::polynomial(a), "linear" => calc::linear(a), "solve" => calc::solve(a), "matrix" => calc::matrix(a), "working" => obj! { "h" => view::working(a.get("s").s()) },
        "preview" => { let t = crate::bank::find(a.get("tpl").s())?; let q = crate::bank::make(t, a.get("seed").n() as u32); obj! { "h" => q.parts.get(a.get("p").n() as usize).map_or(String::new(), |p| view::preview(p, a.get("v").s())) } }
        "brief" => a.get("texts").arr().iter().map(|t| crate::store::unpack(t.s()).map(|x| crate::store::brief(&x)).ok()).collect::<Vec<_>>().into(),
        "bgfn" => wave(a.get("s").s()),
        _ => return None,
    })
}
/// A function of x and t for the moving background: 40 moments of 97 points each, with x from -8 to 8.
fn wave(s: &str) -> J {
    use crate::expr::{ev, parse, tex, vars, Env}; let t = s.trim(); let t = t.split_once('=').filter(|p| ["y", "f(x)"].contains(&p.0.trim())).map_or(t, |p| p.1);
    if t.len() > 80 { return obj! { "err" => "Keep it under 80 characters" }; } let e = match parse(t) { Ok(e) => e, Err(e) => return obj! { "err" => e } }; let v = vars(&e); if let Some(x) = v.iter().find(|x| *x != "x" && *x != "t") { return obj! { "err" => format!("Use only x and t, not {x}") }; }
    let n = if v.contains("t") { 40 } else { 1 }; let mut seen = 0; let f: Vec<J> = (0..n).map(|k| J::Arr((0..97).map(|i| { let y = ev(&e, &Env::of(&[("x", i as f64 / 6.0 - 8.0), ("t", k as f64 / 40.0 * TURN[1])])); if y.is_finite() && y.abs() < 1e3 { seen += 1; J::Num((y * 1e3).round() / 1e3) } else { J::Null } }).collect())).collect();
    if seen == 0 { return obj! { "err" => "That has no values between x = -8 and 8" }; } obj! { "f" => f, "h" => crate::mathml::mathml(&format!("y={}", tex(&e))) }
}
pub fn call(app: &mut App, name: &str, a: &J) -> Result<J, String> {
    let id = a.get("id").s(); let n = |k: &str| a.get(k).n() as usize; let ok = || obj! { "ok" => true };
    Ok(match name {
        "boot" | "saved" => ok(), "full" => { crate::win::full(a.get("on").b()); ok() }
        "export" => { let text = app.packed(); obj! { "text" => text, "rev" => app.rev } } "import" => { let x = crate::store::unpack(a.get("text").s())?; app.replace(x); ok() }
        "pfps" => app.pfps_view(), "did" => { app.did(a.get("k").s(), a.get("v").s()); ok() }
        // ---- friends
        "ranks" => app.ranks_view(), "card" => app.card(), "gift" => { let new = app.gift(id, a.get("name").s(), if a.get("k").s() == "boost" { "boost" } else { "cheer" }, n("n"), a.get("at").n()); obj! { "new" => new } }
        "team" => app.team(id, a.get("others").arr(), a.get("party").b()), "soc" => { app.soc_set(a.get("k").s(), a.get("v"))?; ok() } "kind" => { app.count("kind", 1.0); ok() } "shared" => app.shared(a.get("there")), "cheers" => J::Arr(crate::social::CHEERS.iter().map(|x| J::from(*x)).collect()),
        "aiAsk" => app.ai_ask(a.get("at").s(), n("q"), n("p"))?, "aiGive" => app.ai_give(a.get("at").s(), n("q"), n("p"), a.get("reply").s())?, "ownMarks" => app.own_marks(a.get("at").s(), n("q"), n("p"), a.get("n"))?,
        "home" => app.home_view(), "achs" => app.ach_view(), "bgs" => J::Arr(crate::game::BGS.iter().map(|b| obj! { "id" => b.0, "name" => b.1, "own" => app.bg_open(b.0), "from" => crate::game::ACHS.iter().find(|x| x.id == b.2).map_or(String::new(), |x| x.about.to_string()) }).collect()),
        "ready" => { crate::win::ready(); ok() } "winset" => { crate::win::open_settings(); ok() }
        "set" => {
            let v = a.get("v"); match a.get("k").s() {
                "course" if ["AS", "A2"].contains(&v.s()) => app.s.set("course", v.s()), "look" if ["system", "light", "dark"].contains(&v.s()) => app.s.set("look", v.s()), "material" if ["acrylic", "mica", "solid"].contains(&v.s()) => app.s.set("material", v.s()), "extra" => app.s.set("extra", v.b()), "sound" => app.s.set("sound", v.b()), "vol" | "mvol" | "bgk" | "cvol" | "rvol" if v.num().is_some() => app.s.set(a.get("k").s(), v.n().clamp(0.0, 100.0)), "music" | "board" | "ai" | "discord" | "crick" | "rain" | "clack" | "ndeg" => app.s.set(a.get("k").s(), v.b()), "night" if ["off", "auto", "on"].contains(&v.s()) => { app.s.set("night", v.s()); if v.s() != "off" { app.count("night", 1.0); } } "name" => app.s.set("name", v.s().trim().chars().filter(|c| !c.is_control()).take(24).collect::<String>()), "pfp" => app.set_pfp(v)?, "move" if ["full", "calm", "off"].contains(&v.s()) => app.s.set("move", v.s()),
                "bg" => { if !app.bg_open(v.s()) { return Err("That background is still locked.".into()); } app.s.set("bg", v.s()); app.tally("bgs", v.s()); }
                "bgf" => { let w = wave(v.s()); if !w.get("err").is_null() { return Err(w.get("err").s().to_string()); } app.s.set("bgf", v.s()); app.s.set("bg", "custom"); app.count("curve", 1.0); }
                // where the calculator and the notepad sit: a spot, and the sizes last used
                "panels" => { let mut o = J::Obj(vec![]); for id in ["calc", "notes"] { let p = v.get(id); let mut q = J::Obj(vec![]); if ["tl", "top", "tr", "left", "free", "right", "bl", "bottom", "br"].contains(&p.get("at").s()) { q.set("at", p.get("at").s()); } if p.get("ph").s() == "top" { q.set("ph", "top"); } for k in ["x", "y", "w", "h", "s", "v", "k", "o"] { if let Some(n) = p.get(k).num().filter(|n| n.is_finite()) { q.set(k, crate::maths::round(n.clamp(0.0, 9999.0), 3.0)); } } o.set(id, q); } app.s.set("panels", o); }
                "cursor" => { let c = crate::game::pointer(v)?; app.tally("pointers", c.get("k").s()); app.s.set("cursor", c); }
                "mods" => { let m: Vec<String> = v.arr().iter().map(|x| x.s().to_string()).collect(); if m.len() != 2 || !pair_ok(&m[0], &m[1]) { return Err("Choose two first modules, or both modules of one kind.".into()); } let order = |x: &String| BOOKS.iter().position(|b| b.id == x); let mut m = m; m.sort_by_key(order); app.s.set("mods", m); app.quiz = None; }
                "theme" => { if !app.theme_open(v.s()) { return Err("That theme is still locked.".into()); } app.s.set("theme", v.s()); app.tally("themes", v.s()); }
                "title" => { if !v.s().is_empty() && !app.owned("title").contains(&v.s()) { return Err("That title is still locked.".into()); } app.s.set("title", v.s()); }
                _ => return Err("Unknown setting".into()),
            } app.save(); ok()
        }
        // ---- baseline
        "welcome" => { let b = app.s.get("base"); obj! { "started" => !b.is_null(), "i" => b.get("i").clone(), "n" => if b.is_null() { app.base_scope().len() } else { b.get("qs").arr().len() }, "out" => { let asked = app.base_scope(); app.scope().iter().filter(|c| !asked.iter().any(|x| x.id == c.id)).map(|c| c.name).collect::<Vec<_>>() }, "counts" => { let m = app.mods(); let n = |lv: &str| CHAPTERS.iter().filter(|c| (lv == "A2" || c.yr() == "AS") && taken(c, &m)).count(); obj! { "AS" => n("AS"), "A2" => n("A2") } }, "options" => crate::course::options().iter().map(|b| obj! { "id" => b.id, "name" => b.name, "n" => CHAPTERS.iter().filter(|c| c.book().id == b.id).count() }).collect::<Vec<_>>() } }
        "baseStart" => { app.base_start(); ok() }
        "baseSkip" => { app.base_skip(); ok() }
        "baseRestart" => { app.s.set("base", J::Null); app.save(); ok() }
        "baseline" => app.base_view(),
        "baseNext" => if app.base_next(a.get("how").s()) { let b = app.s.get("base"); obj! { "done" => b.get("done").b() } } else { return Err("Enter an answer first, or choose “Not been taught this”.".into()) },
        "placed" => app.placed_view(),
        "rebase" => { for c in CHAPTERS { if app.stars(c.id) == 0.0 && app.placed(c.id) { app.rec_mut(c.id).set("placed", false); } } app.s.set("base", J::Null); app.save(); ok() }
        "reset" => { let keep: Vec<(&str, J)> = PREFS.iter().map(|k| (*k, app.s.get(k).clone())).collect(); app.s = fresh(); for (k, v) in keep { if !matches!(v, J::Null) { app.s.set(k, v); } } app.quiz = None; app.chal = J::Null; app.save(); ok() }
        // ---- course
        "course" => course(app),
        "chapter" => chapter_view(app, chapter(id).ok_or("No such chapter")?),
        "example" => {
            let c = chapter(id).ok_or("No such chapter")?; let mut r = Rng::new(new_seed()); let ts = types_for(c, n("sec").min(c.secs.len())); let want = a.get("tpl").s(); let t = pick_w(&ts, &mut r, |t| if ts.iter().any(|u| u.0 == want) { if t.0 == want { 1.0 } else { 0.0 } } else if t.0 == a.get("not").s() && ts.len() > 1 { 0.0 } else if info(t.0).auto { 3.0 } else { 1.0 }); let seed = new_seed() as f64; let q = view::get(t.0, seed); let (k, name) = section_of(c, t.0);
            obj! { "tpl" => t.0, "sec" => format!("{}.{k} {name}", c.n()), "stem" => rich(&q.q), "parts" => q.parts.iter().enumerate().filter(|(_, p)| q.parts.len() > 1 || !p.q.is_empty()).map(|(i, p)| obj! { "let" => if q.parts.len() > 1 { view::LET[i] } else { "" }, "q" => rich(&p.q), "m" => p.m }).collect::<Vec<_>>(), "steps" => view::steps(&q) }
        }
        "learn" => app.learn_view(), "lesson" => app.lesson(chapter(id).ok_or("No such chapter")?, n("sec")),
        "learnQ" => { let c = chapter(id).ok_or("No such chapter")?; app.learn_question(c.id, n("sec"), a.get("tpl").s()); app.quiz_view() } "learnDone" => app.learn_done(chapter(id).ok_or("No such chapter")?, n("sec")),
        // ---- practice
        "practice" => { let c = chapter(id).ok_or("No such chapter")?; app.practice(c.id, n("sec").min(c.secs.len())); app.quiz_view() }
        "mode" => { app.mode(a.get("k").s())?; app.quiz_view() }
        "quiz" => app.quiz_view(),
        "hint" => { app.quiz_hint(); app.quiz_view() }
        "check" => { app.quiz_check(view::strings(a.get("ans")), a.get("wk").s(), a.get("ink").s()); app.quiz_view() }
        "tickQ" => { let g = app.quiz_tick(n("p"), n("n"), a.get("on").b()); obj! { "got" => g } }
        "quizNext" => { app.quiz_next(); app.quiz_view() }
        "quizEnd" => app.quiz_end(a.get("focus").b()),
        "play" => obj! { "modes" => MODES.iter().map(|m| { let c = CHAPTERS.iter().find(|c| c.reward == ("mode", m.0)); let own = c.map_or(true, |_| app.owned("mode").contains(&m.0)); obj! { "id" => m.0, "name" => m.1, "about" => m.2, "own" => own, "ch" => c.map_or("", |c| c.id), "chName" => c.map_or(String::new(), |c| format!("{} ({})", c.name, c.label())), "note" => if m.0 == "clinic" { format!("{} waiting", plural(app.waiting().len() as f64, "question type")) } else { format!("Best: {}", app.s.get("best").get(m.0).n()) } } }).collect::<Vec<_>>() },
        "challenge" => { let c = chapter(id).ok_or("No such chapter")?; app.challenge(c.id); ok() }
        "arc" => app.arc_view(), "arcGo" => app.arc_go(a.get("k").s())?, "arcEnd" => app.arc_end(a.get("k").s(), a.get("score").n())?,
        "challengeEnd" => if app.chal.is_null() { J::Null } else { app.challenge_finish() },
        // ---- mocks
        "mocks" => app.mocks_view(),
        "past" => app.past_view(), "pastSit" => app.past_sit(a.get("k").s())?, "pastTick" => app.past_tick(a.get("left").n(), a.get("on").b()), "pastDrop" => app.past_drop(), "pastMark" => app.past_mark(a.get("k").s(), a.get("got").n())?,
        "create" => { let ids = app.create(a)?; obj! { "ids" => ids } }
        "drop" => { app.s.entry("exams").arr_mut().retain(|x| x.get("id").s() != id); app.save(); ok() }
        "cover" => app.cover_view(id),
        "begin" => { app.begin(id); ok() }
        "paper" => app.paper_view(id),
        "put" => { app.put(id, n("q"), a.get("k").s(), n("p"), a.get("v")); ok() }
        "tick" => { let (l, over) = app.tick(id, n("q"), a.get("s").n()); if over { app.submit(id, true); } obj! { "left" => l, "over" => over } }
        "blanks" => obj! { "n" => app.blanks(id) },
        "submit" => { app.submit(id, false); ok() }
        "review" => app.review_view(id),
        "claim" => { let g = app.claim(id, n("q"), n("p"), n("n"), a.get("on").b()); let part = app.exam(id).get("qs").at(n("q")).get("aw").at(n("p")).n(); obj! { "got" => g, "part" => part, "sofar" => app.so_far(id) } }
        "finish" => { let u = app.unclaimed(id); if u > 0.0 && !a.get("sure").b() { return Ok(obj! { "ask" => format!("You wrote something for {} but ticked no mark-scheme lines, so {} as zero.", plural(u, "part"), if u == 1.0 { "it counts" } else { "they count" }) }); } app.finish(id); ok() }
        "result" => app.result_view(id, a.get("focus").s()),
        "script" => app.script_view(id),
        // ---- the rest
        "progress" => progress(app),
        "rewards" => rewards(app),
        "curves" => { let own = app.owned("curve"); obj! { "own" => CURVES.iter().filter(|c| own.contains(&c.0)).map(|c| obj! { "id" => c.0, "name" => c.1, "rows" => c.2.to_vec(), "t" => c.3.to_vec() }).collect::<Vec<_>>(), "more" => CURVES.len() - own.len() } }
        // ---- graphs and the notepad. Their contents belong to the screens; they are only kept here
        "graphs" => obj! { "now" => app.s.get("graph").clone(), "list" => app.s.get("graphs").arr().iter().map(|g| obj! { "id" => g.get("id").clone(), "name" => g.get("name").clone(), "at" => g.get("at").clone(), "st" => g.get("st").clone() }).collect::<Vec<_>>() },
        "graphKeep" => { let st = a.get("st"); if st.text().len() > 300_000 { return Err("This graph is too big to save.".into()); } app.s.set("graph", st.clone()); app.save(); ok() }
        "graphSave" => {
            let st = a.get("st"); if st.text().len() > 300_000 { return Err("This graph is too big to save.".into()); } let name: String = a.get("name").s().trim().chars().take(60).collect(); let name = if name.is_empty() { "Untitled graph".to_string() } else { name }; let g = app.s.entry("graphs").arr_mut(); let now = crate::maths::now_ms();
            let id = if let Some(x) = g.iter_mut().find(|x| !id.is_empty() && x.get("id").s() == id) { x.set("name", name); x.set("st", st.clone()); x.set("at", now); id.to_string() } else { if g.len() >= 60 { return Err("You have 60 saved graphs. Delete one first.".into()); } let id = format!("g{:x}", new_seed()); g.insert(0, obj! { "id" => id.as_str(), "name" => name, "at" => now, "st" => st.clone() }); id }; app.save(); obj! { "id" => id }
        }
        "graphDrop" => { app.s.entry("graphs").arr_mut().retain(|g| g.get("id").s() != id); app.save(); ok() }
        "notes" => obj! { "cur" => app.s.get("note").s(), "pages" => app.s.get("notes").arr().iter().map(|p| obj! { "id" => p.get("id").clone(), "name" => p.get("name").clone(), "at" => p.get("at").clone() }).collect::<Vec<_>>() },
        "note" => app.s.get("notes").arr().iter().find(|p| p.get("id").s() == id).cloned().unwrap_or(J::Null),
        "noteNew" => { let g = app.s.entry("notes").arr_mut(); if g.len() >= 100 { return Err("You have 100 pages. Delete one first.".into()); } let id = format!("n{:x}", new_seed()); g.push(obj! { "id" => id.as_str(), "name" => a.get("name").s().chars().take(60).collect::<String>(), "at" => crate::maths::now_ms(), "text" => "", "ink" => "" }); app.s.set("note", id.as_str()); app.save(); obj! { "id" => id } }
        "notePut" => { let mut any = false; if let Some(p) = app.s.entry("notes").arr_mut().iter_mut().find(|p| p.get("id").s() == id) { for (k, top) in [("name", 60), ("text", 60_000), ("ink", 600_000)] { let v = a.get(k); if !v.is_null() && v.s().len() <= top { p.set(k, v.s()); any = true; } } p.set("at", crate::maths::now_ms()); } if any || app.s.get("note").s() != id { app.s.set("note", id); app.save(); } ok() }
        "noteDrop" => { app.s.entry("notes").arr_mut().retain(|p| p.get("id").s() != id); app.save(); ok() }
        _ => return Err(format!("Unknown command {name}")),
    })
}
/// Where each chapter goes on a book's map: how many steps it is from the start of the book, and how far
/// across (0 to 1). Chapters sit below the ones they build on, so a route can fork and join.
pub fn places(cs: &[&'static Ch]) -> Vec<(usize, f64)> {
    let at = |id: &str| cs.iter().position(|c| c.id == id); let mut row = vec![0usize; cs.len()];
    for _ in 0..cs.len() { for (i, c) in cs.iter().enumerate() { row[i] = c.pre.iter().filter_map(|p| at(p)).map(|j| row[j] + 1).max().unwrap_or(0); } }
    let mut lanes: Vec<&str> = cs.iter().map(|c| c.s).collect(); lanes.sort_by_key(|s| *s == "mech"); lanes.dedup(); let mut x = vec![0.5; cs.len()];
    for r in 0..=row.iter().copied().max().unwrap_or(0) { for (l, lane) in lanes.iter().enumerate() {
        let mut v: Vec<(usize, f64)> = (0..cs.len()).filter(|i| row[*i] == r && cs[*i].s == *lane).map(|i| { let up: Vec<f64> = cs[i].pre.iter().filter_map(|p| at(p)).map(|j| x[j]).collect(); (i, if up.is_empty() { 0.5 } else { up.iter().sum::<f64>() / up.len() as f64 }) }).collect();
        v.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0))); let n = v.len() as f64; for (k, (i, _)) in v.iter().enumerate() { x[*i] = (l as f64 + (k as f64 + 0.5) / n) / lanes.len() as f64; }
    } }
    row.into_iter().zip(x).collect()
}
fn course(app: &App) -> J {
    let sc = app.scope(); let nx = app.next_chapter(); let done = sc.iter().filter(|c| app.stars(c.id) > 0.0).count();
    let books: Vec<J> = BOOKS.iter().filter_map(|b| {
        let mine: Vec<&'static Ch> = sc.iter().filter(|c| c.book().id == b.id).copied().collect(); if mine.is_empty() { return None; } let at = places(&mine); let inside = |p: &&&str| mine.iter().any(|c| c.id == **p);
        let cs: Vec<J> = mine.iter().zip(&at).map(|(c, (row, x))| obj! { "id" => c.id, "n" => c.n(), "name" => c.name, "s" => c.s, "strand" => strand_name(c.s), "status" => app.status(c), "stars" => app.shine(c.id), "won" => app.stars(c.id) > 0.0, "full" => app.full(c.id), "learned" => app.learned_in(c), "here" => c.id == nx.id, "row" => *row, "x" => *x,
            "pre" => c.pre.iter().filter(inside).map(|p| p.to_string()).collect::<Vec<_>>(), "far" => c.pre.iter().filter(|p| !inside(p)).map(|p| obj! { "id" => *p, "name" => ch(p).title(), "label" => ch(p).label(), "ok" => app.passed(p) }).collect::<Vec<_>>(), "secs" => c.secs.iter().enumerate().map(|(i, s)| obj! { "name" => s.0, "on" => app.learned(c.id, i + 1), "stars" => app.section_mastery(s).0.map_or(0.0, star_of) }).collect::<Vec<_>>() }).collect();
        Some(obj! { "id" => b.id, "name" => b.name, "short" => b.short, "yr" => match b.yr { "AS" => "Year 1 and AS", "OP" => "Option", _ => "Year 2" }, "done" => mine.iter().filter(|c| app.stars(c.id) > 0.0).count(), "stars" => mine.iter().map(|c| app.shine(c.id)).sum::<f64>(), "full" => mine.iter().filter(|c| app.full(c.id)).count(), "chs" => cs })
    }).collect();
    let begun = app.placed(nx.id) || app.rec(nx.id).get("n").n() > 0.0; obj! { "books" => books, "done" => done, "full" => sc.iter().filter(|c| app.full(c.id)).count(), "n" => sc.len(), "stars" => sc.iter().map(|c| app.shine(c.id)).sum::<f64>(), "next" => obj! { "id" => nx.id, "name" => nx.title(), "label" => nx.label(), "go" => if begun { "Continue" } else { "Start" } } }
}
fn chapter_view(app: &App, c: &'static Ch) -> J {
    let tag = |c: &Ch| obj! { "id" => c.id, "name" => c.title(), "label" => c.label() }; let sc = app.scope(); let pos = CHAPTERS.iter().position(|x| x.id == c.id).unwrap(); let near = |i: Option<usize>| i.and_then(|i| CHAPTERS.get(i)).filter(|x| x.book().id == c.book().id).map(tag); let rw = reward_text(c.reward);
    let opens: Vec<J> = sc.iter().filter(|x| x.pre.contains(&c.id)).map(|x| { let w: Vec<String> = x.pre.iter().filter(|p| **p != c.id && !app.passed(p)).map(|p| ch(p).title()).collect(); let mut o = tag(x); o.set("with", if w.is_empty() { String::new() } else { format!("with {}", list(&w)) }); o }).collect();
    obj! { "id" => c.id, "n" => c.n(), "name" => c.name, "title" => c.title(), "label" => c.label(), "book" => c.book().name, "strand" => strand_name(c.s), "spec" => format!("Specification: {}", c.spec_text()), "status" => app.status(c), "stars" => app.shine(c.id), "won" => app.stars(c.id), "full" => app.full(c.id),
        "kin" => c.pre.iter().map(|p| ch(p)).chain(sc.iter().copied().filter(|x| x.pre.contains(&c.id))).map(|x| { let mut o = tag(x); o.set("stars", app.shine(x.id)); o.set("status", app.status(x)); o.set("way", if c.pre.contains(&x.id) { "builds on" } else { "leads to" }); o }).collect::<Vec<_>>(), "tried" => app.rec(c.id).get("n").n(),
        "notes" => c.notes.iter().map(|n| rich(n)).collect::<Vec<_>>(), "secs" => c.secs.iter().enumerate().map(|(i, s)| { let (m, t) = app.section_mastery(s); obj! { "n" => i + 1, "name" => s.0, "on" => app.learned(c.id, i + 1), "stars" => m.map_or(0.0, star_of), "tried" => t, "types" => s.1.len() } }).collect::<Vec<_>>(),
        "needs" => c.pre.iter().filter(|p| !app.passed(p)).map(|p| tag(ch(p))).collect::<Vec<_>>(), "reward" => obj! { "what" => rw.0, "name" => rw.1 }, "opens" => opens, "prev" => near(pos.checked_sub(1)), "next" => near(Some(pos + 1)) }
}
fn progress(app: &App) -> J {
    let ex: Vec<&J> = app.s.get("exams").arr().iter().filter(|x| x.get("state").s() == "done").collect(); let mut tg: Vec<(&str, f64)> = app.s.get("tags").members().iter().filter(|t| slip(&t.0).is_some()).map(|t| (t.0.as_str(), t.1.n())).collect(); tg.sort_by(|a, b| b.1.total_cmp(&a.1)); tg.truncate(5); let sc = app.scope(); let t = today();
    obj! { "books" => BOOKS.iter().map(|b| obj! { "name" => b.name, "chs" => sc.iter().filter(|c| c.book().id == b.id).map(|c| obj! { "id" => c.id, "n" => c.n(), "name" => c.name, "tried" => app.mastery(c.id).is_some(), "stars" => app.shine(c.id), "won" => app.stars(c.id) > 0.0, "full" => app.full(c.id) }).collect::<Vec<_>>() }).filter(|b| !b.get("chs").arr().is_empty()).collect::<Vec<_>>(),
        "exams" => ex[ex.len().saturating_sub(12)..].iter().map(|x| obj! { "id" => x.get("id").clone(), "title" => x.get("title").clone(), "pc" => pct(x.get("score").n() / x.get("marks").n()), "score" => x.get("score").clone(), "marks" => x.get("marks").clone(), "grade" => crate::exam::grade_of(x) }).collect::<Vec<_>>(),
        "slips" => tg.iter().map(|(k, n)| { let s = slip(k).unwrap(); obj! { "name" => cap(s.1), "n" => format!("{n} time{}", if *n == 1.0 { "" } else { "s" }), "tip" => s.2 } }).collect::<Vec<_>>(),
        "days" => (0..28).rev().map(|d| app.s.get("days").get(&day_key(t - d)).n()).collect::<Vec<_>>(), "xp" => app.s.get("xp").n() }
}
fn rewards(app: &App) -> J {
    let sc = app.scope(); let kind = |k: &str| sc.iter().filter(|c| c.reward.0 == k).map(|c| obj! { "id" => c.reward.1, "name" => reward_text(c.reward).1, "own" => app.stars(c.id) > 0.0, "ch" => c.id, "from" => format!("{} ({})", c.name, c.label()) }).collect::<Vec<_>>(); let mut th = vec![obj! { "id" => THEMES[0].0, "name" => THEMES[0].1, "own" => true, "ch" => "", "from" => "" }]; th.extend(kind("theme")); th.extend(crate::game::MORE_THEMES.iter().map(|t| obj! { "id" => t.0, "name" => t.1, "own" => app.theme_open(t.0), "ch" => "", "from" => crate::game::ACHS.iter().find(|x| x.id == t.2).map_or("", |x| x.about) }));
    obj! { "themes" => th, "titles" => kind("title"), "curves" => kind("curve"), "modes" => kind("mode") }
}
/// Run a command and wrap its answer with any messages and the frame's details.
pub fn reply(app: &mut App, name: &str, a: &J) -> J {
    let d = call(app, name, a); if app.dirty && !["reset", "set", "put"].contains(&name) { app.prizes(false); } if app.dirty { app.rev += 1.0; } let toasts = std::mem::take(&mut app.toasts); let mut shell = app.shell(); shell.set("win", crate::win::surroundings()); if name == "set" || name == "reset" { crate::win::refresh(); }
    let mut o = obj! { "toasts" => toasts, "shell" => shell }; match d { Ok(d) => o.set("d", d), Err(e) => o.set("error", e) } o
}
