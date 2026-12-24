#!/bin/bash
# Each weakened copy of isolation_core/lib.rs must fail Verus.
# Run from the Servo checkout: VERUS=path/to/verus bash sanity_core.sh [lib.rs] [name filter]
# SHARD=0/3 runs the first of 3 parts, which can run at the same time.
# A variant counts only if its text is found exactly once, in verified code and not in a comment, and
# if the copy still compiles, so that Verus reports an unproved condition and not a mere syntax or type error.
# Verus accepts some code that proves nothing about the program that cargo builds: attributes that switch checks
# off or compile other code, and code outside `verus!`. So every copy must first pass `unchecked` below, which
# allows only the attributes that the file needs. `ATTR` variants must fail there.
F=${1:-components/shared/isolation_core/lib.rs} ONLY=${2:-}
export VERUS=${VERUS:-verus} PATH=$HOME/.cargo/bin:$PATH JOBS=${JOBS:-6}
SHARD=${SHARD:-0/1} K=0
T=$(mktemp -d); trap 'rm -rf $T' EXIT; N=0
cat > $T/variant.py <<'P'
import os, re, subprocess, sys
source, dir, name, old, new = sys.argv[1:]
text = open(source).read()
def end(verdict, why): print(f"{verdict}: {name} ({why})", flush=True); sys.exit()
MACROS = {'seq', 'verus'}
def closes_at_end(code, depth):
    for i, c in enumerate(code):
        depth += (c == '{') - (c == '}')
        if depth == 0: return not code[i + 1:].strip()
    return False
def unchecked(text):
    # The core needs no string, character or block comment except the license. Without them, `//` always starts a
    # comment, so nothing can hide code from this scan.
    marker = '\n#[cfg(all(test, not(verus_keep_ghost)))]\nmod tests {\n'
    core, tests, after = text.partition(marker)
    if not tests: return 'no tests at the end'
    core = re.sub(r'\A/\*(?:(?!/\*|\*/).)*\*/', '', core, flags=re.S)
    code = re.sub(r'//[^\n]*', ' ', core)
    if bad := re.search(r'"|/\*|\'(?:\\|[^\n]\')', code): return 'string, character or block comment'
    if re.search(r'\br#*"|\b[bc]r#*"|/\*', after): return 'raw string or block comment in the tests'
    after = re.sub(r'//[^\n]*|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\\\'])\'', ' ', after, flags=re.S)
    if not closes_at_end(after, 1): return 'code after the tests'
    parts = re.split(r'\nverus! \{\n', code)
    if len(parts) != 2: return 'not one verus! block'
    head, inside = parts
    if not closes_at_end(inside, 1): return 'code between verus! and the tests'
    if re.sub(r'#!?\[[^\]]*\]|\buse [^;]*;|\s', '', head): return 'code before verus!'
    uses = {'verus_builtin_macros::verus', 'vstd::laws_eq::obeys_concrete_eq', 'vstd::prelude::*', 'vstd::std_specs::hash::obeys_key_model',
        'vstd::std_specs::hash::{hash_map_inv, hash_set_inv}', 'std::collections::{HashMap, HashSet}', 'std::hash::Hash',
        'vstd::std_specs::hash::group_hash_axioms', 'super::*'}
    for use in re.findall(r'\buse\b\s*([^;]*);', code):
        if use not in uses: return 'use ' + use
    for macro in re.findall(r'([\w:]+)\s*!\s*[(\[{]', code):
        if macro not in MACROS: return 'macro ' + macro
    for module in re.findall(r'\bmod\b[^{;]*[{;]', code):
        if module != 'mod others {': return module
    if bad := re.search(r'\b(assume\w*|admit\b|external\w*|unsafe\b|macro_rules|include\w*|debug_assert\w*|cfg\s*!|extern\b)', code): return bad[0]
    ghost = r'\s*(use vstd::|broadcast use vstd::|pub ghost (struct|enum) |pub mod others \{|impl<[\w, ]*> (SendersView|LedgerView)<)'
    allowed = [r'#!\[allow\(unused_parens\)\]', r'#!?\[trigger\b', r'#\[derive\((Clone|Copy|Debug|Eq|Hash|PartialEq|, )*\)\]',
        r'#\[cfg\(not\(verus_keep_ghost\)\)\]\nuse verus_builtin_macros::verus;', r'#\[cfg\(verus_keep_ghost\)\]' + ghost,
        r'#\[cfg_attr\(not\(verus_keep_ghost\), derive\(Clone, Debug(, serde::Deserialize, serde::Serialize)?\)\)\]\npub struct ',
        r'#\[verifier::prophetic\]\s*pub open spec fn ']
    for at in re.finditer('#', code):
        if not any(re.compile(a).match(code, at.start()) for a in allowed): return 'attribute ' + code[at.start():].split('\n')[0]
if name != 'UNCHANGED':
    if text.count(old) != 1 or old == new: end('BAD VARIANT', f'text found {text.count(old)} times')
    at = text.index(old)
    if at > text.index('} // verus!') and not name.startswith('ATTR'): end('BAD VARIANT', 'not in verified code')
    code = lambda s: re.sub(r'\s+', ' ', re.sub(r'//.*', '', s))
    changed = text.replace(old, new)
    if code(changed) == code(text): end('BAD VARIANT', 'changes only comments')
    text = changed
if problem := unchecked(text): end('killed' if name.startswith('ATTR') else 'FAILED', 'not allowed: ' + problem)
if name.startswith('ATTR'): end('SURVIVED', 'only allowed attributes')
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
if 'spec:' in name and not any(f.startswith(('lemma_', 'theorem_')) for f in failing): end('BAD VARIANT', 'no theorem fails')
end('killed', f"{result[2]} errors: {', '.join(failing)}")
P
run() { # name, text in the core, weaker text
  [[ $1 == *"$ONLY"* ]] || return
  K=$((K+1)); [[ $1 == UNCHANGED ]] || ((K % ${SHARD#*/} == ${SHARD%/*})) || return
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
# records behind the grants (grant_records.md)
run "GRANT a used scope is taken again for a pipeline" "        if self.used.contains(&scope) || !self.is_new_pipeline(pipeline)
            || !self.loop_admits" "        if !self.is_new_pipeline(pipeline)
            || !self.loop_admits"
run "GRANT a pipeline id is taken again" "        if self.used.contains(&scope) || !self.is_new_pipeline(pipeline)
            || !self.loop_admits" "        if self.used.contains(&scope)
            || !self.loop_admits"
run "GRANT event loop not asked whether it admits the document" "            || !self.loop_admits(event_loop, private, &top, &site) { return None; }" "            || false { return None; }"
run "GRANT grant for the top-level site instead of the frame's" "let grant = ScopeGrant { scope, private, top: copy_site(&top), site: copy_site(&site) };" "let grant = ScopeGrant { scope, private, top: copy_site(&top), site: copy_site(&top) };"
run "GRANT new scope not remembered" "            self.loops.insert(el, record);
        }
        self.used.insert(scope);" "            self.loops.insert(el, record);
        }"
run "GRANT event loop not bound" "            record.binding.bind(private, top, site);
" ""
run "GRANT frame gets its own site as top-level site" "            Some(parent) => match self.pipelines.get(parent) {
                Some(record) => copy_site(&record.top)," "            Some(parent) => match self.pipelines.get(parent) {
                Some(record) => copy_site(&site),"
run "GRANT frame of a closed page is top-level" "                Some(record) => copy_site(&record.top),
                None => None," "                Some(record) => copy_site(&record.top),
                None => copy_site(&site),"
run "GRANT home of the pipeline not recorded" "        self.senders.add_pipeline(event_loop, pipeline, context);
        self.pipelines.insert(pipeline, PipelineRecord {" "        self.pipelines.insert(pipeline, PipelineRecord {"
run "GRANT wrong scope recorded" "event_loop, webview: context.0, parent: plan.parent, scope, private" "event_loop, webview: context.0, parent: plan.parent, scope: event_loop, private"
run "GRANT closed event loop admits documents" "            Some(record) => record.binding.admits(private, top, site),
            None => false," "            Some(record) => record.binding.admits(private, top, site),
            None => true,"
run "GRANT popup of a third-party document allowed" "self.loop_admits(record.event_loop, record.private, &record.site, &record.site)" "self.loop_admits(record.event_loop, record.private, &record.top, &record.site)"
run "GRANT popup keeps the top-level site of its opener" "            record.top = copy_site(&record.site);
" ""
run "GRANT popup shares the opener's scope without split" "            record.scope = scope;
" ""
run "GRANT iframe in a closed event loop" "        if !self.is_new_pipeline(pipeline) || !self.loops.contains_key(&record.event_loop) { return false; }" "        if !self.is_new_pipeline(pipeline) { return false; }"
run "GRANT initial document counts as requested" "document: DocumentSite::new(false, DocumentContent::Authored(copy_site(&record.site)), None)," "document: DocumentSite::new(false, DocumentContent::Requested, None),"
run "GRANT worker gets the site of the page around the document" "            (copy_site(&record.top), copy_site(&record.site))
        } else {
            (None, None)" "            (copy_site(&record.top), copy_site(&record.top))
        } else {
            (None, None)"
run "GRANT worker of an opaque document keeps the top-level site" "        } else {
            (None, None)
        };
        let private" "        } else {
            (copy_site(&record.top), None)
        };
        let private"
run "GRANT worker scope not remembered" "        let private = record.private;
        self.used.insert(scope);" "        let private = record.private;"
run "GRANT worker takes a used scope" "        let Some(record) = self.pipelines.get(&pipeline) else { return None };
        if self.used.contains(&scope) { return None; }" "        let Some(record) = self.pipelines.get(&pipeline) else { return None };"
run "GRANT service workers from private browsing" "if record.private || self.used.contains(&workers) { return None; }" "if self.used.contains(&workers) { return None; }"
run "GRANT service workers get the page around the document" "scope: workers, private: false, top: copy_site(&record.site)" "scope: workers, private: false, top: copy_site(&record.top)"
run "GRANT event loop id used twice" "if self.used.contains(&event_loop) || self.senders.namespace_exists(namespace) { return None; }" "if self.senders.namespace_exists(namespace) { return None; }"
run "GRANT namespace used twice" "if self.used.contains(&event_loop) || self.senders.namespace_exists(namespace) { return None; }" "if self.used.contains(&event_loop) { return None; }"
run "GRANT event loop id not remembered" "        self.used.insert(event_loop);
" ""
run "GRANT new event loop never split" "binding: LoopBinding::new(self.split, private) });
        self" "binding: LoopBinding::new(false, private) });
        self"
run "GRANT workers id not remembered" "        self.senders.add_sender(workers, true);
        self.used.insert(workers);
        true" "        self.senders.add_sender(workers, true);
        true"
run "GRANT closing a pipeline forgotten" "        self.pipelines.remove(&pipeline);
" ""
run "GRANT closing an event loop keeps its record" "        self.senders.forget(sender);
        self.loops.remove(&sender);" "        self.senders.forget(sender);"
run "GRANT closing an event loop keeps its messages" "        self.senders.forget(sender);
        self.loops" "        self.loops"
run "GRANT redirect becomes a top-level document" "Some(DocumentPlan { parent: record.parent, private" "Some(DocumentPlan { parent: None, private"
run "GRANT redirect leaves private browsing" "private: record.private, document })" "private: false, document })"
run "GRANT author of the site that its page has" "            Some(record) => AuthorSite { site: copy_site(&record.site) }," "            Some(record) => AuthorSite { site: copy_site(&record.top) },"
run "GRANT closed pipeline may claim any URL" "            Some(record) => record.document.admits_url(claimed),
            None => false," "            Some(record) => record.document.admits_url(claimed),
            None => true,"
run "GRANT constellation says which site was granted" "                    source.granted = copy_site(&record.site);
" ""
run "GRANT constellation says which top-level site was granted" "                    source.top = copy_site(&record.top);
" ""
run "GRANT closed pipeline speaks for any site" "                    source.granted = None;
" ""
run "GRANT popup does not name the webview of its opener" "        if let Some(webview) = self.opener_webview {
" "        if let Some(webview) = Some(self.webview) {
"
run "GRANT channels of the event loop's kind of browsing" "let grant = ScopeGrant { scope, private, top: copy_site(&top), site: copy_site(&site) };" "let loop_private = match self.loops.get(&event_loop) { Some(record) => record.private, None => private };
        let grant = ScopeGrant { scope, private: loop_private, top: copy_site(&top), site: copy_site(&site) };"
run "GRANT event loop's own channels always public" "Some(ScopeGrant { scope: event_loop, private, top: None, site: None })" "Some(ScopeGrant { scope: event_loop, private: false, top: None, site: None })"
run "GRANT popup channels always public" "scope: record.scope, private, top" "scope: record.scope, private: false, top"
run "GRANT worker channels always public" "Some(ScopeGrant { scope, private, top, site })" "Some(ScopeGrant { scope, private: false, top, site })"
run "GRANT service worker channels private" "scope: workers, private: false, top" "scope: workers, private: true, top"
run "GRANT copied grant always public" "            private: self.grant.private," "            private: false,"
run "GRANT channels for any event loop" "if self.event_loop.eq(&event_loop) { Some(&self.grant) } else { None }" "Some(&self.grant)"
run "GRANT plan ignores the author" "            Some(author) => DocumentContent::Authored(author.site),
            None => DocumentContent::Requested,
        };
        proof" "            Some(author) => DocumentContent::Requested,
            None => DocumentContent::Requested,
        };
        proof"
run "GRANT clones assumed nothing about" "    &&& obeys_concrete_eq::<S>()
    &&& clones_are_equal::<S>()" "    &&& obeys_concrete_eq::<S>()"
run "GRANT spec: used scopes are given out again" "        !self.used.contains(scope) && self.is_new_pipeline(pipeline) && self.admits_place(el, self.place(plan))" "        self.is_new_pipeline(pipeline) && self.admits_place(el, self.place(plan))"
run "GRANT spec: event loops take any document" "&& self.is_new_pipeline(pipeline) && self.admits_place(el, self.place(plan))" "&& self.is_new_pipeline(pipeline) && self.loops.contains_key(el)"
run "GRANT spec: scopes not remembered" "                binding: loop_bind_spec(self.loops[el].binding, place),
            }),
            used: self.used.insert(scope)," "                binding: loop_bind_spec(self.loops[el].binding, place),
            }),"
run "GRANT spec: binding not remembered" "                binding: loop_bind_spec(self.loops[el].binding, place)," "                binding: self.loops[el].binding,"
run "GRANT spec: closing frees the ids" "senders: self.senders.forgotten(sender), loops: self.loops.remove(sender), ..self" "senders: self.senders.forgotten(sender), loops: self.loops.remove(sender), used: self.used.remove(sender), ..self"
run "GRANT spec: closing a pipeline frees its scope" "LedgerView { pipelines: self.pipelines.remove(pipeline), ..self }" "LedgerView { pipelines: self.pipelines.remove(pipeline), used: self.used.remove(self.pipelines[pipeline].scope), ..self }"
run "GRANT spec: popup of a third-party document allowed" "(self.pipelines[opener].private, self.pipelines[opener].site, self.pipelines[opener].site)" "(self.pipelines[opener].private, self.pipelines[opener].top, self.pipelines[opener].site)"
run "GRANT spec: grant is for the site of the page" "seq![Issued { holder, scope, partition: self.place(plan) }]" "seq![Issued { holder, scope, partition: (self.place(plan).0, self.place(plan).1, self.place(plan).1) }]"
run "GRANT spec: event loop's own channels get a site" "partition: (private, None, None) }
    }" "partition: (private, None, self.pipelines[arbitrary()].site) }
    }"
run "GRANT spec: worker scopes not remembered" "                LedgerView { used: self.used.insert(scope), ..self }" "                self"
run "GRANT theorem: messages with grants that were not issued" "        steps_are_wf(steps), only_issued(split, steps, messages), storage_runs(messages, states)," "        steps_are_wf(steps), storage_runs(messages, states),"
run "GRANT theorem: plans that no navigation leads to" "    step is Open ==> step->Open_plan.wf()" "    true"
run "GRANT theorem: scope of an open document counts as closed" "    &&& forall|p: P| #[trigger] s.pipelines.contains_key(p) ==> s.pipelines[p].scope != scope
" ""
run "GRANT theorem: scope that was never used counts as closed" "    &&& s.used.contains(scope)
    &&& forall|p: P|" "    &&& forall|p: P|"
run "GRANT spec: initial document with a scope that nobody issued" "        PipelineRecord { webview, parent, document: blank_document" "        PipelineRecord { webview, parent, scope: arbitrary(), document: blank_document"
run "GRANT spec: frame of a closed page is top-level" "if self.pipelines.contains_key(parent) { self.pipelines[parent].top } else { None }" "if self.pipelines.contains_key(parent) { self.pipelines[parent].top } else { site }"
run "GRANT spec: closed pipeline opens again" "        !self.pipelines.contains_key(pipeline) && !self.senders.homes.contains_key(pipeline)" "        !self.pipelines.contains_key(pipeline)"
run "GRANT theorem: closed pipeline whose event loop closes, too" "        forall|i: int| 0 <= i < after.len() ==>
            #[trigger] after[i] != (LedgerStep::CloseSender { sender: ledger_run(split, before).pipelines[p].event_loop }),
" ""
# refusing without reason, found by an independent tester
run "GRANT client of workers always refused" "if self.senders.add_client(workers, pipeline, home.context) { Some(home) } else { None }" "self.senders.add_client(workers, pipeline, home.context);
        None"
run "GRANT client of workers never noted" "if self.senders.add_client(workers, pipeline, home.context) { Some(home) } else { None }" "None"
run "GRANT namespace noted but reported as refused" "        self.senders.add_namespace(sender, namespace)
" "        self.senders.add_namespace(sender, namespace);
        false
"
# code that Verus does not check, or that cargo does not build
run "ATTR endless loop" "    pub fn open(&mut self, event_loop: L, pipeline: P, context: (W, B), scope: L, plan: DocumentPlan<P, S>)" "    #[verifier::exec_allows_no_decreases_clause]
    pub fn open(&mut self, event_loop: L, pipeline: P, context: (W, B), scope: L, plan: DocumentPlan<P, S>)"
run "ATTR other code for cargo" "        let mut source = source;" "        #[cfg(not(verus_keep_ghost))]
        { return true; }
        let mut source = source;"
run "ATTR other code for Verus" "        let mut source = source;" "        #[cfg(verus_keep_ghost)]
        { return false; }
        let mut source = source;"
run "ATTR line missing in release builds" "        self.used.insert(workers);
        true" "        #[cfg(debug_assertions)]
        self.used.insert(workers);
        true"
run "ATTR line missing in release builds, by cfg_attr" "        let mut source = source;" "        #[cfg_attr(not(debug_assertions), cfg(any()))]
        let mut source = source;"
run "ATTR other result in release builds" "        let mut source = source;" "        if !cfg!(debug_assertions) { return true; }
        let mut source = source;"
run "ATTR check only in debug builds" "        let mut source = source;" "        debug_assert!(true);
        let mut source = source;"
# text that hides code from a careless scan
run "ATTR hidden by raw strings" "        let mut source = source;" '        let q = r"\";
        #[cfg(debug_assertions)]
        { return false; }
        let r = r"\";
        let mut source = source;'
run "ATTR hidden by raw byte strings" "        let mut source = source;" '        let q = br"\";
        #[cfg(debug_assertions)]
        { return false; }
        let r = br"\";
        let mut source = source;'
run "ATTR hidden by raw strings with marks" "        let mut source = source;" '        let q = r#"""#;
        #[cfg(debug_assertions)]
        { return false; }
        let r = r#"""#;
        let mut source = source;'
run "ATTR hidden by nested comments" "        let mut source = source;" '        /* /* */ " */
        #[cfg(debug_assertions)]
        { return false; }
        /* " */
        let mut source = source;'
run "ATTR cfg_select" "        let mut source = source;" '        cfg_select! { debug_assertions => { return false; } _ => {} }
        let mut source = source;'
run "ATTR renamed macro" "use std::hash::Hash;" "use std::hash::Hash;
use core::cfg as seq;"
run "ATTR code from another file" "pub mod others {" "mod more;
pub mod others {"
run "ATTR code after verus" "} // verus!" "} // verus!
  impl Clone for Hidden { }"
run "ATTR code after the tests" "        assert!(!admits(10, Claim::Fact(true)));
    }
}" "        assert!(!admits(10, Claim::Fact(true)));
    }
    } fn hidden() {
}"
run "ATTR trusted body" "    pub fn new(split: bool) -> (r: Self)
        ensures r.wf(), r.view() == empty_ledger" "    #[verifier::external_body]
    pub fn new(split: bool) -> (r: Self)
        ensures r.wf(), r.view() == empty_ledger"
# what others cannot change for one partition (grant_records.md)
run "OTHERS spec: events of B in between" "0 <= i < r.events.len(), !is_bs(r, i, b),
        ensures same_for_b(r, b, r.states[i], r.states[i + 1]),
    {
        let (x, y, e) = (r.states[i], r.states[i + 1], r.events[i]);
        assert(next(x, e, y) && actor_ok(x, e, ns));
        let (old" "0 <= i < r.events.len(),
        ensures same_for_b(r, b, r.states[i], r.states[i + 1]),
    {
        let (x, y, e) = (r.states[i], r.states[i + 1], r.events[i]);
        assert(next(x, e, y) && actor_ok(x, e, ns));
        let (old"
run "OTHERS spec: the constellation takes ids of scripts" "LedgerStep::OpenChild { .. } => false," "LedgerStep::OpenChild { .. } => true,"
run "OTHERS spec: a script takes ids of another" "&&& w.ledger.senders.namespaces[ns(pipeline)] == el && !w" "&&& !w"
run "OTHERS spec: requests on channels of others" "(Actor::Script(el), Act::Ask { stamp, .. }) => w.issued.contains(stamp)
                && (stamp" "(Actor::Script(el), Act::Ask { stamp, .. }) => w.issued.contains(stamp) || (stamp"
run "OTHERS spec: requests on channels that nobody made" "(Actor::Worker(scope), Act::Ask { stamp, .. }) => w.issued.contains(stamp) && stamp" "(Actor::Worker(scope), Act::Ask { stamp, .. }) => stamp"
run "OTHERS spec: grants that were not issued" "message is Grant ==> w.issued.contains(message->issued)" "true"
run "OTHERS spec: iframes in documents of others" "&&& w.ledger.senders.source_ok(el, parent, MessageClass::Documents)
" "&&& true
"
run "OTHERS spec: new documents of B by others" "LedgerStep::Open { plan, .. } => s.place(plan) == b," "LedgerStep::Open { plan, .. } => false,"
run "OTHERS spec: closed documents of B" "LedgerStep::ClosePipeline { pipeline } => in_b(s, pipeline, b)," "LedgerStep::ClosePipeline { pipeline } => false,"
run "OTHERS spec: closed event loops of B" "LedgerStep::CloseSender { sender } => hosts_b(r, sender, b)," "LedgerStep::CloseSender { sender } => false,"
run "OTHERS spec: closed channels of B" "&& (#[trigger] r.states[i].issued[k]).scope == scope && r.states[i].issued[k].partition == b," "&& (#[trigger] r.states[i].issued[k]).scope == scope && false,"
run "OTHERS spec: requests of B by others" "Act::Ask { stamp, .. } => stamp.partition == b," "Act::Ask { stamp, .. } => false,"
run "OTHERS spec: split setting off" "empty_ledger::<L, P, N, W, B, S>(true), issued" "empty_ledger::<L, P, N, W, B, S>(false), issued"
run "OTHERS spec: opaque partitions" "{ b.1 is Some && b.2 is Some }" "{ true }"
run "OTHERS spec: page around a new document of B closes" "            (step is Open ==> r.states[j].ledger.place(step->Open_plan) == b) ==> {" "            true ==> {"
run "OTHERS spec: ids of the constellation used again" "            made_ids_are_new(r.states[i].ledger, r.states[j].ledger, step, ns),
" ""
run "OTHERS spec: ids of B's script may be of others" "            && (s.senders.namespaces.contains_key(ns(pipeline)) ==> hosts_b(r, s.senders.namespaces[ns(pipeline)], b))," "            ,"
run "OTHERS spec: witness: only the constellation makes ids for iframes" "LedgerStep::Open { pipeline, plan, .. } => w.ledger.senders.namespaces.contains_key(ns(pipeline)) ==> {" "LedgerStep::Open { pipeline, plan, .. } => !w.ledger.senders.namespaces.contains_key(ns(pipeline)) && {"
run "OTHERS spec: witness: B reads the entry of A" "Out::<int, int, u8, int>::Value(Some(9))" "Out::<int, int, u8, int>::Value(Some(1))"
wait
for i in $(seq $N); do cat $T/$i.out; done | tee $T/all
echo "$(grep -c ^killed: $T/all) killed, $(grep -c ^SURVIVED: $T/all) survived, $(grep -cE '^(BAD|FAILED|[A-Z]\w*Error)' $T/all) unusable, of $((N-1)) variants"
! grep -qvE '^(ok|killed): ' $T/all
