//! Who may talk to the local server, and what happens to the save file.
use crate::json::J;
use crate::server::*;
use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;

fn folder(name: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("asymptote-test-{}-{name}", std::process::id())); let _ = fs::remove_dir_all(&d); fs::create_dir_all(&d).unwrap(); d }
/// One request on its own connection. Returns the whole reply.
fn send(s: &Server, req: String) -> String { let mut c = TcpStream::connect(("127.0.0.1", s.port)).unwrap(); c.write_all(req.as_bytes()).unwrap(); c.shutdown(std::net::Shutdown::Write).unwrap(); let mut o = vec![]; c.read_to_end(&mut o).unwrap(); String::from_utf8_lossy(&o).into() }
fn post(s: &Server, name: &str, token: &str, host: &str, body: &str) -> String { send(s, format!("POST /api/{name} HTTP/1.1\r\nHost: {host}\r\nX-Token: {token}\r\nContent-Length: {}\r\n\r\n{body}", body.len())) }

#[test]
fn access() {
    let d = folder("access"); let s = Server::start(0, "k-93af71".into(), d.clone(), None).unwrap(); let host = format!("127.0.0.1:{}", s.port); let code = |r: &str| r.split(' ').nth(1).unwrap_or("none").to_string();
    let ok = post(&s, "boot", "k-93af71", &host, "{}"); assert_eq!(code(&ok), "200"); assert!(ok.contains("\"shell\"") && ok.contains("nosniff") && ok.contains("Content-Security-Policy"));
    assert_eq!(code(&post(&s, "boot", "wrong", &host, "{}")), "403"); assert_eq!(code(&post(&s, "boot", "", &host, "{}")), "403"); assert_eq!(code(&post(&s, "boot", "k-93af71", "evil.example", "{}")), "403");
    let get = |p: &str| send(&s, format!("GET {p} HTTP/1.1\r\nHost: {host}\r\n\r\n")); assert_eq!(code(&get("/api/boot")), "403"); for p in FILES.iter().map(|f| f.0) { let r = get(p); assert_eq!(code(&r), "200", "{p}"); assert!(!r.contains("k-93af71"), "the key is never in a file"); } for p in ["/progress.json", "/../progress.json", "/%2e%2e/x", "/C:/Windows/win.ini", "/ost/0", "/ost/0?t=wrong", "/secrets.dat", "/signin", "/signin?state=&code=x"] { assert_eq!(code(&get(p)), "404", "{p}"); }
    // nonsense gets an error, never a crash
    for (n, b) in [("nope", "{}"), ("put", "{"), ("chapter", "{\"id\":\"zz\"}"), ("paper", "{\"id\":\"zz\"}"), ("cover", "{\"id\":\"zz\"}"), ("result", "{\"id\":\"zz\"}"), ("claim", "{\"id\":\"zz\",\"q\":9,\"p\":9}"), ("tick", "{}"), ("check", "{}"), ("quizNext", "{}"), ("baseline", "{}"), ("baseNext", "{}"), ("challengeEnd", "{}"), ("placed", "{}"), ("plot", "{}"), ("mode", "{\"k\":\"zz\"}"), ("set", "{\"k\":\"theme\",\"v\":\"aurora\"}"), ("create", "{\"kind\":\"pick\"}"), ("preview", "{\"tpl\":\"zz\"}"), ("sci", "{\"s\":\"1/(\"}"), ("dist", "{\"k\":\"bin\",\"v\":[\"1e9\",\"2\",\"x\"]}")] { let r = post(&s, n, "k-93af71", &host, b); assert_eq!(code(&r), "200", "{n}"); assert!(J::parse(r.split("\r\n\r\n").nth(1).unwrap()).is_ok(), "{n}"); }
    assert_eq!(code(&post(&s, "boot", "k-93af71", &host, "{}")), "200", "still answering after all that"); let _ = fs::remove_dir_all(d);
}
#[test]
fn saving() {
    let d = folder("saving"); let s = Server::start(0, "k".into(), d.clone(), None).unwrap(); let f = d.join("save.json"); let get = |d: &PathBuf| load(d).0.s; s.call("set", "{\"k\":\"look\",\"v\":\"dark\"}"); s.save(); s.call("set", "{\"k\":\"extra\",\"v\":true}"); s.save();
    assert_eq!(get(&d).get("look").s(), "dark"); assert!(get(&d).get("extra").b()); assert!(d.join("save.json.bak").exists() && !d.join("save.json.tmp").exists()); assert_eq!(s.call("backups", "").get("d").arr().len(), 1); let good = fs::read_to_string(&f).unwrap();
    // cut short, or changed by a single character: the copy before it is used, and the damaged one is kept
    for bad in [good[..good.len() / 2].to_string(), good.replace("\"extra\":true", "\"extra\":false"), String::new(), "\u{0}\u{0}\u{0}".into()] { fs::write(&f, &bad).unwrap(); let (x, note) = load(&d); assert_eq!(x.s.get("look").s(), "dark"); assert!(!x.s.get("extra").b() && !note.is_empty()); assert!(d.join("save-unreadable.json").exists()); }
    // both copies gone: today's backup. Power cut between the two renames: the new file is already complete.
    fs::write(d.join("save.json.bak"), "x").unwrap(); let (x, note) = load(&d); assert!(x.s.get("look").s() == "dark" && !note.is_empty()); fs::remove_file(&f).unwrap(); fs::write(d.join("save.json.tmp"), &good).unwrap(); assert!(get(&d).get("extra").b());
    // erasing keeps a copy that can be brought back
    let s = Server::start(0, "k".into(), d.clone(), None).unwrap(); assert!(s.call("boot", "").get("shell").get("extra").b()); s.call("reset", ""); s.save(); assert!(!get(&d).get("extra").b()); let b = s.call("backups", "").get("d").arr().iter().find(|b| b.get("before").b()).unwrap().get("id").s().to_string(); let r = s.call("restore", &format!("{{\"id\":\"{b}\"}}")); assert!(r.get("shell").get("extra").b()); s.save(); assert!(get(&d).get("extra").b()); assert!(s.call("restore", "{\"id\":\"..\\\\save.json\"}").get("d").is_null());
    // export and import
    let t = s.call("export", "").get("d").get("text").s().to_string(); s.call("reset", ""); let r = s.call("import", &obj! { "text" => t.as_str() }.text()); assert!(r.get("shell").get("extra").b() && r.get("error").is_null()); for bad in ["", "{}", "[1]", "{\"v\":9}", &t.replace("dark", "dusk")] { assert!(!s.call("import", &obj! { "text" => bad }.text()).get("error").is_null(), "{bad}"); } let _ = fs::remove_dir_all(d);
}
#[test]
fn saved_before_the_reply() {
    // every change is in the file by the time the call returns, and the copy before it is the previous change
    let d = folder("atonce"); let s = Server::start(0, "k".into(), d.clone(), None).unwrap(); let has = |f: &str, v: &str| fs::read_to_string(d.join(f)).unwrap().contains(&format!("\"look\":\"{v}\"")); let set = |v: &str| { s.call("set", &format!("{{\"k\":\"look\",\"v\":\"{v}\"}}")); };
    set("light"); assert!(has("save.json", "light")); set("dark"); assert!(has("save.json", "dark") && has("save.json.bak", "light")); set("system"); assert!(has("save.json", "system") && has("save.json.bak", "dark")); let _ = fs::remove_dir_all(&d);
}
#[cfg(not(feature = "fm"))]
#[test]
fn older_saves() {
    // Gauss starts afresh: an earlier save goes to the backups, its file is untouched, and it can be brought back
    let d = folder("older"); let f = d.join("progress.json"); let old = "{\"v\":1,\"course\":\"AS\",\"xp\":40,\"units\":{\"alg\":{\"stars\":1,\"m\":0.8}}}"; fs::write(&f, old).unwrap(); let s = Server::start(0, "k".into(), d.clone(), None).unwrap(); s.save(); assert!(d.join("progress-version1.json").exists()); assert_eq!(fs::read_to_string(&f).unwrap(), old); let r = s.call("course", "{}"); assert_eq!(r.get("d").get("done").n(), 0.0); assert!(!r.get("shell").get("ready").b()); assert_eq!(r.get("shell").get("course").s(), "AS"); assert_eq!(load(&d).0.s.get("v").n(), 4.0);
    let b = s.call("backups", ""); assert_eq!(b.get("d").arr().iter().filter(|b| b.get("id").s() == "before-gauss.json").count(), 1); let r = s.call("restore", "{\"id\":\"before-gauss.json\"}"); assert!(r.get("error").is_null()); let r = s.call("course", "{}"); assert_eq!(r.get("d").get("done").n(), 1.0); drop(s);
    let s = Server::start(0, "k".into(), d.clone(), None).unwrap(); assert_eq!(s.call("course", "{}").get("d").get("done").n(), 1.0, "only started afresh once"); let _ = fs::remove_dir_all(d);
}
#[test]
fn accounts() {
    let d = folder("accounts"); let s = Server::start(0, "k".into(), d.clone(), None).unwrap(); let look = |s: &Server| s.call("boot", "").get("shell").get("look").s().to_string();
    // each account has its own save, the guest keeps theirs, and a name cannot reach outside the folder
    s.call("set", "{\"k\":\"look\",\"v\":\"dark\"}"); s.call("profile", "{\"uid\":\"abc123\"}"); assert_eq!(look(&s), "system"); s.call("set", "{\"k\":\"look\",\"v\":\"light\"}"); assert!(d.join("accounts").join("abc123").join("save.json").exists()); s.call("profile", "{\"uid\":\"\"}"); assert_eq!(look(&s), "dark"); s.call("profile", "{\"uid\":\"abc123\"}"); assert_eq!(look(&s), "light");
    // the change counter in a reply is the one the save gets, moves with every change, and looking at the save does not move it
    let rev = |r: &J| r.get("shell").get("rev").n(); let a = rev(&s.call("boot", "")); let b = rev(&s.call("set", "{\"k\":\"name\",\"v\":\"Emmy\"}")); assert!(b > a); let out = s.call("export", ""); assert_eq!(out.get("d").get("rev").n(), b); assert_eq!(rev(&s.call("boot", "")), b); assert_eq!(crate::store::unpack(&fs::read_to_string(d.join("accounts").join("abc123").join("save.json")).unwrap()).map(|x| x.rev), Ok(b)); assert_eq!(crate::store::unpack(out.get("d").get("text").s()).map(|x| x.rev), Ok(b));
    for bad in ["..", "a/b", "a\\\\b", "C:x", "a.b"] { assert!(!s.call("profile", &format!("{{\"uid\":\"{bad}\"}}")).get("error").is_null(), "{bad}"); } assert_eq!(look(&s), "light");
    // secrets come back, are not readable in the file, and the account stays open next time
    s.call("secret", "{\"k\":\"session\",\"v\":{\"uid\":\"abc123\",\"refresh\":\"hush-hush\"}}"); s.call("secret", "{\"k\":\"gemini\",\"v\":\"my-key\"}"); assert_eq!(s.call("secret", "{\"k\":\"gemini\"}").get("d").s(), "my-key"); let raw = fs::read(d.join("secrets.dat")).unwrap(); for w in ["hush", "my-key"] { assert!(!raw.windows(w.len()).any(|x| x == w.as_bytes())); } assert!(!s.call("secret", "{\"k\":\"other\"}").get("error").is_null());
    let t = Server::start(0, "k".into(), d.clone(), None).unwrap(); assert_eq!(look(&t), "light"); t.call("secret", "{\"k\":\"session\",\"v\":null}"); let t = Server::start(0, "k".into(), d.clone(), None).unwrap(); assert_eq!(look(&t), "dark"); assert_eq!(t.call("secret", "{\"k\":\"gemini\"}").get("d").s(), "my-key");
    // a key typed into the setup wizard is locked away, and leaves the plain file it came in
    let ini = d.join("first.ini"); fs::write(&ini, "[setup]\r\nlook=dark\r\ngemini=AIza-test_key.0123456789\r\nmusic=1\r\n").unwrap(); assert!(take_key(&d, &ini)); let left = fs::read_to_string(&ini).unwrap(); assert!(!left.contains("AIza") && left.contains("look=dark") && left.contains("music=1")); assert_eq!(t.call("secret", "{\"k\":\"gemini\"}").get("d").s(), "AIza-test_key.0123456789"); assert_eq!(t.call("secret", "{\"k\":\"session\"}").get("d"), &J::Null);
    fs::write(&ini, "[setup]\r\ngemini=not a key\r\n").unwrap(); assert!(!take_key(&d, &ini)); assert!(!fs::read_to_string(&ini).unwrap().contains("not a key")); assert!(!take_key(&d, &d.join("none.ini")));
    // the rest of the wizard's answers, with an accent as Windows writes it, on a first start
    let mut w = b"[first]\r\nlook=dark\r\ncourse=AS\r\nmusic=0\r\nname=Zo".to_vec(); w.push(0xEB); w.extend(b"\r\ngemini=AIza-test_key.0123456789\r\n"); fs::write(&ini, &w).unwrap(); assert!(take_key(&d, &ini)); let mut a = crate::state::App::new(J::Obj(vec![])); choices(&mut a, &ini, 0.0); let h = a.shell(); assert_eq!((h.get("name").s(), h.get("look").s(), h.get("course").s(), h.get("music").b()), ("Zoë", "dark", "AS", false));
    // an update writes the wizard's defaults again, newer than the save: a copy with a save keeps what the student chose
    fs::write(&ini, "[first]\r\nlook=system\r\ncourse=A2\r\nmusic=1\r\nname=Other\r\n").unwrap(); choices(&mut a, &ini, 1.0); let h = a.shell(); assert_eq!((h.get("name").s(), h.get("look").s(), h.get("course").s(), h.get("music").b()), ("Zoë", "dark", "AS", false)); choices(&mut a, &ini, 0.0); assert_eq!(a.shell().get("name").s(), "Zoë", "a name already there stays");
    assert!(!t.call("oauthOpen", "{\"url\":\"https://example.com/\",\"state\":\"aaaaaaaaaaaaaaaaaaaaaaaaaaaa\"}").get("error").is_null(), "only Google's page is opened"); let _ = fs::remove_dir_all(d);
}