#pragma once

class QWindow;

// Turns the overlay into a layer-shell surface that covers its monitor. This must happen before
// the platform window exists, otherwise it becomes a normal decorated toplevel.
void makeLayerShellOverlay(QWindow *w);
