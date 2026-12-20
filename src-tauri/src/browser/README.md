# WebView2 integration

Each live tab owns one WebView2 controller. Create, display and clear browser data on worker threads outside the UI event loop. Remote content has no desktop capabilities. The local toolbar is the only webview allowed to call the desktop dispatcher.

The [layout probe](../../../tests/fixtures/dual.html) moves a live synthetic page between hosts and compares its draft with a fresh document. A controller has one layout rectangle. A scaled copy cannot make the page use a second responsive layout. Separate documents have independent in-memory drafts.

Temporary conversations support live moves and companion swaps. Never recreate a temporary tab from its URL. Keep conversation titles in memory and exclude them from logs.
