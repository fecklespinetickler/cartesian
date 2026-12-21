//! What builds up over weeks: the XP of each week, and the mistakes waiting in the Error clinic. Both apps run these.
use crate::api;
use crate::course::*;
use crate::json::J;
use crate::social::week;
use crate::state::App;

#[test]
fn a_new_week() {
    let mut a = App::new(J::Obj(vec![])); a.s.set("week", obj! { "w" => week() - 1.0, "xp" => 120.0, "full" => 3.0 }); a.add_xp(50.0); a.add_xp(10.0);
    let r = a.ranks_view(); let w = r.get("weeks"); assert_eq!(w.arr().len(), 12); assert_eq!((w.at(10).get("xp").n(), w.at(10).get("full").n(), w.at(10).get("ago").n()), (120.0, 3.0, 1.0)); assert_eq!((w.at(11).get("xp").n(), w.at(11).get("full").n()), (60.0, 0.0)); assert_eq!(r.get("bests").at(0).get("v").s(), "120 XP");
    a.ranks_view(); assert_eq!(a.s.get("weeks").arr().len(), 1, "a week is put away once"); let b = App::new(crate::store::unpack(&a.packed()).unwrap().s); assert_eq!(b.s.get("weeks"), a.s.get("weeks"));
    // a week with nothing in it is not kept, and only half a year is
    let mut a = App::new(J::Obj(vec![])); a.s.set("week", obj! { "w" => week() - 1.0 }); a.add_xp(5.0); assert!(a.s.get("weeks").arr().is_empty());
    a.s.set("weeks", (0..26).map(|i| obj! { "w" => week() - 40.0 + i as f64, "xp" => 1.0 }).collect::<Vec<_>>()); a.s.set("week", obj! { "w" => week() - 2.0, "xp" => 7.0 }); a.add_xp(5.0); let v = a.s.get("weeks").arr(); assert_eq!((v.len(), v[25].get("xp").n(), v[0].get("w").n()), (26, 7.0, week() - 39.0));
}
#[test]
fn the_clinic_keeps_to_the_course() {
    let mut a = App::new(J::Obj(vec![])); api::reply(&mut a, "baseSkip", &J::Null); let c = CHAPTERS.iter().find(|c| c.reward == ("mode", "clinic")).unwrap(); a.rec_mut(c.id).set("stars", 1.0);
    let kind = |a: &App, on: bool| CHAPTERS.iter().filter(|c| a.scope().iter().any(|s| s.id == c.id) == on).find_map(|c| types_in(c.id).first()).unwrap().0; a.s.set("course", "AS"); let (out, here) = (kind(&a, false), kind(&a, true));
    a.add_err(out); assert!(a.waiting().is_empty()); assert!(a.mode("clinic").is_err()); a.add_err(here); assert!(a.mode("clinic").is_ok()); assert_eq!(a.quiz.as_ref().unwrap().list.iter().map(|t| t.0).collect::<Vec<_>>(), [here]); assert_eq!(a.s.get("errs").arr().len(), 2, "it comes back with the course");
}
