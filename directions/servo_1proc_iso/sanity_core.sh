#!/bin/bash
# Each weakened copy of isolation_core/lib.rs must fail Verus.
# Run from the Servo checkout: VERUS=path/to/verus bash sanity_core.sh [lib.rs] [name filter]
# A variant counts only if its text is found exactly once, in verified code and not in a comment, and
# if the copy still compiles, so that Verus reports an unproved condition and not a mere syntax or type error.
F=${1:-components/shared/isolation_core/lib.rs} ONLY=${2:-}
export VERUS=${VERUS:-verus} PATH=$HOME/.cargo/bin:$PATH JOBS=${JOBS:-6}
T=$(mktemp -d); trap 'rm -rf $T' EXIT; N=0
cat > $T/variant.py <<'P'
import os, re, subprocess, sys
source, dir, name, old, new = sys.argv[1:]
text = open(source).read()
def end(verdict, why): print(f"{verdict}: {name} ({why})", flush=True); sys.exit()
if name != 'UNCHANGED':
    if text.count(old) != 1 or old == new: end('BAD VARIANT', f'text found {text.count(old)} times')
    at = text.index(old)
    if at > text.index('} // verus!'): end('BAD VARIANT', 'not in verified code')
    code = lambda s: re.sub(r'\s+', ' ', re.sub(r'//.*', '', s))
    changed = text.replace(old, new)
    if code(changed) == code(text): end('BAD VARIANT', 'changes only comments')
    text = changed
os.mkdir(dir); path = dir + '/lib.rs'; open(path, 'w').write(text)
run = subprocess.run([os.environ['VERUS'], '--crate-type=lib', path], capture_output=True, text=True, cwd=dir)
out = run.stdout + run.stderr
result = re.search(r'(\d+) verified, (\d+) errors', out)
if not result or re.search(r'^error\[E', out, re.M): end('BAD VARIANT', 'does not compile: ' + (re.findall(r'^error.*', out, re.M) or ['?'])[0])
if name == 'UNCHANGED': end('ok' if run.returncode == 0 and result[2] == '0' else 'FAILED', result[0])
if run.returncode == 0 or result[2] == '0': end('SURVIVED', result[0])
lines, failing = text.split('\n'), []
for line in map(int, re.findall(r'^error: (?!aborting).*\n\s*--> \S+?:(\d+)', out, re.M)):
    while line and not (found := re.search(r'\bfn (\w+)', lines[line - 1])): line -= 1
    if line and found[1] not in failing: failing.append(found[1])
if 'spec:' in name and not any(f.startswith('lemma_') for f in failing): end('BAD VARIANT', 'no theorem fails')
end('killed', f"{result[2]} errors: {', '.join(failing)}")
P
run() { # name, text in the core, weaker text
  [[ $1 == *"$ONLY"* ]] || return
  while [ $(jobs -rp | wc -l) -ge $JOBS ]; do wait -n; done
  N=$((N+1)); python3 $T/variant.py "$F" $T/$N "$@" > $T/$N.out 2>&1 &
}
ONLY= run UNCHANGED "" ""
run "storage site check dropped" "g.site.is_some()
                    && same_site(claimed_site, &g.site)" "g.site.is_some()"
run "storage webview check dropped" "g.webviews.contains(webview) && g.top" "g.top"
run "clone session check dropped" "&& !*dest_has_session_data" ""
run "Other accepted" "            StorageRequest::Other => false,
        }
    }" "            StorageRequest::Other => true,
        }
    }"
run "grant overwrites site" "Some(s) => (g.top, Some(s), g.webviews)," "Some(s) => (g.top, site, g.webviews),"
run "net grant overwrites" "if !self.grants.contains_key(&el) {" "if true {"
run "unlawful eq assumption dropped" "    &&& obeys_concrete_eq::<S>()
}" "}"
# top-level dimension (toplevel_partition.md)
run "TOP storage grant overwrites top" "Some(s) => (g.top, Some(s), g.webviews)," "Some(s) => (top, Some(s), g.webviews),"
run "TOP storage third-party collapsed to first-party" "if top.eq(site) { None } else { Some(top) }" "None"
run "TOP storage opaque top accepted" "g.webviews.contains(webview) && g.top.is_some() && g.site.is_some()" "g.webviews.contains(webview) && g.site.is_some()"
run "TOP net grant swaps top and frame" "let key = match (top, site) {
                (Some(t), Some(s)) => PartitionKey::Site(t, s)," "let key = match (top, site) {
                (Some(t), Some(s)) => PartitionKey::Site(s, t),"
run "TOP storage top compared to wrong field" "if top.eq(site) { None } else { Some(top) }" "if top.eq(top) { None } else { Some(top) }"
# event loop choice (loop_split.md)
run "LOOP admits ignores the key" "Some((bound_top, bound_site)) => same_site(top, bound_top) && same_site(site, bound_site)," "Some((bound_top, bound_site)) => true,"
run "LOOP admits ignores top" "same_site(top, bound_top) && same_site(site, bound_site)," "same_site(site, bound_site),"
run "LOOP admits ignores site" "same_site(top, bound_top) && same_site(site, bound_site)," "same_site(top, bound_top),"
run "LOOP admits ignores private browsing" "if private != self.private { return false; }" ""
run "LOOP bind without check" "if !self.admits(private, &top, &site) { return false; }" ""
run "LOOP bind forgets the key" "if self.split { self.key = Some((top, site)); }" ""
run "LOOP setting ignored" "LoopBinding { split, private, key: None }
    }

    /// Whether" "LoopBinding { split: false, private, key: None }
    }

    /// Whether"
run "LOOP restricted with the setting off" "if !self.split { return true; }" ""
run "LOOP lookup key without top" "(true, Some(top), Some(site)) => Some(LoopKey { top: Some(top), site })," "(true, Some(top), Some(site)) => Some(LoopKey { top: None, site }),"
run "LOOP opaque top shares by lookup" "(true, Some(top), Some(site)) => Some(LoopKey { top: Some(top), site })," "(true, top, Some(site)) => Some(LoopKey { top, site }),"
# the theorems, with a weaker rule in the specification itself
run "LOOP spec: admits ignores top" "b.key == Some((g.1, g.2))))
}" "b.key->Some_0.1 == g.2))
}"
run "LOOP spec: later grants replace the key without check" "    if b.split && loop_admits_spec(b, g) {" "    if b.split {"
run "LOOP theorem without the setting" "        loop_holds(new_binding(true, private), attempts, i),
        loop_holds(new_binding(true, private), attempts, j),
    ensures attempts[i] == attempts[j], attempts[i].0 == private," "        loop_holds(new_binding(false, private), attempts, i),
        loop_holds(new_binding(false, private), attempts, j),
    ensures attempts[i] == attempts[j], attempts[i].0 == private,"
# navigation: redirects and sandboxed responses (redirects.md)
run "NAV any URL admitted" "if same_site(claimed, &self.url) { return true; }" "if true { return true; }"
run "NAV URL of the granted site refused" "(Some(claimed), Some(granted)) => claimed.eq(granted)," "(Some(claimed), Some(granted)) => false,"
run "NAV sandbox ignored" "        let grant = if sandboxed { DocumentGrant::Opaque } else {
            match content {" "        let grant = if false { DocumentGrant::Opaque } else {
            match content {"
run "NAV about:blank gets no site" "                DocumentContent::Authored(author) => if url.is_none() || same_site(&url, &author) {
                    DocumentGrant::Inherited(author)
                } else { DocumentGrant::Opaque }," "                DocumentContent::Authored(author) => DocumentGrant::Url,"
run "NAV sandboxed document granted its URL's site" "            DocumentGrant::Inherited(site) => site.as_ref(),
            DocumentGrant::Opaque => None," "            DocumentGrant::Inherited(site) => site.as_ref(),
            DocumentGrant::Opaque => self.url.as_ref(),"
run "NAV redirect from another site accepted" "if !self.admits_url(&from) || to.is_none() { return None; }" "if to.is_none() { return None; }"
run "NAV redirect to no site accepted" "if !self.admits_url(&from) || to.is_none() { return None; }" "if !self.admits_url(&from) { return None; }"
run "NAV redirect keeps the first site" "Some(Self::new(sandboxed, DocumentContent::Requested, to))" "Some(Self::new(sandboxed, DocumentContent::Requested, from))"
run "NAV redirect ends the sandbox" "Some(Self::new(sandboxed, DocumentContent::Requested, to))" "Some(Self::new(false, DocumentContent::Requested, to))"
run "NAV handed over response granted a site" "Some(Self::new(true, DocumentContent::Requested, from))" "Some(Self::new(false, DocumentContent::Requested, from))"
run "NAV response of another site handed over" "if !self.admits_url(&from) { return None; }" ""
run "NAV spec: URL not compared with the grant" "claimed == self.url_spec() || (claimed is Some && claimed == self.granted_spec())" "true"
run "NAV spec: redirect ends the sandbox" "Some(document_site_spec(self.grant is Opaque, DocumentContent::Requested, to))" "Some(document_site_spec(false, DocumentContent::Requested, to))"
run "NAV spec: handed over response keeps the site" "Some(document_site_spec(true, DocumentContent::Requested, from))" "Some(document_site_spec(self.grant is Opaque, DocumentContent::Requested, from))"
# what a document's content is, and where it came from
run "DOC content written by another site gets the site of its URL" "DocumentContent::Authored(author) => if url.is_none() || same_site(&url, &author) {" "DocumentContent::Authored(author) => if true {"
run "DOC written document can be redirected" "        // There was no request, so there is no response.
        if self.authored { return None; }" ""
run "DOC written document counts as requested" "DocumentContent::Authored(_) => true," "DocumentContent::Authored(_) => false,"
run "DOC opaque document not reported" "self.url.is_some() && self.granted().is_none()" "false"
run "DOC crash page accepted" "    if request.has_crash { return None; }
" ""
run "DOC result of a script passes for a response" "_ => if request.has_srcdoc { None } else { Some(LoadContent::Replaced) }," "_ => if request.has_srcdoc { None } else { Some(LoadContent::Requested) },"
run "DOC srcdoc from inside the iframe" "LoadTarget::Itself => None," "LoadTarget::Itself => Some(LoadContent::Parent),"
run "DOC srcdoc text with another URL" "        _ if request.has_srcdoc => None,
" ""
run "DOC about:blank counts as requested" "LoadUrlKind::Blank => Some(LoadContent::Creator)," "LoadUrlKind::Blank => Some(LoadContent::Requested),"
run "DOC local file shown to any page" "LoadUrlKind::File if !reads_files => Some(LoadContent::Blocked)," "LoadUrlKind::File if false => Some(LoadContent::Blocked),"
run "DOC spec: written content gets the site of its URL" "DocumentContent::Authored(author) => if url is None || url == author {
                    DocumentGrant::Inherited(author)
                } else { DocumentGrant::Opaque }," "DocumentContent::Authored(author) => DocumentGrant::Url,"
run "DOC spec: written document can be redirected" "if self.authored { None } else { match m {" "if false { None } else { match m {"
run "DOC spec: result of a script passes for a response" "if request.has_srcdoc { None } else { Some(LoadContent::Replaced) } }
    else if" "if request.has_srcdoc { None } else { Some(LoadContent::Requested) } }
    else if"
run "DOC spec: crash page accepted" "if request.has_crash || request.url is JavaScript { None }" "if request.url is JavaScript { None }"
run "DOC spec: srcdoc from inside the iframe" "if target is Child { Some(LoadContent::Parent) } else { None }" "Some(LoadContent::Parent)"
run "DOC spec: local file shown to any page" "    else if request.url is File && !reads_files { Some(LoadContent::Blocked) }
" ""
# claims of network messages
run "NET any origin" "NetClaim::Origin(site) => site.is_none() || self.is_site(site)," "NetClaim::Origin(site) => true,"
run "NET data of any site" "NetClaim::Owner(site) => self.is_site(site)," "NetClaim::Owner(site) => true,"
run "NET data of an opaque origin" "NetClaim::Owner(site) => self.is_site(site)," "NetClaim::Owner(site) => site.is_none() || self.is_site(site),"
run "NET site compared with the top-level site" "(Some(site), PartitionKey::Site(_, own)) => site.eq(own)," "(Some(site), PartitionKey::Site(own, _)) => site.eq(own),"
run "NET opaque scope acts for any site" "            (Some(site), PartitionKey::Site(_, own)) => site.eq(own),
            _ => false," "            (Some(site), PartitionKey::Site(_, own)) => site.eq(own),
            _ => true,"
run "NET local files" "if fetch.is_file { return self.reads_files; }" "if fetch.is_file { return true; }"
run "NET navigation to any site" "!fetch.navigates || self.is_site(&fetch.site)" "true || self.is_site(&fetch.site)"
run "NET navigation to a URL without site" "(fetch.site.is_some() && same_site(&fetch.site, &self.document))" "same_site(&fetch.site, &self.document)"
run "NET failed fact" "NetClaim::Fact(holds) => *holds," "NetClaim::Fact(holds) => true,"
run "NET only the first claim checked" "        while i < claims.len()
            invariant
                0 <= i <= claims@.len(), obeys" "        while i < 1 && i < claims.len()
            invariant
                0 <= i <= claims@.len(), obeys"
run "NET claims not checked" "if !grant.claim_holds(&claims[i]) {" "if false {"
run "NET forgotten scope keeps its grant" "        ensures final(self).inv(), final(self).view() == old(self).view().remove(el),
    {
        self.grants.remove(&el);" "        ensures final(self).inv(), final(self).view() == old(self).view().remove(el),
    {"
run "NET spec: any origin" "NetClaim::Origin(site) => site is None || site == key_site(grant.key)," "NetClaim::Origin(site) => true,"
run "NET spec: data of any site" "NetClaim::Owner(site) => site is Some && site == key_site(grant.key)," "NetClaim::Owner(site) => true,"
run "NET spec: local files" "if fetch.is_file { grant.reads_files }" "if fetch.is_file { true }"
run "NET spec: navigation to any site" "else { !fetch.navigates || (fetch.site is Some" "else { true || (fetch.site is Some"
run "NET spec: opaque scopes share a partition" "        _ => PartitionKey::Opaque(el),
    }
}

/// What the constellation granted" "        (Some(t), None) => PartitionKey::Site(t, t),
        _ => PartitionKey::Opaque(el),
    }
}

/// What the constellation granted"
run "NET spec: ungranted scope routed" "if grants.contains_key(el) && net_claims_ok(grants[el], claims@) {" "if net_claims_ok(grants[el], claims@) {"
# IndexedDB, Cache API, storage buckets
run "KEY claimed site not compared" "    if !same_site(claimed, site) { return None; }
" ""
run "KEY third-party storage is first-party" "if top.eq(own) { Some(None) } else { Some(Some(top)) }" "Some(None)"
run "KEY opaque scope has storage" "let (Some(top), Some(own)) = (top, site) else { return None };" "let (Some(top), Some(own)) = (top, site) else { return Some(None) };"
run "KEY spec: claimed site not compared" "if top is Some && site is Some && claimed == site {" "if top is Some && site is Some {"
run "KEY spec: third-party storage is first-party" "    if top == site { None } else { Some(top) }
}" "    None
}"
run "KEY forgotten scope keeps its storage grant" "        ensures final(self).wf(), final(self).view() == old(self).view().remove(el),
    {
        self.grants.remove(&el);" "        ensures final(self).wf(), final(self).view() == old(self).view().remove(el),
    {"
# messages from script to the constellation (constellation_messages.md)
run "MSG workers speak for any pipeline" "                    Some(context) => Some(*context),
                    None => None,
                },
                MessageClass::Documents => None," "                    Some(context) => Some(*context),
                    None => match self.homes.get(&pipeline) {
                        Some(home) => Some(home.context),
                        None => None,
                    },
                },
                MessageClass::Documents => None,"
run "MSG workers send messages of documents" "                MessageClass::Documents => None,
            }
        } else {" "                MessageClass::Documents => match entry.clients.get(&pipeline) {
                    Some(context) => Some(*context),
                    None => None,
                },
            }
        } else {"
run "MSG source pipeline not compared with its home" "Some(home) => if home.event_loop.eq(&el) { Some(home.context) } else { None }," "Some(home) => Some(home.context),"
run "MSG named pipeline not compared with its home" "            Claim::Pipeline(pipeline) => match self.homes.get(pipeline) {
                Some(home) => home.event_loop.eq(&el),
                None => false," "            Claim::Pipeline(pipeline) => match self.homes.get(pipeline) {
                Some(home) => true,
                None => false,"
run "MSG unknown pipeline accepted" "                Some(home) => home.event_loop.eq(&el),
                None => false," "                Some(home) => home.event_loop.eq(&el),
                None => true,"
run "MSG owner not compared" "                Some(owner) => owner.eq(&el),
                None => true," "                Some(owner) => true,
                None => true,"
run "MSG id in another namespace" "        match self.namespaces.get(namespace) {
            Some(owner) => owner.eq(&el)," "        match self.namespaces.get(namespace) {
            Some(owner) => true,"
run "MSG id in no namespace" "            Some(owner) => owner.eq(&el),
            None => false,
        }
    }

    fn claim_holds" "            Some(owner) => owner.eq(&el),
            None => true,
        }
    }

    fn claim_holds"
run "MSG other browsing context group reached" "Claim::Reach(group) => group.is_none() || same_site(group, &source.group)," "Claim::Reach(group) => true,"
run "MSG origin not compared" "Claim::Origin(site) => site.is_none() || same_site(site, &source.granted)," "Claim::Origin(site) => true,"
run "MSG origin of the URL accepted" "Claim::Origin(site) => site.is_none() || same_site(site, &source.granted)," "Claim::Origin(site) => site.is_none() || same_site(site, &source.granted) || same_site(site, &source.url),"
run "MSG referrer not compared" "Claim::Url(site) => site.is_none() || same_site(site, &source.granted) || same_site(site, &source.url)," "Claim::Url(site) => true,"
run "MSG failed fact accepted" "            Claim::Fact(holds) => *holds,
        }
    }

    /// Whether the constellation acts" "            Claim::Fact(holds) => true,
        }
    }

    /// Whether the constellation acts"
run "MSG only the first claim checked" "        while i < claims.len()
            invariant
                0 <= i <= claims@.len(),
                lawful_ids" "        while i < 1 && i < claims.len()
            invariant
                0 <= i <= claims@.len(),
                lawful_ids"
run "MSG claims not checked" "            if !self.claim_holds(el, source, &claims[i]) {" "            if false {"
run "MSG source not checked" "        if !known { return false; }" ""
run "MSG unknown sender accepted" "MessageClass::Sourceless => self.senders.contains_key(&el)," "MessageClass::Sourceless => true,"
run "MSG pipeline changes its home" "        if self.homes.contains_key(&pipeline) { return false; }
" ""
run "MSG pipeline lives in workers" "        if !worker {
            entry.pipelines.push(pipeline);" "        if true {
            entry.pipelines.push(pipeline);"
run "MSG namespace changes its owner" "        if self.namespaces.contains_key(&namespace) { return false; }
" ""
run "MSG sender replaced" "        if self.senders.contains_key(&el) { return false; }
" ""
run "MSG forget keeps the sender" "            return;
        };
        let mut i: usize = 0;" "            return;
        };
        let mut i: usize = 0;
        self.senders.insert(el, SenderEntry { worker: false, pipelines: Vec::new(), namespaces: Vec::new(), clients: HashMap::new() });"
run "MSG forget removes all senders" "            return;
        };
        let mut i: usize = 0;" "            return;
        };
        let mut i: usize = 0;
        self.senders.clear();"
run "MSG forget keeps the pipelines" "            self.homes.remove(&entry.pipelines[i]);" ""
run "MSG forget keeps a pipeline" "        while i < entry.pipelines.len()" "        while i + 1 < entry.pipelines.len()"
run "MSG forget keeps the namespaces" "            self.namespaces.remove(&entry.namespaces[j]);" ""
run "MSG forget keeps a namespace" "        while j < entry.namespaces.len()" "        while j + 1 < entry.namespaces.len()"
run "MSG forget may miss an unlisted pipeline" "            entry.pipelines.push(pipeline);" ""
run "MSG forget may miss an unlisted namespace" "        entry.namespaces.push(namespace);" ""
run "MSG spec: forgotten sender stays" "            loops: self.loops.remove(el)," "            loops: self.loops,"
run "MSG spec: forgotten workers stay" "            workers: self.workers.remove(el)," "            workers: self.workers,"
run "MSG spec: forgotten pipelines stay" "homes: self.homes.restrict(self.homes.dom().filter(|p: P| self.homes[p].event_loop != el))," "homes: self.homes,"
run "MSG spec: forgotten namespaces stay" "namespaces: self.namespaces.restrict(self.namespaces.dom().filter(|n: N| self.namespaces[n] != el))," "namespaces: self.namespaces,"
run "MSG spec: forgetting removes all pipelines" "homes: self.homes.restrict(self.homes.dom().filter(|p: P| self.homes[p].event_loop != el))," "homes: self.homes.restrict(self.homes.dom().filter(|p: P| false)),"
run "MSG spec: forgetting removes all workers" "            workers: self.workers.remove(el)," "            workers: Map::empty(),"
run "MSG spec: any worker speaks for a pipeline" "let client = self.workers.contains_key(el) && self.workers[el].contains_key(pipeline);" "let client = self.workers.contains_key(el);"
run "MSG spec: named pipeline unchecked" "Claim::Pipeline(p) => self.homes.contains_key(p) && self.homes[p].event_loop == el," "Claim::Pipeline(p) => self.homes.contains_key(p),"
run "MSG spec: origin unchecked" "Claim::Origin(site) => site is None || site == source.granted," "Claim::Origin(site) => true,"
run "MSG spec: namespace unchecked" "Claim::New(n) => self.namespaces.contains_key(n) && self.namespaces[n] == el," "Claim::New(n) => self.namespaces.contains_key(n),"
run "MSG id of a pipeline in use" "!self.homes.contains_key(pipeline) && self.makes_ids_in(el, namespace)," "self.makes_ids_in(el, namespace),"
run "MSG new pipeline in another namespace" "!self.homes.contains_key(pipeline) && self.makes_ids_in(el, namespace)," "!self.homes.contains_key(pipeline),"
run "MSG object of another owner" "            Claim::Object(owner, namespace) => match owner {
                Some(owner) => owner.eq(&el)," "            Claim::Object(owner, namespace) => match owner {
                Some(owner) => true,"
run "MSG new object in another namespace" "                None => self.makes_ids_in(el, namespace)," "                None => true,"
run "MSG exact origin not compared" "                Some(own) => origin.eq(own)," "                Some(own) => true,"
run "MSG exact origin of an opaque document" "                Some(own) => origin.eq(own),
                None => false," "                Some(own) => origin.eq(own),
                None => true,"
run "MSG top-level site not compared" "Claim::TopSite(site) => site.is_none() || same_site(site, &source.top)," "Claim::TopSite(site) => true,"
run "MSG spec: exact origin unchecked" "Claim::ExactOrigin(origin) => source.origin == Some(origin)," "Claim::ExactOrigin(origin) => true,"
run "MSG spec: top-level site unchecked" "Claim::TopSite(site) => site is None || site == source.top," "Claim::TopSite(site) => true,"
run "MSG spec: object of another owner" "            Claim::Object(owner, n) => owner == Some(el)
" "            Claim::Object(owner, n) => owner is Some
"
run "MSG spec: new object in another namespace" "|| (owner is None && self.namespaces.contains_key(n) && self.namespaces[n] == el)," "|| owner is None,"
run "MSG spec: id of a pipeline in use" "Claim::NewPipeline(p, n) => !self.homes.contains_key(p)
                && self" "Claim::NewPipeline(p, n) => self"
run "POST targetOrigin not compared" "    intended.is_none() || same_site(intended, actual)" "    true"
run "POST any origin refused" "    intended.is_none() || same_site(intended, actual)" "    same_site(intended, actual)"
run "PORT creating takes over a port" "        if !self.ports.contains_key(&port) {
            let mut users" "        if true {
            let mut users"
run "PORT anybody can send a port" "let posted = record.posted || record.users.contains(&el);" "let posted = true;"
run "PORT earlier holders can send a port" "let posted = record.posted || record.users.contains(&el);" "let posted = record.posted || record.holders.contains(&el);"
run "PORT delivered without being sent" "            if record.posted {" "            if true {"
run "PORT delivery forgotten" "            if record.posted {" "            if false {"
run "PORT sent once, delivered any number of times" "self.ports.insert(port, PortRecord { users, holders, posted: false });
            } else {" "self.ports.insert(port, PortRecord { users, holders, posted: true });
            } else {"
run "PORT stays with the sender" "let mut users = if shared { record.users } else { HashSet::new() };" "let mut users = record.users;"
run "PORT new holder not recorded" "                let mut holders = record.holders;
                holders.insert(el);" "                let mut holders = record.holders;"
run "PORT removal forgotten" "    {
        self.ports.remove(&port);
        proof" "    {
        proof"
run "PORT user not compared" "            Some(record) => record.users.contains(&el),
            None => !exists," "            Some(record) => true,
            None => !exists,"
run "PORT earlier holders may use a port" "            Some(record) => record.users.contains(&el),
            None => !exists," "            Some(record) => record.holders.contains(&el),
            None => !exists,"
run "PORT without a record may be used" "            Some(record) => record.users.contains(&el),
            None => !exists," "            Some(record) => record.users.contains(&el),
            None => true,"
run "PORT holder not compared" "            Some(record) => record.holders.contains(&el),
            None => false," "            Some(record) => true,
            None => false,"
run "PORT other end not compared" "                Some(record) => record.users.contains(&el),
                None => false," "                Some(record) => true,
                None => false,"
run "PORT anybody may forward" "Some(record) => if record.holders.contains(&el) { PortSender::Forwards }" "Some(record) => if true { PortSender::Forwards }"
run "PORT sender passes for a forwarder" "if has_peer { return PortSender::Itself; }" ""
run "PORT spec: anybody can send a port" "    if !port_used(ports, el, port) { ports } else {" "    if !ports.contains_key(port) { ports } else {"
run "PORT spec: delivered without being sent" "    if !ports.contains_key(port) || !ports[port].posted { ports } else {" "    if !ports.contains_key(port) { ports } else {"
run "PORT spec: sent once, delivered any number of times" "            holders: ports[port].holders.insert(el),
            posted: false," "            holders: ports[port].holders.insert(el),
            posted: true,"
run "PORT spec: stays with the sender" "users: (if shared { ports[port].users } else { Set::empty() }).insert(el)," "users: ports[port].users.insert(el),"
run "PORT spec: closing gives the port to nobody and everybody" "        PortStep::Remove(p) => ports.remove(p)," "        PortStep::Remove(p) => if ports.contains_key(p) { ports.insert(p, PortView { posted: true, ..ports[p] }) } else { ports },"
run "PORT theorem: others make the port again" "        only_created_by(steps, owner, port),
" ""
run "PORT theorem: ports are created without a claim" "        && m.claims.contains(Claim::New(namespace_of(step->Create_1)))" ""
run "PORT theorem: ports are created by refused messages" "        && m.senders.admits(m.sender, m.pipeline, m.class, m.source, m.claims)
" ""
run "PORT theorem: ports are created for another sender" "    step is Create ==> m.sender == step->Create_0
        && m" "    step is Create ==> m"
run "PORT theorem: others make ids in the namespace" "            namespace_only_of((#[trigger] messages[i]).senders, owner, namespace_of(port)),
    ensures only_created_by" "            true || (#[trigger] messages[i]).senders == messages[i].senders,
    ensures only_created_by"
run "PORT theorem: a namespace is given out again" "        new == namespace ==> el == owner,
" ""
wait
for i in $(seq $N); do cat $T/$i.out; done | tee $T/all
echo "$(grep -c ^killed: $T/all) killed, $(grep -c ^SURVIVED: $T/all) survived, $(grep -cE '^(BAD|FAILED|[A-Z]\w*Error)' $T/all) unusable, of $((N-1)) variants"
! grep -qvE '^(ok|killed): ' $T/all
