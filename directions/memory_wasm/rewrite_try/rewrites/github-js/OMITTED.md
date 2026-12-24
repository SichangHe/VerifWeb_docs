# Left out or different in the github rewrite

Scope is the one page, signed out. Items are things the original does that this rewrite does not do, or does differently.

## Left out on purpose

- Analytics, telemetry and error reporting, and the attributes that feed them.
- Preloading of script chunks that only the original's own code needs.
- The Android app-install banner: Chrome on Android may offer the GitHub app through `beforeinstallprompt`, and the original then draws its own banner for it.
- Turbo and React in-page navigation: links to other pages are ordinary links, so the browser loads them in full, and nothing is fetched on hover before a click. Only the "Code" tab, which leads to this very page, keeps the page as it is, as the original does. The repository's own name, above the tabs and under them, reloads it; what the original does there was not established.
- The README tabs' texts (`/react/react/overview-files/main`): the original asks for them right after loading, the rewrite when a tab is first chosen.

## Differences in behaviour

- Hovercards need the server's `x-html-safe` header, as in the original, but its value is not matched against the page's nonce: a static page has no fresh nonce. The recording does not keep the header, so under the harness neither version shows a card.
- "Toggle focused pane" (Mod+F6) is listed in the shortcut help but does nothing: it moves between panes that this page does not have.
- Overlays, dialogs and tooltips are placed by rules read from the original, not by its component library. Focus order inside them, and placement at unusual window sizes, may differ.
- The branch list and "Go to file" results are drawn and scrolled by simpler code than the original's virtual lists.
- "Go to file" runs the original's own search worker, the one script of the site that the rewrite runs as it is. Its oddities come with it: a query that extends the last answered one is searched only among that answer's files, and a worker still busy when the next letter arrives is thrown away. So the order of equally good matches, and whether a short query like "v19" finds anything, depend on how fast the typing and the machine are, in the original as here.
- The outline, search, branch and Code menus handle the arrow keys, Enter, Escape and Tab; other keys of the component library (Home, End, type-ahead) are only partly there.
- Choosing a README tab for the first time while scrolled down sometimes jumps up in the original (while the new text loads, or to the very top for "MIT license") and sometimes does not, from the same scroll position; the rewrite always stays.
- The original's scripts set the cookies `_octo`, `cpu_bucket`, `preferred_color_mode` and `tz`, for the server and for analytics. The rewrite sets none of them; the cookie choice (`GHCC`) is saved the same way.
- The header's "Appearance settings" button opens its dialog on the first press. The original can ignore a press that comes before the dialog's code has arrived, which it starts to fetch when the pointer or focus gets there: a first tap, or a quick press on a slow line.

## Still differing in recorded runs (causes not found, except the first)

- Run 54: two equally good "Go to file" matches come in the other order (the timing effect above).
- Run 79: "readme" typed into "Go to file" shows no result list; the original shows one.
- Run 202: typing into a half-hidden "Go to file" field leaves the window 7px further down than the original.
- Run 214: one long row of the checks dialog wraps differently.
- Run 306, the one difference in the last final check: the branch search lists extra results.

## Kept on purpose, although odd

- A second change of README tab on one page view ends in "Unable to load page." (the original does this).
- The branch button takes the tag icon and the name "main tag" after the Tags list was looked at.
- `/recently-touched-branches` is asked for although its answer is always empty when signed out.
