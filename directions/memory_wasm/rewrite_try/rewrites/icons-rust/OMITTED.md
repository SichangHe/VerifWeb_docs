# Left out or different from the original

Routes not implemented (their code chunks are not in the served files). The logo-menu links to them do a full navigation:
- `/preview`
- `/3d`
- `/cdn`
- `/og`

Behavior differences:
- Search input: in the original, a keystroke arriving a few milliseconds after the box is cleared can bring the old query back (the controlled value waits for the router). This is not reproduced. Random seeds 0, 29 and 32 can differ because of it.
- Toasts do not pause their timeout while hovered.
- Menus have no type-ahead.
- Popups are not repositioned when the window is resized.
- Dialog and popup exit animations are missing.
- The catalog loading percentage is not shown.
- The Mastodon instance check approximates the original's top-level-domain validation.

Not included: ads and trackers (the ad slot shows the original's placeholder text).

Never verified against the original:
- Bytes of the downloaded or copied SVG, PNG, JPG and PDF files.
- QR code module pattern.
- Persistence of the share button position after dragging.
- macOS shortcuts (Cmd+K).
- Catalog load failure.
- Browser dark and high-contrast preferences.
