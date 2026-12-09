---
section: added
---
- **A view in the room between a text area's lines**: `EditorHandle::line_rect(line)` is the box a line takes in the window, the room its `LineInset` gives it included, wherever the area is scrolled. A view kept over the text area (a table, a picture) is placed in a line's room from `on_drawn`, which hears of each scroll, and takes its own clicks.
