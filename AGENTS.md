# Verse UI conventions

All app-owned popups and transient messages must follow the shared floating style.
Use `src/floating.rs` for caret/trigger anchoring, quiet controls and query fields;
use `gpui_component::floating::surface()` and its palette tokens for surfaces.
The manuscript search badge is the reference: translucent Rosewood raised surface, a soft thin
border, theme-aware foregrounds, rounded corners, compact system typography, and minimal visual weight.

Float overlays above the page without reflow. Anchor writing tools near the
caret and menus near their trigger; snap inside the window. Do not introduce
full-width popup bars, black search boxes, heavy shadows, or dimming backdrops.
Size the surface to its content and scroll long lists. Preserve keyboard
navigation, Escape/C-g dismissal where appropriate, outside-click dismissal,
and return focus to the originating writing area. Important storage/recovery
messages remain visible and actionable, using compact floating messages.
