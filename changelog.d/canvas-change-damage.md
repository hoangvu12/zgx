---
section: performance
---
- **A canvas change repaints what changed**: a canvas whose drawing changes damages the bounds of the commands that differ, not the whole canvas, and a panned raster (`canvas_view`) rasterizes and uploads only that part. A window-sized document page that takes a typed letter no longer repaints and re-uploads the window. `Canvas::changed_from` tells the bounds two drawings differ in.
