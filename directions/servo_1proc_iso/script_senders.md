# Other channels of a script thread: what could it do to other sites
(authored by agents)

Question: a compromised script thread sends anything on the channels it holds. What reaches another site? Channels to the constellation, network and storage: other pages here. Code: `script_scope.rs` in the constellation, branch `oak-1proc-iso`.

## Fix
- before: every script thread held the original sender of each thread below, and ids in messages are small consecutive numbers
- now each event loop, and each worker manager, gets senders that drop messages about what is not its own
    - own: pipelines that the constellation placed there; image keys, font keys, canvases and WebGL contexts that were made for it
    - matches without wildcard over messages, so a new message must be considered (2D canvas commands: one wildcard, for those that name only their canvas)
- plain Rust, tested, not verified

| Channel | Possible before | Now |
|---|---|---|
| 2D canvas | read, draw on, delete any canvas of any site | own canvases and image keys |
| WebGL | read pixels of, change, delete any context; stop the thread | own contexts and image keys |
| paint | blank or replace any document, delete or replace images and fonts, scroll others | own pipelines, images, fonts |
| embedder | title, icon, dialogs, clipboard, position of any tab; messages of other threads | tabs with a document of this loop; title, icon and load status only if it had the top one |
| fonts | stop the thread | refused |
| time profiler | ask for times with URLs of all pages, stop | only report |
| memory profiler | list all open URLs | earlier: only for internal pages |
| devtools | log and change what is shown for any document | own documents |
| WebGPU | sandboxed document shared a GPU thread with its URL's site; stop | separate thread; own image keys |
| bluetooth | stop the thread | refused |

- attack tests (`site_isolation.rs`, split preference on and off): canvas, WebGL, title, blank document. With the checks disabled each attack works. Fonts, profilers other than memory, devtools, WebGPU, bluetooth: by reading only
- a test that deletes images passes, but passes without the checks, too, so it shows nothing

## Open
- paint
    - contents of display lists are not checked: a document could show another one of the same window as if embedded, or an image by its key. Script cannot read the pixels, but the user could be fooled
    - a frame can be requested for any window
- embedder
    - a loop that once had a document in a tab can still set title and icon, open dialogs and so on there, after the tab went to another site
    - an iframe can open dialogs and ask for permissions in the name of the tab
    - script itself asks for permission before it reads the position or the clipboard, so a compromised one can skip that
- WebGPU: object ids unchecked, among loops that share a GPU thread (one site in one group of tabs)
- WebXR: registry channel not limited; ids of layer managers unchecked
- bluetooth: ids of devices, services and values unchecked, so one site could use a device that the user allowed for another (off by default)
- devtools: names of actors (debugger objects, frame rate) unchecked
- fonts: which system fonts exist is visible to all, as to ordinary pages
- service worker manager: its own channel to the constellation still names its origin itself
- no limits on amounts: a script thread can use up memory, ids or GPU time of the shared threads
- not looked at: media backend, GL context for video, hang monitor, multiprocess mode
- memory safety of the shared threads against malformed input is assumed (shader compiler, GPU drivers, image and font decoders are partly C or C++)
