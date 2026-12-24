# Knowingly left out or different in hn-js

Left out
- Analytics and telemetry: Google Analytics page views and events (including the Shift+Cmd+K event), Algolia click/conversion insights, Algolia search telemetry. These are blocked in the harness.
- The "something's gone wrong" error page (React error boundary).
- Algolia client's retry on fallback hosts when `UJ5WYC0L7X-dsn.algolia.net` fails or times out.
- The CSRF header sent with `/popular.json` and `/api/v1/items`, and Algolia's `x-algolia-agent` URL parameter.
- The entry animations of the date picker and small-screen menu (final classes are set at once). Dropdowns get their final enter class at once too.

Different
- The answer cache keeps the last 30 searches; the original keeps all.
- The text of /about, /api, /cool_apps and /help is in `pages.json`, captured from the original's rendered page, loaded on first visit. That file holds the site's text, so it is no longer in this repository; those 4 pages stay empty without it.
- The original's scroll position on first visit of a text page depends on a race in its lazy loading. Here it goes to the top only when coming from another text page.
- The date picker is a reimplementation of react-day-picker: same markup, clicks and hover; its keyboard navigation and focus order are approximated.
- Dropdown ids differ (downshift-N counts differently).
- Query strings with repeated or bare parameters (`?q&q`) may parse differently from the `query-string` library.
