# Knowingly left out or different in guardian-js

Left out: tracking and consent (never visible while the consent window and trackers are blocked)
- Ophan page and click tracking, performance metrics, Sentry error reporting, A/B test setup, ad targeting.
- Everything that waits for the reader's consent choice, which never arrives: Braze messages, the sticky bottom banner, Google One Tap, the "Already visited" counter in localStorage, the privacy-settings link in the footer (stays an empty span, as in the original), the support header from the contributions service, ad slots filled by the commercial script and its `inline1` message.
- AdmiralScript's ad-blocker probe (an off-screen element and a hidden iframe).

Left out: signed-in readers (nobody can sign in on this page)
- The "My account" menu with its notifications; the sign-in link stays.
- Refreshing of sign-in tokens, the benefits lookup (ad-free, hidden support messages) and its cookies.
- Sign-in detection is simplified: two stored tokens with an unexpired access token, without the original's checks of issuer, audience and nonce. Only "Hide"/"Show" on sections depends on it, and it is untested.

Left out: features of the original's code that this page's content does not use
- Video: the "Default" style (seek bar, time, fullscreen), the thin progress bar of "Loop" videos (this page's videos hide it), subtitles (the files on this page are empty; no `<track>` is added, so they are not fetched), expired-video notice.
- YouTube: no player is ever loaded. Without consent the original shows the same waiting placeholder after a click.
- Carousel arrows on card rows (every row fits at desktop width), newsletter sign-up cards in Highlights and their dialog, embedded atom and newsletter iframes, discussion opened by `#comment`.
- The footer's "Thank you" variant for supporters (the block is left out, not replaced).

Different
- The "adapted" low-performance mode (`#adapt`, or slow loads), which postpones less important parts and hides ad placeholders, does not exist.
- Comment counts and support links are fetched or added once; the original revalidates on window focus.
- Unused attributes (`data-link-name` and similar) and unread CSS custom properties are removed.
- "Visible" parts come to life in one step; the original's loading order by priority is not reproduced.
- The promo's Svelte script is rewritten; its laurels, video and button behave as before.
- A video's poster address is chosen once for the width at start (the original may pick another after a resize), and `width`/`height` are not set on the `<video>` once it loads (the style sheet fixes its shape).
- Videos were compared with the original in headless Chrome (autoplay, pause out of view, click, keys, sound button, loop, autoplay preference, reduced motion). The browser's own pause in a background tab followed by resuming is written from the code but was not reproduced.
- The page is a snapshot: build.mjs reads one recorded page. The client-only markup is captured from the original running in a browser (`capture.mjs`), so a changed original needs a new capture.
