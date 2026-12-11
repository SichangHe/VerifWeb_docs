//! Demo: per-user notes. The developer writes only this table, the access
//! rules and the handlers; routing, path typing and running the rule
//! before the handler are the verified dispatcher's job.
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use verilith_app::app::{App, AppRoute};
use verilith_app::fields::Field as In;
use verilith_app::dispatch::{Args, Principal, Seg, Session, GET, POST};
use verilith_server::{serve, Config, Field};

fn lit(s: &str) -> Seg {
    Seg::Lit(s.as_bytes().to_vec())
}

/// `/users/{id}/...`: the owner or an admin.
fn owner_or_admin(p: &Principal, a: &Args) -> bool {
    a.u64_at(1) == Some(p.id) || p.role == b"admin"
}

/// Only the owner.
fn owner(p: &Principal, a: &Args) -> bool {
    a.u64_at(1) == Some(p.id)
}

fn main() {
    let notes: Arc<Mutex<HashMap<u64, Vec<u8>>>> = Arc::default();
    let text = [Field { name: b"Content-Type", value: b"text/plain" }];
    let (n1, n2) = (notes.clone(), notes);
    let notes_path = || vec![lit("users"), Seg::U64, lit("notes")];
    let table = vec![
        AppRoute {
            methods: GET,
            pattern: vec![lit("health")],
            query: vec![],
            body: vec![],
            rule: None,
            handler: Box::new(move |_, _, _, res| {
                let _ = res.send(200, &text, b"ok\n");
            }),
        },
        AppRoute {
            methods: GET,
            pattern: notes_path(),
            query: vec![],
            body: vec![],
            rule: Some(owner_or_admin),
            handler: Box::new(move |args, _, _, res| {
                let id = args.u64_at(1).unwrap();
                let body = n1.lock().unwrap().get(&id).cloned().unwrap_or_default();
                let _ = res.send(200, &text, &body);
            }),
        },
        AppRoute {
            methods: POST,
            pattern: notes_path(),
            query: vec![],
            body: vec![In { name: b"text".to_vec(), ty: Seg::Str }],
            rule: Some(owner),
            handler: Box::new(move |args, _, _, res| {
                let id = args.u64_at(1).unwrap();
                let mut m = n2.lock().unwrap();
                let v = m.entry(id).or_default();
                v.extend_from_slice(args.str_at(3).unwrap());
                v.push(b'\n');
                let _ = res.send(201, &text, b"saved\n");
            }),
        },
    ];
    let sessions = vec![
        Session { token: b"alice".to_vec(), who: Principal { id: 1, role: b"user".to_vec() } },
        Session { token: b"root".to_vec(), who: Principal { id: 99, role: b"admin".to_vec() } },
    ];
    let port = std::env::var("PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(8080);
    serve(Config { port, ..Config::default() }, Arc::new(App::new(table, sessions))).unwrap();
}
