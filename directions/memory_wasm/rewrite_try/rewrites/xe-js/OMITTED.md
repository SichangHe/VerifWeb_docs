# Left out or different in xe-js

Left out on purpose

- Trackers and their storage (Google Tag Manager, Amplitude, HubSpot, Cloudflare, Sentry, the captcha's analytics aside). The cookie
  choice is saved, but there is nothing for it to switch on.
- JSON-LD and other scripts in the served head.
- The loading bar Next.js shows while it changes pages.
- Other languages: only the English page is rewritten; the language menu's links leave the page as before.

Different

- Menus, dialogs, the currency lists and the narrow layout are markup captured from the running original, so they show what the
  server's content management system held on the day of capture.
- The converted page is the captured one, filled anew per currency pair from the same server answers. Sections that are not
  about the pair stay as captured; a section the server adds or reorders would not be followed. On it only the title changes in the
  head (the original also updates the description and canonical link).
- The year chart is drawn by this code instead of the charting library: same data and look, but tick positions, the tooltip's place
  and the draw-in animation can differ.
- Popups open and close without the library's fade and zoom-out; dialogs keep the Tab key inside but do not mark the page behind
  them inert. Where neither side of its button has room for a list, the side with more of it in view is taken.
- The library keeps the parts of a converted page mounted when only the pair or amount changes. Here they are rebuilt, and only
  which tab, list or question is open is carried over.
- On the converted page, an amount typed into the receiving field makes the two amounts lower each other by a cent or so about
  twice a second until they agree: in the original the two fields' updates feed each other and both cut to two places. This is
  reproduced, but how far it has got at a given moment depends on how long each round takes to draw, in both versions, so a run
  that types there can show different amounts.
- The money transfer form that "Convert" leads to from the start page (and other links to /currencyconverter/) is done for
  typing amounts, choosing the country and both currencies, the send rate note, the Total panel and "Get started". Left out of
  it: choosing another way of paying, the fee's own note, the special-rate banner some pairs get (for example USD to MXN), the
  large-amount strip, and the unsupported-country notice. Its error note has a plain icon, and its currency symbols are the
  converter's. It writes a random visitor id to local storage as the original does, so that key differs between any two runs.
- The reviews carousel turns every six seconds from the moment its texts arrive, which is sooner here than in the original, and
  likewise the live table's countdown: at a given moment either can show a different review or number.
- The turning globe starts as soon as the page has loaded, while the original starts it once its scripts have run, so at any one
  moment the currency labels on it can sit elsewhere. Which labels are showing and where is timing-dependent in both.
- The button layout under the converter is an experiment of the site's (three layouts, picked at random and kept in a cookie). All
  three are built; the original also keeps the buttons invisible until its script has picked one, which is left out.
- The currency search ranks as the original's library does, re-written; ties in unusual queries may order differently.
- The rate-alert form: the address check is a shorter rule than the original's library. The messages after sending (success or
  refusal) could not be captured (the captcha cannot be solved by a test) and are put together from the form's own parts.
- Numbers are formatted for English only, as the rewritten page is English.
- Speed changes what a quick visitor or test sees. The travel-alert card comes 3.2 seconds after going to the money transfer form in
  both versions (measured), but the original is still loading for most of that time, while here the form is ready at once. A run
  that presses something right away can catch the card still sliding up here, with its button below the window's edge, and already
  in place in the original (practice runs 56 at step 23 and 115 at step 7).

Differences in the last final check (seeds 200 to 219), not fixed

- 213: Tab and Enter in the open "Platform" menu open its link in the original; here nothing happens.
- 202, 206, 211: the travel-alert card, as described above.
- 208: two amounts that keep lowering each other, as described above; the original also differs from itself.

Not checked against the original

- Sending the rate-alert form, and anything behind a solved captcha.
- Visitors from other countries (the server decides the country note, the crypto partner and the consent rules).
