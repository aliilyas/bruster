# Bruster reference

[Getting started](../README.md) ·
[Installation and Docker](https://aliilyas.github.io/bruster/docs/#install) ·
[MCP client setup](https://aliilyas.github.io/bruster/mcp/)

Bruster uses WKWebView on macOS, WebKitGTK on Linux, and WebView2 on Windows
through [wry](https://github.com/tauri-apps/wry). WebView2 is Chromium-based.
Browser runtimes and their helper processes are separate from the Rust controller.

## Run

```sh
bruster [--mcp] [--hidden|--visible] [--quiet] [options]
```

| flag | effect |
|---|---|
| `--mcp` | use the Model Context Protocol on stdio instead of the native protocol. This option also sets `--hidden` |
| `--hidden` / `--visible` | move the windows off-screen / show the windows |
| `--quiet` | send stderr to `/dev/null`. This mutes GL, ALSA, and GTK noise |
| `--viewport WxH` | initial window size, default 1280x800; sides 1–16000, subject to the pixel budget |
| `--user-agent UA` | replace the user agent |
| `--profile DIR` | keep cookies and storage between runs |
| `--proxy URL` | `http://host:port` or `socks5://host:port` |
| `--init-script FILE` | JavaScript that runs in every page before its own scripts |
| `--dark` | persist dark color-scheme for this profile (or the default state); use `light` to reset |
| `--insecure` | ignore TLS errors (Linux only) |
| `--no-images` | do not load images (Linux only) |

### Window and color controls

Native commands and MCP tools `minimize` and `maximize` target the specified `tab`
(or the current tab), return `"minimized"` or `"maximized"`, and persist the requested
window mode. Each mode replaces the previous one. `minimize` hides the native
window (rather than iconifying it); `maximize` restores visibility and maximizes.
In hidden/MCP mode both commands are accepted and saved, but windows stay
off-screen for rendering.

`dark` and `light` persist a color preference independently of window mode and
apply it to all existing tabs, new tabs, and subsequent navigations. The portable
page-level fallback sets the root CSS `color-scheme` (including native controls
and default page colors); it does not emulate `prefers-color-scheme` media queries
or recolor a site's explicit colors. Custom `--init-script` scripts still run.

Preferences are stored outside WebView data. With `--profile PATH`, metadata is
a sibling of the canonical profile directory, named `PATH.bruster-window.json`.
Without a profile, the file is:

- Linux: `$XDG_STATE_HOME/bruster/window.json`, falling back to
  `$HOME/.local/state/bruster/window.json`.
- macOS: `$HOME/Library/Application Support/bruster/window.json`.
- Windows: `%LOCALAPPDATA%/bruster/window.json`.

Settings are profile-wide; the last successful command wins. Missing or malformed
metadata uses defaults, and legacy window-only state files are still accepted.
Persistence failures return protocol errors. OS window-manager changes are not
saved. `close` shuts down the server and all tabs; `close_tab` or closing a window
through the OS closes only that tab. Closing stdin also shuts down the server.

### Linux runtime

`--hidden` and `--mcp` move windows off-screen; WebKitGTK still requires a
display or Xvfb. With no `DISPLAY`, Bruster automatically tries `xvfb-run -a`.
Install WebKitGTK 4.1, Xvfb, and xauth as described in the
[Linux setup guide](https://aliilyas.github.io/bruster/docs/#linux).

Hidden/MCP mode skips the desktop session bus to avoid waiting for unavailable
desktop portals. Set `BRUSTER_USE_SESSION_BUS=1` for desktop session integration
in hidden mode. `--visible` uses the normal session bus.

Linux uses software rendering. Hidden views skip off-screen GTK painting while
remaining mapped for layout, animation, and native screenshots. Set
`BRUSTER_PAINT_HIDDEN=1` to enable those window paints. Hidden mode also defaults
`WEBKIT_DISABLE_DMABUF_RENDERER=1` to avoid an unnecessary graphics transport
probe; an explicitly supplied value (including `0`) takes precedence.

Automatic Xvfb launches disable GLX. `BRUSTER_XVFB_ARGS` overrides the server
arguments (default: `-screen 0 1280x1024x24 -nolisten tcp -extension GLX`). Set
`BRUSTER_NO_XVFB=1` to prevent automatic Xvfb startup.

### Performance diagnostics

Set `BRUSTER_TRACE_PERF=1` to write startup and screenshot stage timings to
stderr. Startup separates event-loop, window, WebContext and WebView construction;
Linux/macOS screenshots separate native capture from PNG conversion/encoding.
These spans
can overlap (pixel conversion is part of PNG time). Leave tracing off for latency
comparisons, and omit `--quiet` when collecting diagnostics.

Keep one process running for a sequence of operations to amortize startup. Reuse
snapshot refs, scope snapshots with `selector`/`max`, and use `fill_form` for
multiple fields. `navigate` with `until: "dom"` can finish earlier when the task
only needs parsed HTML; use `load` or `idle` when those later milestones matter.

## UI tests

Run line-oriented `.bru` files with the built-in test runner.
The [UI testing guide](https://aliilyas.github.io/bruster/testing/) introduces
the workflow and includes a runnable example.

```sh
bruster test login.bru checkout.bru
bruster test tests/*.bru --base-url http://localhost:3000 --visible
bruster test --help
```

The shell expands `*.bru`; pass individual files on shells without glob expansion.
Start your application's HTTP server before running tests. Linux uses the same
display/Xvfb setup as browser automation. These commands are available in source
builds containing the test runner; older release binaries may not include them.

### File syntax

```text
# Comments start with # outside quoted strings.
base_url "http://localhost:3000"
timeout 5000

before_each
  navigate "/login"
end

test "opens the dashboard"
  fill "#email" "tester@example.com"
  fill "#password" "test-password"
  click "button[type=submit]"
  expect url "/dashboard"
  expect text "h1" "Dashboard"
  screenshot "dashboard.png"
end
```

Each command occupies one line. Indentation is optional. Strings must use double
quotes, with JSON escapes such as `\"`, `\\`, and `\n`. Quote CSS selectors so
their `#` is not interpreted as a comment. UTF-8, CRLF, and a leading UTF-8 BOM
are supported. Test names must be nonempty and unique within a file.

Each file can have one `base_url`, one `timeout`, and one `before_each` block.
These apply to every test in the file. `before_each` runs in each test's fresh
browser, immediately before its steps. Blocks end with `end`; nested and empty
blocks are rejected. All files are parsed and URLs validated before any browser
starts. Syntax errors include the file and line number.

`navigate` and `expect url` resolve relative URLs against `base_url` using normal
URL rules: `/login` starts at the origin root; `login` is relative to the base
path. Absolute HTTP(S) URLs work without a base. CLI values override file settings.

### Test options

| option | effect |
|---|---|
| `--base-url URL` | override the base URL in every file |
| `--timeout MS` | override the per-step deadline; default 5000 ms, range 1–3600000 |
| `--output DIR` | report parent directory; default `bruster-results` |
| `--visible` | show browser windows; default is off-screen |
| `--viewport WxH` | initial viewport, default 1280x800 |
| `--help`, `-h` | print syntax and options without starting a browser |

### Actions and assertions

| command | meaning |
|---|---|
| `navigate "URL"` | navigate and wait for load |
| `click "selector"`, `hover "selector"` | interact with an element |
| `fill "selector" "value"` | replace an input's contents |
| `type "selector" "text"` | type additional text |
| `press "key"`, `press "selector" "key"` | press a key on the focused or selected element |
| `select "selector" "value"` | select an option by value or text |
| `check "selector"`, `uncheck "selector"` | set a checkbox's state |
| `upload "selector" "file"` | upload one file; relative paths are relative to the `.bru` file |
| `screenshot "filename.png"` | save a viewport screenshot in this test's artifact directory |
| `eval "JavaScript"` | execute JavaScript once, awaiting a returned promise |
| `reload`, `back`, `forward` | navigate browser history |
| `expect visible "selector"` | wait for an element to be visible |
| `expect hidden "selector"` | wait for an element to be hidden or absent |
| `expect attached "selector"` | wait for an element to exist in the document |
| `expect text "selector" "value"` | exact match against whitespace-normalized element text |
| `expect contains "selector" "value"` | substring match against that text |
| `expect title "value"` | exact page title |
| `expect url "URL"` | exact URL, resolved against the base URL when relative |
| `expect url_contains "value"` | substring match against the current URL |
| `expect count "selector" 3` | exact matching-element count; zero is allowed |
| `expect attr "selector" "name" "value"` | exact attribute string |
| `expect js "expression"` | expression must evaluate to the boolean `true` |

Assertions retry observations until the step deadline, including when an element
has not appeared yet. `expect js` expressions should be side-effect free because
they can run more than once. Actions run once and use Bruster's existing
actionability waits. A failed step stops its test; later tests still run. Entire
tests are not retried automatically.

Steps have bounded response waits, browser startup has a 30-second deadline, and
shutdown has a 5-second deadline. Diagnostic capture has separate, short deadlines
so a failed test can still produce evidence. Fresh processes and profiles isolate
cookies, storage, and page state between tests.

### Results and example

Each invocation creates a unique subdirectory of `--output`. `results.json`
contains pass/fail totals, test names, source files/lines, step durations, errors,
and artifact paths. Each test has a `test-NNN/` directory with `stderr.log` and
any requested screenshots. On failure the runner also attempts `failure.png`,
`snapshot.json`, and `console.json`; capture failures are recorded separately
without replacing the original error. Temporary browser profiles are cleaned up
after each test. Screenshot filenames are relative to that test's artifact
directory; subdirectories are allowed, absolute paths and `..` are rejected.

Exit codes: **0** for all tests passed, **1** for test/browser failures, **2** for
invalid CLI/files or report setup/write errors. Existing run directories are not
overwritten.

Try the included example from a source checkout. In one terminal:

```sh
python3 -m http.server 8000 --directory examples/testing
```

In another:

```sh
bruster test examples/testing/greeting.bru
```

The DSL saves test-authoring and debugging work through reusable setup, assertions,
and diagnostics. It does not make the browser engine faster or change the native
webview and synthetic-input limitations. This initial grammar is intentionally
small: use `eval` and `expect js` for application-specific checks, or the JSON-lines
API with your own language when you need loops and general-purpose control flow.

## MCP

With `--mcp`, every native method becomes an MCP tool. Screenshots return as
image content and page events as notifications. See the
[client setup guide](https://aliilyas.github.io/bruster/mcp/) for configurations.

Clients that support MCP bundles can use
[`bruster-0.3.2.mcpb`](https://github.com/aliilyas/bruster/releases/download/v0.3.2/bruster-0.3.2.mcpb).
It contains executables for all five OS/CPU combinations. Linux still needs
WebKitGTK 4.1 and a display or Xvfb; Windows needs WebView2. The official MCP
Registry name is `io.github.aliilyas/bruster`; [server.json](../server.json) pins
the bundle and its SHA-256 hash.

## Protocol

One JSON object per line, in both directions. Responses carry the request's `id`
and either `result` or `error`; page events share stdout. Wait for the matching
response before sending a dependent request. Keep stdin open for the session.

Elements are addressed by `{"selector": "css"}` or by `{"ref": "eN"}` from the
last `snapshot`/`find`. With `format: "text"`, a snapshot returns one line per
element:

```text
https://example.com/
Example Domain
e1 heading "Example Domain"
e2 text "This domain is for use in..."
e3 link "Learn more" href=https://iana.org/help/example-domains
```

Same-origin hrefs lose the origin in the text format. Alert and prompt dialogs
never block. Bruster answers them as the current `dialog` setting specifies and
reports them as `dialog` events. `beforeunload` handlers are disarmed.

Calls routed through the page runtime (`eval`, `url`, `title`, `snapshot`,
interactions, and other DOM tools) have an outer `request_timeout` in milliseconds,
defaulting to at least 30000 ms (or the requested `timeout`/`time` plus 5000 ms,
whichever is longer). This deadline includes time spent waiting for navigation.
Set it explicitly for unusually long operations.

A timeout or MCP cancellation removes queued work and stops cooperative runtime
waits, actionability checks and delayed typing. Arbitrary JavaScript supplied to
`eval` cannot be interrupted safely; an infinite loop can make a web process
unresponsive and may require restarting Bruster. Late replies are discarded.
Navigation uses its own `timeout`. Screenshots also accept `request_timeout`,
including time queued, geometry measurement and native capture (default 30000 ms).
Native screenshot cancellation is best-effort; its concurrency slot remains held
until native completion, including after a timeout or tab close.
MCP represents null results as the text `null`.

### Memory budgets

- Stdin records are limited to **8 MiB**, including the newline. Oversized records
  are drained through the newline so the next request remains readable.
- At most **128** browser requests are admitted, with a **64 MiB** accounting
  budget for request data (four times wire bytes, plus upload expansion). Excess
  requests receive a capacity error; retry after outstanding work completes.
  Use distinct IDs for concurrent native requests. These limits cover queued
  event-loop messages as well as pending page work; they are not a total-browser
  RAM limit.
- Screenshots run **one per tab, at most two globally**. Each is limited to
  **25,165,824 physical pixels** (24 × 1024²), accounting for backing scale and
  full-document width. Full-page height is capped at 16000 CSS pixels before
  choosing the native capture path. Oversized captures fail instead of allocating
  an unbounded surface. Clips must fit inside the viewport. `resize` and the CLI
  viewport use the same dimension/pixel validation.
- Screenshot `path` avoids base64 and inline JSON. Linux streams PNG directly to
  the file; Windows copies the native encoded stream in blocks. Large Linux
  captures use Cairo encoding without constructing another full RGB buffer.
- Uploads accept at most **32 regular files / 16 MiB total**. Rust encodes bounded
  blocks and shares immutable retry data; the page decodes base64 in blocks.
- Each injected runtime retains at most **500 network entries / 2 MiB** of
  accounted metadata and body text. Headers and URLs are capped at 4096 code
  units; capture uses at most **four readers**, each with a **five-second** deadline.
  `network({clear:true})` cancels those cloned readers and clears XHR log state.
  The page's original fetch/XHR is unaffected. `network({bodies:false})` selects
  metadata-only logging; `bodies:true` restores capture for future responses.
  `body_skipped`, `body_truncated` and `truncated` flag incomplete diagnostics.
- Console history is capped at **500 × 1000 code units**, with bounded-depth/item
  formatting that avoids application getters and `toJSON`. V8's built-in stack
  accessor is used only with plain error fields and no custom stack formatter.
  Dialog history is capped at **100 entries / 128 KiB**; messages are limited to
  1000 code units. Once full,
  the last dialog records `dropped` and additional dialog events are suppressed.
  Clearing history restores admission. Browser-native console retention is
  separate from these instrumentation budgets.

## API

These methods are available through JSON lines and MCP. A target is a CSS
`selector` or snapshot `ref`. Include `tab` to address a particular tab where
supported.

| method | params | result |
|---|---|---|
| `navigate` | `url`, `until?` (`load` default, `dom`, `idle`), `timeout?` ms (default 30000) | `{tab, url}` on load/DOM/idle, or a failure on timeout, DNS/error, or download (Linux) |
| `reload` `back` `forward` | none | `{url}`, or `null` if there is nowhere to go |
| `url` `title` | none | string |
| `eval` | `expression` | JSON value. Promises are awaited. Compiled as a script |
| `snapshot` | `selector?`, `max?` (1000), `boxes?`, `format?` (native default `json`, MCP default `text`) | `{url,title,elements[],truncated?}` or text lines |
| `find` | `text?` or `regex?` + snapshot params | filtered snapshot |
| `screenshot` | `path?`, `full?`, `clip?` `{x,y,width,height}`, `request_timeout?` | `{path,bytes}` or `{png_base64}`. Full pages are capped at 16000 CSS px and the physical pixel budget |
| `rect` | target | `{x,y,width,height}` viewport-relative |
| `click` | target or `x,y`; `force?`, `timeout?` | `null` |
| `hover` | target | `null` |
| `fill` | target, `value` | `null` |
| `fill_form` | `fields: [{selector\|ref, value}]` | `null` (checkboxes bool, selects string/array) |
| `type` | target, `text`, `delay?`, `submit?` | `null` |
| `press` | target?, `key` (`Enter`, `Control+a`) | `null` |
| `select` | target, `value` | selected values |
| `check` | target, `checked?` | bool |
| `drag` | `from` target, `to` target | `null` |
| `upload` | target, `paths[]` | file names set on the input |
| `scroll` | target or `x,y` deltas | `{x,y}` current position |
| `resize` | `width`, `height` (1 to 16000) | `{width,height}` |
| `text` `html` | target | string |
| `attr` | target, `name` | string or null |
| `count` | `selector` | number |
| `wait_for` | `selector`/`ref` + `state?` (visible, attached, hidden), `text`, `textGone`, `url`, `idle`, `time` ms; `timeout?` ms | `null` |
| `network` | `clear?`, `bodies?` (true) | fetch/XHR entries with index, method and status where available, plus resource timing entries |
| `network_request` | `index` | one entry with `req_headers`, `res_headers`, and `body` (up to 16,384 UTF-16 code units) |
| `console` | `clear?` | `[{level,text,ms}]` console output and uncaught errors |
| `dialog` | `accept?`, `text?`, `clear?` | dialogs seen. Sets the answer for the next dialogs |
| `cookies` | none | list |
| `set_cookie` | `name`, `value`, `domain?`, `path?` (`/`) | `null` |
| `new_tab` | `url?`, `timeout?` ms (default 30000) | `{tab}`, or `{tab,url}` after load; does not switch the current tab |
| `tabs` | none | `[{tab,url,current}]` |
| `switch_tab` | `tab` | `null` |
| `close_tab` | (uses `tab`) | `null`; closing the last tab is rejected (use `close`) |
| `close` | none | exits |

## Events

`ready`, `navigating`, `load`, `tab_opened`, `tab_closed`, `dialog` (`type`, `message`, `accept`), `tls_error` (Linux), `load_failed`, and `download` (Linux).

## Limits

- Input uses synthetic DOM events (`isTrusted` is false). You do not get `:hover` styles, native `<select>` popups, or OS-level shortcuts.
- Hover illustrates the split: `hover` dispatches `pointerover`/`mouseover`/`mouseenter`, so a JavaScript handler runs — assert its effect (text, class, state) in Bruster. No real pointer moves, so CSS-only state such as `#target:hover + #hint { visibility: visible; }` never applies and the hint stays hidden; assert that in a full browser (for example Playwright), checking visibility before the pointer enters, while it rests on the control, and after it leaves. If the check needs an external desktop, serve the page at a URL it can reach. Pinned by `tests/hover_issue73.rs`.
- Network and console logs are patched in the page and reset on navigation. Network entries for fetch/XHR include status and an index; other resources use performance timings and may lack status or method. The document request is not included. Logs contain no request bodies. Use `--proxy` for real interception.
- Fetch body prefixes become available when the limit is reached, the response ends or the capture deadline expires. Binary content types and captures beyond the reader/text budgets are skipped. On WebKitGTK 2.52.0–2.52.6, a [streaming compatibility fallback](../benchmarks/optimizations.md#webkitgtk-streaming-compatibility) uses ordinary readers; fetch-response BYOB readers are unavailable.
- Cross-origin iframes are out of reach. Same-origin iframes and open shadow roots work.
- Use HTTP(S) URLs for navigation. `data:` and `file:` URLs are unsupported; serve local pages over localhost instead.
- bruster does not intercept native file choosers. Use `upload` instead of a click on a file input.
- Without `--profile`, cookies and storage last for one session.
- Full-page screenshots are capped at 16000 px. On macOS, very tall pages can be cut when they are higher than the screen.
- WebKitGTK screenshots capture page content without non-overlay scrollbars, so their width can be narrower than the window viewport.
- On Windows (WebView2), `screenshot` has no `clip`. `--quiet` does nothing. The Linux-only flags have no effect.
- With `--hidden`, WebKit timer throttling can make `setTimeout`-driven pages slow. macOS WKWebView suspends animation frames in off-screen windows; use `--visible` for animation-driven workflows.
