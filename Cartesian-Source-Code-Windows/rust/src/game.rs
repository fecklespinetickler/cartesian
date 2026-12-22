//! The game around the maths: combos, daily quests, ranks, achievements and the backgrounds they unlock.
use crate::course::*;
use crate::json::J;
use crate::maths::Rng;
use crate::state::*;

// ---------------------------------------------------------------- ranks: the number sets, in order
pub const RANKS: [(f64, &str, &str); 5] = [(1.0, "ℕ", "Natural"), (5.0, "ℤ", "Integer"), (10.0, "ℚ", "Rational"), (18.0, "ℝ", "Real"), (28.0, "ℂ", "Complex")];
pub fn rank(level: f64) -> &'static (f64, &'static str, &'static str) { RANKS.iter().rev().find(|r| level >= r.0).unwrap_or(&RANKS[0]) }

// ---------------------------------------------------------------- achievements
pub struct Ach { pub id: &'static str, pub name: &'static str, pub about: &'static str, pub group: &'static str, pub goal: f64, pub xp: f64, pub at: fn(&App) -> f64, pub secret: bool }
const fn a(group: &'static str, id: &'static str, name: &'static str, about: &'static str, goal: f64, xp: f64, at: fn(&App) -> f64) -> Ach { Ach { id, name, about, group, goal, xp, at, secret: false } }
const fn hidden(x: Ach) -> Ach { Ach { secret: true, ..x } }
fn yes(b: bool) -> f64 { b as u8 as f64 }
fn done(x: &App) -> f64 { CHAPTERS.iter().filter(|c| x.stars(c.id) > 0.0).count() as f64 }
fn three(x: &App) -> f64 { CHAPTERS.iter().filter(|c| x.stars(c.id) >= 3.0 && x.rec(c.id).get("by").is_null()).count() as f64 }
fn whole(x: &App) -> f64 { CHAPTERS.iter().filter(|c| x.full(c.id)).count() as f64 }
fn book(x: &App, b: &str) -> f64 { CHAPTERS.iter().filter(|c| c.book().id == b && x.stars(c.id) > 0.0).count() as f64 }
#[cfg(any(test, feature = "fm"))]
fn size(b: &str) -> f64 { CHAPTERS.iter().filter(|c| c.book().id == b).count() as f64 }
/// Option modules with every level beaten.
#[cfg(feature = "fm")]
fn modules(x: &App) -> f64 { options().iter().filter(|b| book(x, b.id) >= size(b.id)).count() as f64 }
fn level_of(x: &App) -> f64 { xp_level(x.s.get("xp").n()) }
fn days(x: &App) -> f64 { x.s.get("days").members().iter().filter(|d| d.1.n() > 0.0).count() as f64 }
fn big_day(x: &App) -> f64 { x.s.get("days").members().iter().map(|d| d.1.n()).fold(0.0, f64::max) }
/// The strands with a level in the course being taken.
fn strands(x: &App) -> Vec<&'static str> { let sc = x.scope(); STRANDS.iter().map(|s| s.0).filter(|s| sc.iter().any(|c| c.s == *s)).collect() }
fn best(x: &App, k: &str) -> f64 { x.s.get("best").get(k).n() }

pub const ACHS: &[Ach] = &[
    a("Questions", "base", "Plotted", "Finish the baseline test", 1.0, 30.0, |x| yes(x.s.get("base").get("done").b() && !x.s.get("base").get("skipped").b())),
    a("Questions", "q10", "First terms", "Get 10 questions fully right", 10.0, 40.0, |x| x.stat("full")),
    a("Questions", "q100", "Century", "Get 100 questions fully right", 100.0, 150.0, |x| x.stat("full")),
    a("Questions", "q500", "Towards infinity", "Get 500 questions fully right", 500.0, 500.0, |x| x.stat("full")),
    a("Learning", "ln1", "First principles", "Learn a topic from its walkthrough", 1.0, 30.0, |x| x.stat("learnt")),
    a("Learning", "ln10", "Show that", "Learn 10 topics", 10.0, 100.0, |x| x.stat("learnt")),
    a("Learning", "ln50", "Library of Alexandria", "Learn 50 topics", 50.0, 300.0, |x| x.stat("learnt")),
    a("Learning", "lnc", "Chapter and verse", "Learn every topic in a chapter", 1.0, 80.0, crate::lessons::chapters_learned),
    a("Questions", "wk25", "Show your working", "Write or draw working on 25 questions", 25.0, 100.0, |x| x.stat("wk")),
    a("Questions", "perf5", "Clean sheet", "Finish 5 practice sets with every mark", 5.0, 120.0, |x| x.stat("perfect")),
    a("Combos", "c5", "On a roll", "Get 5 in a row fully right", 5.0, 40.0, |x| x.stat("bestCombo")),
    a("Combos", "c10", "Strictly increasing", "Get 10 in a row fully right", 10.0, 100.0, |x| x.stat("bestCombo")),
    a("Combos", "c25", "Continuous", "Get 25 in a row fully right", 25.0, 300.0, |x| x.stat("bestCombo")),
    a("Chapters", "ch1", "First approach", "Beat a level’s challenge", 1.0, 50.0, done),
    a("Chapters", "ch10", "Into double figures", "Beat 10 levels", 10.0, 200.0, done),
    a("Chapters", "ch25", "Past the midpoint", "Beat 25 levels", 25.0, 400.0, done),
    #[cfg(not(feature = "fm"))]
    a("Chapters", "ch45", "As close as it gets", "Beat all 45 levels", 45.0, 1000.0, done),
    #[cfg(feature = "fm")]
    a("Chapters", "ch45", "As close as it gets", "Beat every level of your course", 1.0, 1000.0, |x| yes(x.scope().iter().all(|c| x.stars(c.id) > 0.0))),
    a("Chapters", "s3", "Nothing dropped", "Get every mark in a level’s challenge", 1.0, 80.0, three),
    a("Chapters", "s30", "Constellation", "Get every mark in 10 levels’ challenges", 10.0, 300.0, three),
    #[cfg(feature = "fm")]
    a("Books", "bp1", "Cartesian product", "Beat every level of Core Pure Mathematics 1", 9.0, 300.0, |x| book(x, "cp1")),
    #[cfg(feature = "fm")]
    a("Books", "bp2", "Core strength", "Beat every level of Core Pure Mathematics 2", 8.0, 400.0, |x| book(x, "cp2")),
    #[cfg(feature = "fm")]
    a("Books", "bs1", "Optional extra", "Beat every level of an option module", 1.0, 300.0, |x| modules(x)),
    #[cfg(feature = "fm")]
    a("Books", "bs2", "Both options", "Beat every level of two option modules", 2.0, 400.0, |x| modules(x)),
    #[cfg(not(feature = "fm"))]
    a("Books", "bp1", "Pure, Year 1", "Beat every level of Pure Mathematics Year 1", 14.0, 300.0, |x| book(x, "p1")),
    #[cfg(not(feature = "fm"))]
    a("Books", "bs1", "Applied, Year 1", "Beat every level of Statistics and Mechanics Year 1", 11.0, 300.0, |x| book(x, "s1")),
    #[cfg(not(feature = "fm"))]
    a("Books", "bp2", "Pure, Year 2", "Beat every level of Pure Mathematics Year 2", 12.0, 400.0, |x| book(x, "p2")),
    #[cfg(not(feature = "fm"))]
    a("Books", "bs2", "Applied, Year 2", "Beat every level of Statistics and Mechanics Year 2", 8.0, 400.0, |x| book(x, "s2")),
    a("Completed", "cp1", "Limit reached", "Complete a level: full mastery, all three stars", 1.0, 80.0, whole),
    a("Completed", "cp5", "Decidable", "Complete 5 levels", 5.0, 200.0, whole),
    a("Completed", "cp20", "Convergent series", "Complete 20 levels", 20.0, 500.0, whole),
    #[cfg(not(feature = "fm"))]
    a("Completed", "cp45", "Q.E.D.", "Complete all 45 levels", 45.0, 1500.0, whole),
    #[cfg(feature = "fm")]
    a("Completed", "cp45", "Q.E.D.", "Complete every level of your course", 1.0, 1500.0, |x| yes(x.scope().iter().all(|c| x.full(c.id)))),
    a("Friends", "fr1", "Common factor", "Add a friend", 1.0, 50.0, |x| x.stat("friends")),
    a("Friends", "kind5", "Positive feedback", "Send 5 boosts or cheers", 5.0, 80.0, |x| x.stat("kind")),
    a("Friends", "duo1", "Simultaneous equations", "Finish a friend quest", 1.0, 120.0, |x| x.stat("duo")),
    a("Friends", "pty1", "Union of sets", "Finish a party quest", 1.0, 150.0, |x| x.stat("party")),
    a("Habit", "d3", "Three points make a line", "Study 3 days in a row", 3.0, 50.0, |x| x.streak()),
    a("Habit", "d7", "Period of seven", "Study 7 days in a row", 7.0, 150.0, |x| x.streak()),
    a("Habit", "d30", "Periodic function", "Study 30 days in a row", 30.0, 600.0, |x| x.streak()),
    a("Habit", "day3", "Full set", "Finish all three daily quests", 1.0, 50.0, |x| x.stat("days3")),
    a("Habit", "qst30", "Quest after quest", "Finish 30 daily quests", 30.0, 250.0, |x| x.stat("quests")),
    a("Mocks", "m1", "You may begin", "Finish and mark a mock", 1.0, 100.0, |x| x.stat("mocks")),
    a("Mocks", "m10", "Regular sitting", "Finish and mark 10 mocks", 10.0, 300.0, |x| x.stat("mocks")),
    a("Mocks", "strict", "No pause button", "Finish a mock under strict conditions", 1.0, 120.0, |x| x.stat("strict")),
    a("Mocks", "gA", "Top of the curve", "Get grade A or A* on a full Edexcel-length paper", 1.0, 300.0, |x| x.stat("gradeA")),
    a("Mocks", "hard", "Steep gradient", "Get grade B or better on a harder full paper", 1.0, 300.0, |x| x.stat("hardB")),
    a("Modes", "sp10", "Quick thinking", "Get 10 right in one Sprint", 10.0, 100.0, |x| best(x, "sprint")),
    a("Modes", "ga10", "Last one standing", "Clear 10 questions in one Gauntlet", 10.0, 150.0, |x| best(x, "gauntlet")),
    a("Minigames", "ar1", "Press start", "Finish a minigame", 1.0, 30.0, |x| x.stat("arc")),
    a("Minigames", "ar25", "Extra credit", "Finish 25 minigames", 25.0, 150.0, |x| x.stat("arc")),
    a("Minigames", "ar7", "Full rotation", "Score in every minigame", crate::arcade::GAMES.len() as f64, 150.0, crate::arcade::played),
    a("Minigames", "arh", "High score", "Score 900 or more in a minigame", 900.0, 150.0, crate::arcade::sharp),
    a("Modes", "cl", "All clear", "Get every mark in an Error clinic", 1.0, 100.0, |x| x.stat("clinic")),
    a("Ranks", "l5", "Integer", "Reach level 5", 5.0, 50.0, level_of),
    a("Ranks", "l10", "Rational", "Reach level 10", 10.0, 100.0, level_of),
    a("Ranks", "l18", "Real", "Reach level 18", 18.0, 200.0, level_of),
    a("Ranks", "l28", "Complex", "Reach level 28", 28.0, 400.0, level_of),
    // ---- added in FINALE.
    a("Questions", "q1", "Something from nothing", "Get a question fully right", 1.0, 10.0, |x| x.stat("full")),
    a("Questions", "q50", "Half-century", "Get 50 questions fully right", 50.0, 80.0, |x| x.stat("full")),
    a("Questions", "q250", "Quarter turn", "Get 250 questions fully right", 250.0, 250.0, |x| x.stat("full")),
    a("Questions", "q1000", "Ten cubed", "Get 1000 questions fully right", 1000.0, 800.0, |x| x.stat("full")),
    a("Questions", "q2500", "Countably many", "Get 2500 questions fully right", 2500.0, 1500.0, |x| x.stat("full")),
    a("Questions", "wk1", "Method mark", "Show working on a question", 1.0, 15.0, |x| x.stat("wk")),
    a("Questions", "wk100", "Rough paper", "Show working on 100 questions", 100.0, 200.0, |x| x.stat("wk")),
    a("Questions", "wk500", "Out of rough paper", "Show working on 500 questions", 500.0, 600.0, |x| x.stat("wk")),
    a("Questions", "perf1", "No remainder", "Finish a practice set with every mark", 1.0, 40.0, |x| x.stat("perfect")),
    a("Questions", "perf25", "Spotless", "Finish 25 practice sets with every mark", 25.0, 400.0, |x| x.stat("perfect")),
    a("Questions", "set10", "Set theory", "Finish 10 practice sets", 10.0, 60.0, |x| x.stat("sets")),
    a("Questions", "set50", "Power set", "Finish 50 practice sets", 50.0, 250.0, |x| x.stat("sets")),
    a("Questions", "set200", "Universal set", "Finish 200 practice sets", 200.0, 800.0, |x| x.stat("sets")),
    a("Questions", "allr", "All-rounder", "Earn marks on 20 questions in every strand you study", 1.0, 150.0, |x| yes(strands(x).iter().all(|s| x.stat(s) >= 20.0))),
    a("Questions", "allr2", "Renaissance mind", "Earn marks on 100 questions in every strand you study", 1.0, 500.0, |x| yes(strands(x).iter().all(|s| x.stat(s) >= 100.0))),
    a("Questions", "typ100", "Variety", "Try 100 different types of question", 100.0, 200.0, |x| x.s.get("types").members().len() as f64),
    a("Questions", "typ200", "Seen it all before", "Try 200 different types of question", 200.0, 500.0, |x| x.s.get("types").members().len() as f64),
    a("Learning", "ln25", "Bookworm", "Learn 25 topics", 25.0, 180.0, |x| x.stat("learnt")),
    a("Learning", "ln100", "Walking textbook", "Learn 100 topics", 100.0, 500.0, |x| x.stat("learnt")),
    a("Learning", "lnc5", "Five chapters down", "Learn every topic in 5 chapters", 5.0, 250.0, crate::lessons::chapters_learned),
    a("Learning", "lnc20", "Cover to cover", "Learn every topic in 20 chapters", 20.0, 700.0, crate::lessons::chapters_learned),
    a("Combos", "c3", "Arithmetic progression", "Get 3 in a row fully right", 3.0, 20.0, |x| x.stat("bestCombo")),
    a("Combos", "c15", "Geometric progression", "Get 15 in a row fully right", 15.0, 150.0, |x| x.stat("bestCombo")),
    a("Combos", "c50", "Exponential growth", "Get 50 in a row fully right", 50.0, 800.0, |x| x.stat("bestCombo")),
    a("Combos", "c100", "Diverges to infinity", "Get 100 in a row fully right", 100.0, 2000.0, |x| x.stat("bestCombo")),
    a("Chapters", "ch5", "Finding the root", "Beat 5 levels", 5.0, 120.0, done),
    a("Chapters", "ch15", "Gaining height", "Beat 15 levels", 15.0, 250.0, done),
    a("Chapters", "ch20", "Point of inflection", "Beat 20 levels", 20.0, 300.0, done),
    a("Chapters", "s33", "Hat trick", "Get every mark in 3 levels’ challenges", 3.0, 120.0, three),
    a("Chapters", "s320", "Galaxy", "Get every mark in 20 levels’ challenges", 20.0, 700.0, three),
    a("Completed", "cp3", "Three complete", "Complete 3 levels", 3.0, 140.0, whole),
    a("Completed", "cp10", "Partial sums", "Complete 10 levels", 10.0, 300.0, whole),
    a("Friends", "fr3", "Coplanar", "Have 3 friends", 3.0, 80.0, |x| x.stat("friends")),
    a("Friends", "fr10", "Finite group", "Have 10 friends", 10.0, 200.0, |x| x.stat("friends")),
    a("Friends", "kind25", "Transitive", "Send 25 boosts or cheers", 25.0, 200.0, |x| x.stat("kind")),
    a("Friends", "duo5", "Common solution", "Finish 5 friend quests", 5.0, 250.0, |x| x.stat("duo")),
    a("Friends", "duo20", "In proportion", "Finish 20 friend quests", 20.0, 600.0, |x| x.stat("duo")),
    a("Friends", "pty5", "Closed under addition", "Finish 5 party quests", 5.0, 300.0, |x| x.stat("party")),
    a("Habit", "d2", "Two in a row", "Study 2 days in a row", 2.0, 20.0, |x| x.streak()),
    a("Habit", "d14", "A fortnight", "Study 14 days in a row", 14.0, 300.0, |x| x.streak()),
    a("Habit", "d60", "Harmonic motion", "Study 60 days in a row", 60.0, 1000.0, |x| x.streak()),
    a("Habit", "d100", "Uniformly continuous", "Study 100 days in a row", 100.0, 1800.0, |x| x.streak()),
    a("Habit", "days10", "Ten sessions", "Study on 10 different days", 10.0, 60.0, days),
    a("Habit", "days50", "Fifty sessions", "Study on 50 different days", 50.0, 300.0, days),
    a("Habit", "days150", "A school year", "Study on 150 different days", 150.0, 900.0, days),
    a("Habit", "big500", "Big day", "Earn 500 XP in one day", 500.0, 80.0, big_day),
    a("Habit", "big2000", "Enormous day", "Earn 2000 XP in one day", 2000.0, 300.0, big_day),
    a("Habit", "day310", "Clockwork", "Finish all three daily quests on 10 days", 10.0, 250.0, |x| x.stat("days3")),
    a("Habit", "day350", "Atomic clock", "Finish all three daily quests on 50 days", 50.0, 900.0, |x| x.stat("days3")),
    a("Habit", "qst100", "Quest log", "Finish 100 daily quests", 100.0, 500.0, |x| x.stat("quests")),
    a("Mocks", "m3", "Hall ready", "Finish and mark 3 mocks", 3.0, 150.0, |x| x.stat("mocks")),
    a("Mocks", "m25", "Seasoned", "Finish and mark 25 mocks", 25.0, 600.0, |x| x.stat("mocks")),
    a("Mocks", "m50", "Exam board", "Finish and mark 50 mocks", 50.0, 1200.0, |x| x.stat("mocks")),
    a("Mocks", "strict5", "Under pressure", "Finish 5 mocks under strict conditions", 5.0, 300.0, |x| x.stat("strict")),
    a("Mocks", "gA5", "No outliers", "Get grade A or A* on 5 full papers", 5.0, 600.0, |x| x.stat("gradeA")),
    a("Mocks", "hard5", "Steeper still", "Get grade B or better on 5 harder full papers", 5.0, 600.0, |x| x.stat("hardB")),
    a("Past papers", "pp1", "The real thing", "Finish an official past paper", 1.0, 120.0, |x| x.stat("papers")),
    a("Past papers", "pp3", "One whole series", "Finish 3 different past papers", 3.0, 250.0, |x| x.stat("papers")),
    a("Past papers", "pp10", "Back catalogue", "Finish 10 different past papers", 10.0, 700.0, |x| x.stat("papers")),
    a("Past papers", "pp20", "Archivist", "Finish 20 different past papers", 20.0, 1500.0, |x| x.stat("papers")),
    a("Past papers", "ppA", "For real this time", "Get grade A or A* on a past paper", 1.0, 400.0, |x| x.stat("ppA")),
    a("Past papers", "ppA5", "Nothing left to prove", "Get grade A or A* on 5 past papers", 5.0, 900.0, |x| x.stat("ppA")),
    a("Modes", "sp5", "Off the blocks", "Get 5 right in one Sprint", 5.0, 40.0, |x| best(x, "sprint")),
    a("Modes", "sp15", "Terminal velocity", "Get 15 right in one Sprint", 15.0, 200.0, |x| best(x, "sprint")),
    a("Modes", "sp20", "Faster than light", "Get 20 right in one Sprint", 20.0, 400.0, |x| best(x, "sprint")),
    a("Modes", "ga5", "Still standing", "Clear 5 questions in one Gauntlet", 5.0, 60.0, |x| best(x, "gauntlet")),
    a("Modes", "ga20", "Immovable object", "Clear 20 questions in one Gauntlet", 20.0, 400.0, |x| best(x, "gauntlet")),
    a("Modes", "ga30", "Unstoppable force", "Clear 30 questions in one Gauntlet", 30.0, 800.0, |x| best(x, "gauntlet")),
    a("Modes", "cl5", "Error bars", "Get every mark in 5 Error clinics", 5.0, 250.0, |x| x.stat("clinic")),
    a("Mocks", "baby", "Nap time", "Finish a mock in Baby mode", 1.0, 20.0, |x| x.stat("babyM")),
    a("Death mode", "dm0", "Sign the waiver", "Begin a mock in Death mode", 1.0, 20.0, |x| x.stat("deathGo")),
    a("Death mode", "dmm", "Last will and testament", "Finish a mock in Death mode", 1.0, 100.0, |x| x.stat("deathM")),
    a("Death mode", "dm1", "Survivor", "Get 25% on a mock in Death mode", 25.0, 300.0, |x| best(x, "death")),
    a("Death mode", "dmh", "Cheated death", "Get 50% on a mock in Death mode", 50.0, 600.0, |x| best(x, "death")),
    a("Death mode", "dm5", "Hard to kill", "Get 75% on a mock in Death mode", 75.0, 1000.0, |x| best(x, "death")),
    a("Death mode", "dm10", "Immortal", "Get 90% on a mock in Death mode", 90.0, 1500.0, |x| best(x, "death")),
    a("Death mode", "dm3", "Three funerals", "Finish 3 mocks in Death mode", 3.0, 400.0, |x| x.stat("deathM")),
    a("Hades", "hd0", "Abandon all hope", "Begin a mock in Hades Mode", 1.0, 66.0, |x| x.stat("hadesGo")),
    a("Hades", "hdm", "The underworld’s exam hall", "Finish a mock in Hades Mode", 1.0, 200.0, |x| x.stat("hadesM")),
    a("Hades", "hd1", "First circle", "Get a ninth of the marks on a mock in Hades Mode", 1.0, 200.0, |x| best(x, "hades")),
    a("Hades", "hd3", "Third circle", "Get a third of the marks on a mock in Hades Mode", 3.0, 500.0, |x| best(x, "hades")),
    a("Hades", "hdh", "Orpheus", "Get half the marks on a mock in Hades Mode", 1.0, 800.0, |x| x.stat("hadesH")),
    a("Hades", "hd6", "Sixth circle", "Get two thirds of the marks on a mock in Hades Mode", 6.0, 1200.0, |x| best(x, "hades")),
    a("Hades", "hd9", "Out the other side", "Get every mark on a mock in Hades Mode", 9.0, 3000.0, |x| best(x, "hades")),
    a("Minigames", "ar100", "Coin-operated", "Finish 100 minigames", 100.0, 400.0, |x| x.stat("arc")),
    a("Minigames", "ar250", "Arcade regular", "Finish 250 minigames", 250.0, 800.0, |x| x.stat("arc")),
    a("Minigames", "arx", "Perfect game", "Score 1000 in a minigame", 1000.0, 250.0, crate::arcade::sharp),
    a("Minigames", "ar5h", "Five high scores", "Score 900 or more in 5 different minigames", 5.0, 400.0, crate::arcade::sharps),
    a("Minigames", "arall", "Clean sweep", "Score 900 or more in every minigame", crate::arcade::GAMES.len() as f64, 1500.0, crate::arcade::sharps),
    a("Minigames", "arsum", "Ten thousand", "Best scores that add up to 10 000", 10000.0, 500.0, crate::arcade::total),
    a("Tools", "tp1", "Sketch it", "Plot something on the graph", 1.0, 15.0, |x| x.stat("plot")),
    a("Tools", "tp50", "Draughtsman", "Plot 50 things on the graph", 50.0, 120.0, |x| x.stat("plot")),
    a("Tools", "tc100", "Button masher", "Work out 100 things on the calculator", 100.0, 100.0, |x| x.stat("calc")),
    a("Tools", "ts1", "Compass and straightedge", "Draw a shape in the notepad", 1.0, 20.0, |x| x.stat("shape")),
    a("Tools", "ts25", "Euclid’s apprentice", "Draw 25 shapes in the notepad", 25.0, 150.0, |x| x.stat("shape")),
    a("Tools", "tsk", "Know your angles", "Draw 12 different kinds of shape", 12.0, 150.0, |x| x.stat("shapes")),
    a("Tools", "tl10", "Clearly labelled", "Label 10 shapes", 10.0, 80.0, |x| x.stat("label")),
    a("Tools", "ty10", "Greek to me", "Type 10 different symbols", 10.0, 40.0, |x| x.stat("symbols")),
    a("Tools", "ty50", "Notation station", "Type 50 different symbols", 50.0, 250.0, |x| x.stat("symbols")),
    a("Tools", "tn1", "Dear diary", "Make a page in the notepad", 1.0, 10.0, |x| x.s.get("notes").arr().len() as f64),
    a("Tools", "tn10", "Lab book", "Keep 10 pages in the notepad", 10.0, 80.0, |x| x.s.get("notes").arr().len() as f64),
    a("Style", "st3", "Changing rooms", "Wear 3 themes", 3.0, 20.0, |x| x.stat("themes")),
    a("Style", "st10", "Interior designer", "Wear 10 themes", 10.0, 100.0, |x| x.stat("themes")),
    a("Style", "stb", "New scenery", "Try 5 backgrounds", 5.0, 40.0, |x| x.stat("bgs")),
    a("Style", "stc", "Point taken", "Try 5 mouse pointers", 5.0, 40.0, |x| x.stat("pointers")),
    a("Style", "stp", "Portrait gallery", "Wear 5 pictures", 5.0, 40.0, |x| x.stat("faces")),
    a("Style", "stm", "Self-portrait", "Make your own picture", 1.0, 30.0, |x| x.stat("ownface")),
    a("Style", "stn", "Lights out", "Turn on night mode", 1.0, 20.0, |x| x.stat("night")),
    a("Ranks", "l3", "Counting up", "Reach level 3", 3.0, 25.0, level_of),
    a("Ranks", "l14", "Between two rationals", "Reach level 14", 14.0, 150.0, level_of),
    a("Ranks", "l23", "Dense in the reals", "Reach level 23", 23.0, 300.0, level_of),
    a("Ranks", "l35", "Algebraically closed", "Reach level 35", 35.0, 600.0, level_of),
    a("Ranks", "l50", "Transcendental", "Reach level 50", 50.0, 1200.0, level_of),
    a("Ranks", "x10k", "Order of magnitude", "Earn 10 000 XP in all", 10000.0, 200.0, |x| x.s.get("xp").n()),
    a("Ranks", "x100k", "Another order of magnitude", "Earn 100 000 XP in all", 100000.0, 1000.0, |x| x.s.get("xp").n()),
    a("Ranks", "ac25", "Collector", "Earn 25 achievements", 25.0, 100.0, |x| x.s.get("ach").members().len() as f64),
    a("Ranks", "ac75", "Hoarder", "Earn 75 achievements", 75.0, 400.0, |x| x.s.get("ach").members().len() as f64),
    a("Ranks", "ac120", "Museum curator", "Earn 120 achievements", 120.0, 1000.0, |x| x.s.get("ach").members().len() as f64),
    hidden(a("Secret", "owl", "Nocturnal", "Answer a question between midnight and 4 am", 1.0, 40.0, |x| x.stat("owl"))),
    hidden(a("Secret", "lark", "Up with the lark", "Answer a question between 5 and 7 am", 1.0, 40.0, |x| x.stat("lark"))),
    hidden(a("Secret", "piday", "Irrationally happy", "Answer a question on 14 March", 1.0, 314.0, |x| x.stat("piday"))),
    hidden(a("Secret", "fools", "Proof by joke", "Answer a question on 1 April", 1.0, 41.0, |x| x.stat("fools"))),
    hidden(a("Secret", "xmas", "Axiom of choice", "Answer a question on 25 December", 1.0, 125.0, |x| x.stat("xmas"))),
    hidden(a("Secret", "ween", "Something in the dark", "Begin a mock in Hades Mode on 31 October", 1.0, 131.0, |x| x.stat("ween"))),
    hidden(a("Secret", "code", "Up, up, down, down", "Type a very old code", 1.0, 30.0, |x| x.stat("code"))),
    hidden(a("Secret", "cat", "Schrödinger’s", "Wear the cat picture at night", 1.0, 30.0, |x| x.stat("catnight"))),
    hidden(a("Secret", "e", "Two point seven one eight", "Earn 2718 XP in all", 2718.0, 27.0, |x| x.s.get("xp").n())),
    hidden(a("Secret", "zero", "Zero is a number", "Score nothing at all on a mock in Hades Mode", 1.0, 66.0, |x| x.stat("hades0"))),
    hidden(a("Secret", "ltv", "At the last second", "Hand in a strict paper with under a minute left", 1.0, 100.0, |x| x.stat("last"))),
    hidden(a("Secret", "x42", "The answer", "Answer a question with 42", 1.0, 42.0, |x| x.stat("a42"))),
    hidden(a("Secret", "fn", "A function of your own", "Put your own function in the background", 1.0, 30.0, |x| x.stat("curve"))),
    hidden(a("Secret", "foc", "Local maximum", "Finish a practice set in focus mode", 1.0, 40.0, |x| x.stat("focus"))),
];

// ---------------------------------------------------------------- themes that do not come from a chapter: id, name, what unlocks it
pub const MORE_THEMES: [(&str, &str, &str); 17] = [("ocean", "Deep ocean", ""), ("forest", "Forest", ""), ("rose", "Rose", ""), ("sand", "Sand", ""), ("graphite", "Graphite", ""), ("lavender", "Lavender", ""), ("coffee", "Coffee", ""), ("ice", "Ice", "d7"), ("mint", "Mint", "ln10"), ("sunset", "Sunset", "c10"), ("sakura", "Sakura", "days10"), ("synthwave", "Synthwave", "ar25"), ("terminal", "Terminal", "tp50"), ("volcano", "Volcano", "ga10"), ("royal", "Royal", "gA"), ("gold", "Gold leaf", "q500"), ("hades", "The underworld", "hd3")];

// ---------------------------------------------------------------- backgrounds: id, name, what unlocks it
pub const BGS: [(&str, &str, &str); 10] = [("curves", "Asymptotes", ""), ("symbols", "Symbols", ""), ("field", "Vector field", ""), ("waves", "Circle and waves", ""), ("custom", "Your own function", ""), ("plain", "Graph paper", ""), ("bell", "Normal curve", "m1"), ("spiro", "Spirograph", "s3"), ("primes", "Prime spiral", "ch10"), ("off", "None", "")];
/// What an achievement unlocks, in words.
fn gift(id: &str) -> Option<String> { let v: Vec<String> = BGS.iter().filter(|b| b.2 == id).map(|b| format!("the {} background", b.1)).chain(PFPS.iter().filter(|p| p.2 == id).map(|p| format!("the {} picture", p.1))).chain(MORE_THEMES.iter().filter(|p| p.2 == id).map(|p| format!("the {} theme", p.1))).collect(); if v.is_empty() { None } else { Some(list(&v)) } }

// ---------------------------------------------------------------- profile pictures: id, name, what unlocks it. ui/me.js draws them
pub const PFPS: [(&str, &str, &str); 52] = [("limit", "Limit", ""), ("pi", "Slice of pi", ""), ("root", "Square root", ""), ("sigma", "Sum", ""), ("orbit", "Orbit", ""), ("wave", "Sine wave", ""), ("tri", "Right angle", ""), ("cube", "Cube", ""), ("owl", "Night owl", ""), ("robot", "Calculator", ""),
    ("bell", "Bell curve", "m1"), ("venn", "Venn", "ch1"), ("rose", "Rose", "c10"), ("golden", "Golden spiral", "ch10"), ("star", "Star polygon", "s3"), ("flame", "On fire", "d7"), ("mobius", "Möbius strip", "c25"), ("gauss", "Gauss", "q100"), ("crown", "Crown", "gA"), ("infinity", "Infinity", "ch45"), ("turing", "Turing machine", "cp5"), ("duo", "Intersection", "duo1"),
    ("cat", "Schrödinger’s cat", ""), ("ghost", "Imaginary friend", ""), ("rocket", "Lift-off", ""), ("planet", "Ringed planet", ""), ("dice", "Fair die", ""), ("frog", "Frog", ""), ("penguin", "Penguin", ""), ("cactus", "Cactus", ""), ("mug", "Study fuel", ""), ("moon", "Crescent", ""), ("heart", "Cardioid", ""), ("torus", "Doughnut", ""), ("compass", "Compasses", ""), ("axes", "Parabola", ""), ("fox", "Fox", ""),
    ("alien", "Unknown x", "ar25"), ("knight", "Knight", "ga10"), ("hourglass", "Hourglass", "strict"), ("bolt", "Quick thinking", "sp10"), ("snow", "Koch snowflake", "d14"), ("sierpinski", "Sierpinski", "ln50"), ("butterfly", "Butterfly curve", "c15"), ("eye", "Inner eye", "wk100"), ("book", "The Elements", "lnc"), ("trophy", "Trophy", "pp3"), ("tesseract", "Tesseract", "ch20"), ("dragon", "Dragon", "c50"), ("reaper", "Reaper", "dm3"), ("skull", "Skull", "hd1"), ("cerberus", "Cerberus", "hd9")];
/// Numbers a made picture can have: gradient, size and turn of the symbol, its typeface, thickness of the pattern and frame.
const MADE: [(&str, f64, f64, f64); 7] = [("g", 0.0, 3.0, 0.0), ("z", 40.0, 180.0, 100.0), ("r", -180.0, 180.0, 0.0), ("t", 0.0, 3.0, 0.0), ("w", 1.0, 9.0, 3.0), ("f", 0.0, 5.0, 0.0), ("d", 10.0, 100.0, 100.0)];
/// The student's own mouse pointer. Nothing, or "off", is the ordinary one.
pub fn pointer(v: &J) -> Result<J, String> {
    let k = v.get("k").s(); if v.is_null() || k.is_empty() || k == "off" { return Ok(J::Null); } let bad = || Err("That pointer could not be used.".to_string()); if !["arrow", "vector", "ring", "cross", "pencil", "star", "hand", "own", "pixel", "tri", "wand", "sword", "brush", "rocket", "heart", "bolt", "paw", "ghost", "gem", "flame", "snow", "compass", "saucer", "skull"].contains(&k) || !colour(v.get("c").s()) || !colour(v.get("o").s()) { return bad(); }
    let s: String = v.get("s").s().chars().filter(|c| !c.is_control()).take(2).collect(); let t = v.get("t").s(); if !["", "dots", "line", "maths", "sparks", "rings", "rainbow", "embers"].contains(&t) { return bad(); } Ok(obj! { "k" => k, "c" => v.get("c").s(), "o" => v.get("o").s(), "z" => v.get("z").n().clamp(16.0, 64.0).round(), "t" => t, "s" => if s.trim().is_empty() { "π".to_string() } else { s } })
}
fn colour(s: &str) -> bool { s.len() == 7 && s.starts_with('#') && s[1..].bytes().all(|b| b.is_ascii_hexdigit()) }
/// Check a chosen, made or uploaded picture, and keep only the parts that belong in one.
fn portrait(a: &App, v: &J) -> Result<J, String> { if v.get("k").s() == "set" && !a.pfp_open(v.get("id").s()) { return Err("That picture is still locked.".into()); } picture(v) }
/// The same check without asking whether it has been unlocked here, for a picture that was put on in the other app.
pub(crate) fn picture(v: &J) -> Result<J, String> {
    let bad = || Err("That picture could not be used.".to_string()); let c = |k: &str| v.get(k).s().to_string();
    match v.get("k").s() {
        "set" => { let id = v.get("id").s(); if !PFPS.iter().any(|p| p.0 == id) { return bad(); } Ok(obj! { "k" => "set", "id" => id }) }
        "made" => {
            let s = c("s"); let n = s.chars().count(); if n == 0 || n > 3 || s.chars().any(char::is_control) || !["a", "b", "c"].iter().all(|k| colour(&c(k))) || !(0.0..=15.0).contains(&v.get("p").n()) { return bad(); } let mut o = obj! { "k" => "made", "s" => s, "a" => c("a"), "b" => c("b"), "c" => c("c"), "p" => v.get("p").n().floor() };
            // what the maker of 1.5.0 added. Each is left out when it is at its usual setting
            for k in ["a2", "o", "fc"] { let x = c(k); if !x.is_empty() { if !colour(&x) { return bad(); } o.set(k, x); } } for (k, lo, hi, usual) in MADE { let Some(x) = v.get(k).num() else { continue }; if !(lo..=hi).contains(&x) { return bad(); } let x = x.round(); if x != usual { o.set(k, x); } } Ok(o)
        }
        "pic" => { let d = v.get("d").s(); let Some(b) = ["data:image/webp;base64,", "data:image/jpeg;base64,", "data:image/png;base64,"].iter().find_map(|p| d.strip_prefix(p)) else { return bad() }; if d.len() > 120_000 || b.len() < 40 || !b.bytes().all(|b| b.is_ascii_alphanumeric() || b"+/=".contains(&b)) { return bad(); } Ok(obj! { "k" => "pic", "d" => d }) }
        "" => Ok(J::Null), _ => bad(),
    }
}

// ---------------------------------------------------------------- daily quests: what is counted, how many, wording
type Quest = (&'static str, f64, String);
const QUEST_XP: f64 = 40.0;

impl App {
    pub fn stat(&self, k: &str) -> f64 { self.s.get("stat").get(k).n() }
    /// Add to a running total, and to today's count for the quests.
    pub fn count(&mut self, k: &str, n: f64) { let v = self.stat(k); self.s.entry("stat").set(k, v + n); let d = self.day().entry("k"); let v = d.get(k).n(); d.set(k, v + n); self.count_week(k, n); self.dirty = true; }
    pub fn peak(&mut self, k: &str, n: f64) { if n > self.stat(k) { self.s.entry("stat").set(k, n); } let d = self.day().entry("k"); if n > d.get(k).n() { d.set(k, n); } self.dirty = true; }
    /// Today's counts, started afresh each day.
    pub fn day(&mut self) -> &mut J { let t = today() as f64; if self.s.get("day").get("d").n() != t { let q: Vec<J> = self.quests().into_iter().map(|(k, n, x)| obj! { "k" => k, "n" => n, "x" => x }).collect(); self.s.set("day", obj! { "d" => t, "q" => q, "k" => J::Obj(vec![]), "done" => J::Arr(vec![]) }); } self.s.entry("day") }
    /// The combo once the question on screen is banked. A hint neither breaks nor adds to it.
    pub fn combo_after(&self, full: bool, hint: bool) -> f64 { let c = self.stat("combo"); if !full { 0.0 } else if hint { c } else { c + 1.0 } }
    /// Three quests, the same all day, matched to the course being studied.
    fn quests(&self) -> Vec<Quest> {
        let mut r = Rng::new(today() as u32 * 7919 + 17); let open = |s: &str| self.scope().iter().any(|c| c.s == s && self.status(c) != "locked");
        let mut v: Vec<Quest> = vec![]; let n = r.pick(&[5.0, 6.0, 8.0]); v.push(("full", n, format!("Get {n} questions fully right")));
        let mut more: Vec<Quest> = vec![]; let n = r.pick(&[120.0, 160.0, 200.0]); more.push(("xp", n, format!("Earn {n} XP"))); let n = r.pick(&[3.0, 4.0, 5.0]); more.push(("bestCombo", n, format!("Reach a combo of {n}"))); more.push(("sets", 2.0, "Finish 2 practice sets".into())); more.push(("wk", 3.0, "Show working on 3 questions".into())); if self.scope().iter().any(|c| self.learned_in(c) + 2 <= c.secs.len()) { more.push(("learnt", 2.0, "Learn 2 topics".into())); } more.push(("arc", 2.0, "Finish 2 minigames".into()));
        for (s, w) in STRANDS.iter().map(|(s, n)| (*s, n.to_lowercase())) { if open(s) { more.push((s, 4.0, format!("Earn marks on 4 {w} questions"))); } } v.extend(r.shuffle(more).into_iter().take(2)); v
    }
    pub fn quests_view(&mut self) -> J { let d = self.day(); J::Arr(d.get("q").arr().iter().map(|q| { let (has, n) = (d.get("k").get(q.get("k").s()).n(), q.get("n").n()); obj! { "text" => q.get("x").clone(), "at" => has.min(n), "of" => n, "done" => has >= n } }).collect()) }
    pub fn earned(&self, id: &str) -> bool { !self.s.get("ach").get(id).is_null() }
    pub fn pfp_open(&self, id: &str) -> bool { PFPS.iter().any(|p| p.0 == id && (p.2.is_empty() || self.earned(p.2))) }
    pub fn set_pfp(&mut self, v: &J) -> Result<(), String> { let p = portrait(self, v)?; if p.get("k").s() == "set" { let id = p.get("id").s().to_string(); self.tally("faces", &id); } else if p.get("k").s() == "made" { self.count("ownface", 1.0); } self.s.set("pfp", p); Ok(()) }
    pub fn pfps_view(&self) -> J { J::Arr(PFPS.iter().map(|p| obj! { "id" => p.0, "name" => p.1, "own" => self.pfp_open(p.0), "from" => ACHS.iter().find(|x| x.id == p.2).map_or(String::new(), |x| x.about.to_string()) }).collect()) }
    pub fn theme_open(&self, id: &str) -> bool { id == THEMES[0].0 || self.owned("theme").contains(&id) || MORE_THEMES.iter().any(|t| t.0 == id && (t.2.is_empty() || self.earned(t.2))) }
    /// Count different things: themes worn, symbols typed. The running total is how many there have been.
    pub fn tally(&mut self, k: &str, v: &str) { if v.is_empty() || v.len() > 40 { return; } let t = self.s.entry("tally").entry(k); if !t.get(v).is_null() || t.members().len() >= 400 { return; } t.set(v, 1.0); let n = t.members().len() as f64; self.s.entry("stat").set(k, n); self.dirty = true; }
    /// Something that happens on the screens alone: a graph plotted, a shape drawn, the time of day.
    pub fn did(&mut self, k: &str, v: &str) { match k { "plot" | "calc" | "shape" | "label" | "owl" | "lark" | "piday" | "fools" | "xmas" | "ween" | "code" | "catnight" => self.count(k, 1.0), "shapes" | "symbols" => self.tally(k, v), _ => {} } }
    pub fn bg_open(&self, id: &str) -> bool { BGS.iter().any(|b| b.0 == id && (b.2.is_empty() || self.earned(b.2))) }
    /// Give out whatever has just been earned. XP from one prize can earn the next, so repeat until quiet.
    pub fn prizes(&mut self, quiet: bool) -> usize {
        let mut n = 0;
        loop {
            let mut xp = self.finish_levels(quiet); if quiet { xp = 0.0; }
            if !quiet {
                let qs = self.day().get("q").arr().to_vec(); let mut fresh = 0; for (i, q) in qs.iter().enumerate() { let text = q.get("x").s(); let d = self.day(); if d.get("k").get(q.get("k").s()).n() >= q.get("n").n() && !d.get("done").arr().iter().any(|x| x.n() == i as f64) { d.entry("done").arr_mut().push(J::from(i)); fresh += 1; self.toasts.push(obj! { "kind" => "quest", "msg" => format!("Quest done: {text}"), "sub" => format!("+{QUEST_XP} XP") }); xp += QUEST_XP; } }
                for _ in 0..fresh { self.count("quests", 1.0); } if fresh > 0 && self.day().get("done").arr().len() == qs.len() { self.count("days3", 1.0); xp += 60.0; self.toasts.push(obj! { "kind" => "quest", "msg" => "All three quests done", "sub" => "+60 XP. New ones tomorrow." }); }
            }
            for x in ACHS { if !self.earned(x.id) && (x.at)(self) >= x.goal { self.s.entry("ach").set(x.id, crate::maths::now_ms()); n += 1; xp += x.xp; self.dirty = true; if !quiet { self.toasts.push(obj! { "kind" => "ach", "msg" => x.name, "sub" => format!("{}. +{} XP{}", x.about, x.xp, gift(x.id).map_or(String::new(), |g| format!(". You unlocked {g}"))) }); } } }
            if xp == 0.0 { return n; } if quiet { let v = self.s.get("xp").n(); self.s.set("xp", v + xp); } else { self.add_xp(xp); }
        }
    }
    pub fn ach_view(&self) -> J {
        let mut g: Vec<(&str, Vec<J>)> = vec![];
        for x in ACHS { let own = self.earned(x.id); let hide = x.secret && !own; let o = obj! { "id" => x.id, "name" => if hide { "?" } else { x.name }, "about" => if hide { "Secret. Keep exploring." } else { x.about }, "own" => own, "when" => self.s.get("ach").get(x.id).clone(), "at" => if hide { 0.0 } else { (x.at)(self).min(x.goal) }, "of" => x.goal, "xp" => x.xp, "gift" => if hide { String::new() } else { gift(x.id).unwrap_or_default() } }; match g.iter_mut().find(|e| e.0 == x.group) { Some(e) => e.1.push(o), None => g.push((x.group, vec![o])) } }
        obj! { "got" => ACHS.iter().filter(|x| self.earned(x.id)).count(), "n" => ACHS.len(), "groups" => g.into_iter().map(|(n, v)| obj! { "name" => n, "list" => v }).collect::<Vec<_>>() }
    }
    /// What the title screen shows.
    pub fn home_view(&mut self) -> J { let quests = self.quests_view(); let n = self.next_chapter(); let sc = self.scope(); let (l, t) = (level_of(self), self.s.get("xp").n()); let r = rank(l); let nr = RANKS.iter().find(|r| r.0 > l); obj! { "learnt" => sc.iter().map(|c| self.learned_in(c)).sum::<usize>(), "topics" => sc.iter().map(|c| c.secs.len()).sum::<usize>(), "next" => obj! { "id" => n.id, "name" => n.title(), "label" => n.label() }, "done" => sc.iter().filter(|c| self.stars(c.id) > 0.0).count(), "n" => sc.len(), "full" => sc.iter().filter(|c| self.full(c.id)).count(), "boost" => self.boosted(), "boostBy" => self.s.get("boost").get("by").s(), "quests" => quests, "ach" => ACHS.iter().filter(|x| self.earned(x.id)).count(), "achs" => ACHS.len(), "xp" => t, "rank" => r.2, "sym" => r.1, "nextRank" => nr.map(|r| format!("{} at level {}", r.2, r.0)) } }
}
#[cfg(test)]
pub fn check_goals() { let books: &[(&str, &str)] = if crate::edition::FM { &[("bp1", "cp1"), ("bp2", "cp2")] } else { &[("bp1", "p1"), ("bs1", "s1"), ("bp2", "p2"), ("bs2", "s2")] }; for (id, b) in books { assert_eq!(ACHS.iter().find(|x| x.id == *id).unwrap().goal, size(b)); } if !crate::edition::FM { for id in ["ch45", "cp45"] { assert_eq!(ACHS.iter().find(|x| x.id == id).unwrap().goal, CHAPTERS.len() as f64); } } for b in BGS.iter().chain(&PFPS).chain(&MORE_THEMES) { assert!(b.2.is_empty() || ACHS.iter().any(|x| x.id == b.2), "{}", b.0); } let ids: std::collections::HashSet<_> = ACHS.iter().map(|x| x.id).collect(); assert_eq!(ids.len(), ACHS.len()); }

