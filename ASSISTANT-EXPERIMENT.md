# Assistant bridge experiment

Stable master checkpoint: f42d0ef. Work stays on experiment/assistant-bridge;
no automatic merge. The installed production Verse app remains unchanged.

First vertical slice: an explicit writing task sent to an installed Codex or
Claude Code CLI using its existing sign-in. The writer chooses the current line,
selected passage, or entire draft. No automatic background requests. Commentary
stays in a shared floating panel; alternatives are explicitly saved as scratches
and opened in the existing comparison view. No generated text directly changes
the manuscript.

Each request runs in a new temporary directory, supplies writing through stdin,
uses structured JSON output, and has cancellation, a deadline and output limits.
Claude runs in safe mode with built-in tools and MCP disabled; Codex ignores user
config, runs read-only with shell execution and web search disabled. These
are provider CLI controls, not a new OS security boundary. Organization-managed
provider policies still apply. No permission bypass flags or automatic sign-ins.
The CLI may use a subscription or metered credentials already configured by the
user. The Ask button is the explicit send action; no private writing is used in
protocol smoke tests.

The test app has a separate bundle ID and library. Collection retrieval, a
persistent chat, remote job control, and additional providers are deferred until
this request → scratch comparison workflow has been evaluated.

## Trying it

Build with `scripts/bundle-assistant-test-macos.sh`. The bundle is
`target/Verse Assistant Test.app`, with ID `studio.verse.assistant-test` and an
isolated library at `~/Library/Application Support/Verse Assistant Test/library.json`.
The experiment feature ignores `VERSE_LIBRARY`; workflow-test paths retain their
existing compile-time precedence. The installed test library contains synthetic
writing only. It is not synchronized with the stable library.

Place the cursor on a nonempty manuscript line, or select a passage, and press
Command+Option+J (File → Ask an assistant). Select Codex or Claude Code. The scope
control toggles the chosen passage versus the whole draft; View shows the exact
passage. Enter a specific task and click Send task or press Command+Return.
Escape/Control+G and outside clicks dismiss and cancel the request. Editing the
task, changing provider or changing scope invalidates its previous result. Cancel
task keeps the tool open. Requests have a three-minute deadline.

Commentary stays separate. Compare as scratch saves a proposed alternative and
opens side-by-side comparison; only the existing Keep command adopts it, with
history and undo. Changed manuscript snapshots cannot accept a stale result.
Custom pronunciation overrides and performance/chord metadata are not sent in
this first slice; dictionary estimates accompany only the chosen text. Large
passages/tasks and malformed or excessive output are rejected.

## Validation

130 offline tests pass, including exact Unicode scope, response validation,
command restrictions, redacted process failures, cancellation and timeouts. Both
opt-in live CLI tests passed with synthetic spelling text. Native tests verified
Codex and Claude Code requests, whole-draft scope, keyboard submission,
Escape/Control+G dismissal, and opening a Codex proposal in scratch comparison
without changing the source. Stable Verse's installed executable still matches
its master bundle. No source merge or push.

CLI adapters were checked against local help for Codex 0.169.0 and Claude Code
2.1.325. Official Codex configuration guidance:
https://learn.chatgpt.com/docs/config-file/config-basic
These interfaces can change; provider errors remain visible and retryable.
