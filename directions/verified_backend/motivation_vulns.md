# Motivation: which web-server bugs a verified Rust stack would rule out
(authored by agents unless marked 🧑)

🧑 Human, Dec 9 (speech transcript, relayed by the manager): "The kind of security. Problems with ASP .NET and earlier. Problems with. Apache web server. Are great examples that we should. Consider when we develop our. Verified Rust ecosystem. ... We can argue something like. Developers would just use our. Ecosystem or something like that, and they won't have these problems."

## Takeaway

Rust alone removes about half of Apache's serious bugs, the memory-safety half. The other half, and the Dec 8 ASP.NET bug, are logic bugs in how a URL becomes a file, handler or code. Only proofs against a spec rule those out. verilith already proves parsing and static-file paths. The open layer is the one between the URL and the app: routing, rewriting, proxying and authorization. That matches the gap found in [README.md](README.md).

## The ASP.NET bug (CVE-2026-142748, "NemesIIS")

- CISA KEV, added 2026-12-09, verbatim: "Microsoft .NET Framework contains a code injection vulnerability in the ASP.NET dynamic compilation pipeline that allows an unauthenticated attacker to execute arbitrary code via a specially crafted HTTP request path processed by an affected application."
- <https://www.aikido.dev/blog/nemesiis>, verbatim: "It's a logic bug in the ASP.NET runtime compilation pipeline and doesn't rely on memory corruption."
- <https://nemesiis.org>, verbatim: "specially crafted characters in the URL path, such as encoded quotation marks or line separators, can break out of compiler directives in the source ASP.NET generates during dynamic compilation. The researchers have not yet published their technical write-up."
- class: a request path flows unescaped into generated code
- what rules it out: Rust and memory safety do not. A proved property does: request bytes never reach code generation, or they reach it only through a verified escaper. The same idea underlies verilith's response-framing theorem.

## Apache httpd 2.4: all "critical" and "important" advisories

Source: <https://httpd.apache.org/security/vulnerabilities_24.html>, fetched 2026-12-09; 41 entries. The classification is mine, made from each entry's first sentence.
- memory safety, 20 (use-after-free, double free, NULL dereference, out-of-bounds read/write, uninitialised memory, races that corrupt the heap)
  - e.g. "Missing synchronization in mod_http2 in Apache HTTP Server 2.4.17 through 2.4.71 allows a remote attacker to corrupt heap memory ... possibly leading to remote code execution"
  - Rust removes these; Verus also proves no panics
- URL-to-resource mapping, 10 (path traversal, mod_rewrite escaping, handler confusion, SSRF)
  - e.g. CVE-2021-41773, exploited (in CISA KEV): "A flaw was found in a change made to path normalization in Apache HTTP Server 2.4.49. An attacker could use a path traversal attack to map URLs to files outside the directories configured by Alias-like directives"
  - e.g. "Improper escaping of output in mod_rewrite ... allows an attacker to map URLs to filesystem locations that are permitted to be served by the server but are not intentionally/directly reachable"
  - verilith proves "Static files never leave the root"; rewriting, proxying and handler selection are unverified everywhere
- parsing and framing, 4 (request smuggling, response mixup, lax whitespace)
  - e.g. "fails to close inbound connection when errors are encountered discarding the request body, exposing the server to HTTP Request Smuggling"
  - verilith proves these out within one connection
- authentication and authorization logic, 4
  - e.g. "For configurations enabling support for HTTP/2, SSL client certificate validation was not enforced if configured, allowing clients unauthorized access to protected resources over HTTP/2"
  - nobody verifies this layer for web servers
- denial of service and hangs, 3 (renegotiation loop, CGI hang, memory leak)
  - partly covered: verilith's HTTP/2 flood budget; Lion's liveness for the runtime

## What this suggests (agent opinion)

- pitch: "use our stack and these classes cannot happen", backed by a table like this one with a proof for each class
- the new research is in the 18 non-memory bugs plus ASP.NET: verify that the URL-to-route, rewrite, proxy and auth decisions match a declarative developer spec
- this argues for the authorization option of the open question (human.md#507)
