#include "overlay.h"

#include "tool_window_overlay.h"
#ifdef LOOTINGGLASS_LAYER_SHELL
#include "layer_shell_overlay.h"
#endif

#include <QGuiApplication>

void makeOverlay(QWindow *w)
{
#ifdef LOOTINGGLASS_LAYER_SHELL
    if (QGuiApplication::platformName().startsWith(QLatin1String("wayland"))) {
        makeLayerShellOverlay(w);
        return;
    }
#endif
    makeToolWindowOverlay(w);
}
