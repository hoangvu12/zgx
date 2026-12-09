---
section: added
---
- **A text area styled from the app's model of its lines**: `View::line_styler(|index, line| spans)` (or `EditorHandle::set_line_styler`) styles each line by its index, with no highlighter state to thread through, and `EditorHandle::restyle_lines(range)` asks for those lines again, with their insets and marks, after a change to the model alone. An edit asks for the lines it changes; the lines below keep their styles, moved with them.
