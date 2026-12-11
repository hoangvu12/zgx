---
section: performance
---
- **A canvas changed after a pan repaints only the change** (zgx-gpu): a panned raster (`canvas_view`) whose drawing changes rasterizes the changed part in the coordinates it was drawn in, as it does before any pan, instead of rasterizing all that shows. In tiles, a drawing not made of parts finds what changed from its commands (`Canvas::changed_from`); without text, only the tiles the change reaches are made again; and a change reaching at most 8 visible tiles has them made on the frame, beside the tile threads, so it shows in its frame instead of a stale frame followed by a whole-window repaint when they land. The first key after scrolling a document page no longer redraws the page.
