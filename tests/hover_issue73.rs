//! Regression test for issue #73: Bruster's `hover` reaches JavaScript
//! `mouseenter` handlers but applies no CSS `:hover` state.
//!
//! Run (Linux): `xvfb-run cargo test --test hover_issue73 -- --nocapture`
//! with WebKitGTK 4.1 available (see `tests/common/mod.rs`).

mod common;

use serde_json::json;

use common::{Browser, GatedPage};

const PAGE: &str = r##"<html><head><title>issue 73 hover</title><style>
#hint { visibility: hidden; }
#target:hover + #hint { visibility: visible; }
#target:hover { outline: 3px solid red; }
</style></head><body>
<button id="target">Target</button><span id="hint">CSS hint</span>
<div id="jshov">js hover me</div>
<p id="log">none</p>
<script>
window.__events = [];
document.getElementById('target').addEventListener('mouseenter', e => {
  window.__events.push('mouseenter:trusted=' + e.isTrusted);
});
document.getElementById('jshov').addEventListener('mouseover', e => {
  document.getElementById('log').textContent = 'mouseover:trusted=' + e.isTrusted;
});
</script>
</body></html>"##;

#[test]
fn hover_runs_js_handler_but_not_css_only_hover() {
    let mut b = Browser::spawn();
    let mut page = GatedPage::new(PAGE);
    b.open(&page.url);
    page.release();

    // Before: CSS-only hint is hidden, nothing is hovered.
    assert_eq!(
        b.ok(
            "eval",
            json!({ "expression": "document.getElementById('target').matches(':hover')" })
        ),
        false
    );
    assert_eq!(
        b.ok(
            "eval",
            json!({ "expression": "getComputedStyle(document.getElementById('hint')).visibility" })
        ),
        "hidden"
    );

    // JS half: the mouseenter handler runs, with a synthetic (untrusted) event.
    b.ok("hover", json!({ "selector": "#target" }));
    assert_eq!(
        b.ok("eval", json!({ "expression": "window.__events" })),
        json!(["mouseenter:trusted=false"])
    );

    // CSS half (the documented limitation in issue #73): no real pointer
    // moved, so `:hover` never matches and the hint stays hidden. If
    // Bruster ever gains trusted pointer input, this flips to
    // `true`/`"visible"` and the docs in docs/reference.md must change too.
    assert_eq!(
        b.ok(
            "eval",
            json!({ "expression": "document.getElementById('target').matches(':hover')" })
        ),
        false,
        "CSS :hover must not match after synthetic hover (issue #73)"
    );
    assert_eq!(
        b.ok(
            "eval",
            json!({ "expression": "getComputedStyle(document.getElementById('hint')).visibility" })
        ),
        "hidden",
        "CSS-only hint must stay hidden after synthetic hover (issue #73)"
    );
    assert_eq!(
        b.ok("eval", json!({ "expression": "getComputedStyle(document.getElementById('target')).outlineStyle" })),
        "none"
    );

    // Control: a plain JavaScript hover effect does work.
    b.ok("hover", json!({ "selector": "#jshov" }));
    assert_eq!(
        b.ok("text", json!({ "selector": "#log" })),
        "mouseover:trusted=false"
    );
}
