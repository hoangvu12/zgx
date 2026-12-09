---
section: fixed
---
- **A wrapping text area says where its rows are as it draws them**: `EditorHandle::range_boxes`, `text_area` and the input method's area lay the frame out before they read it, so asked from `on_drawn` (before the frame lays the lines out) a wrapped line no longer comes back a glyph per row, or as one unwrapped row at the corner.
