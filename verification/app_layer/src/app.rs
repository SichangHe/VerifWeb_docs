//! Trusted glue: a verilith-server [`Handler`] that runs [`dispatch`] and
//! then the chosen handler, or answers the refusal status.
use verilith_server::{Handler, Request, Response};

use crate::fields::Field;
use crate::dispatch::{dispatch, session, Args, Outcome, Principal, Route, Seg, Session};

/// A handler gets the verified [`Args`] (path, then query, then body
/// fields), the principal, and the raw request.
pub type HandlerFn = Box<dyn Fn(&Args, Option<&Principal>, &Request, &mut Response) + Send + Sync>;

/// A route's access rule: plain Rust, run only with a principal.
pub type RuleFn = fn(&Principal, &Args) -> bool;

/// One row of the developer's table. `rule: None` makes the route public.
pub struct AppRoute {
    pub methods: u16,
    pub pattern: Vec<Seg>,
    /// Required query fields, then required JSON-object body fields.
    pub query: Vec<Field>,
    pub body: Vec<Field>,
    pub rule: Option<RuleFn>,
    pub handler: HandlerFn,
}

pub struct App {
    routes: Vec<Route>,
    rules: Vec<Option<RuleFn>>,
    handlers: Vec<HandlerFn>,
    sessions: Vec<Session>,
}

impl App {
    pub fn new(table: Vec<AppRoute>, sessions: Vec<Session>) -> App {
        let (mut routes, mut rules, mut handlers) = (vec![], vec![], vec![]);
        for r in table {
            routes.push(Route { methods: r.methods, pattern: r.pattern, public: r.rule.is_none(), query: r.query, body: r.body });
            rules.push(r.rule);
            handlers.push(r.handler);
        }
        App { routes, rules, handlers, sessions }
    }
}

impl Handler for App {
    fn handle(&self, req: &Request, res: &mut Response) {
        let who = session(&self.sessions, req.header(b"authorization")).map(|i| &self.sessions[i].who);
        let allow = |i: usize, p: &Principal, a: &Args| self.rules[i].is_some_and(|f| f(p, a));
        match dispatch(&self.routes, req.method, req.target, req.body, who, allow) {
            Outcome::Call(i, args) => (self.handlers[i])(&args, who, req, res),
            Outcome::Status(c) => res.error(c),
        }
    }
}
