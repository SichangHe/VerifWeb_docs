# Left out or different

## Not rewritten
- `/preview`, `/cdn`, `/3d`, `/og` (and any other path): `index.html` loads the original's own bundle there, so they behave the same and save no memory. Moving to them from the gallery is a full page load, not an in-page switch (no loading spinner on the logo button). Coming back with the browser's back button reloads the gallery, losing its scroll position and unsaved zoom/contrast. Going back to "/" from inside those pages shows the original's gallery, not this one.
- PDF download still loads the original's jsPDF and svg2pdf chunks, on demand.

## Differences
- Ads (Carbon) are never requested; only the placeholder texts are shown.
- Open/close fade animations of menus, popovers, dialog and toasts are missing; toasts cannot be swiped away, do not stack with animation, and have no F6 shortcut.
- Popup placement, hover "safe area", focus guards and ARIA wiring of the original's UI library are approximated (no generated ids, no inert marking of the page behind the dialog).
- A key typed within milliseconds of an edit to the search box can be lost in the original (its value lags behind the address). This version does not reproduce that race.
- Gallery scroll virtualization is reimplemented; row mounting at the edges may differ by a row.
- Hovering straight from one open menu to another trigger opens it here; the original ignores the pointer until the first menu has closed.
