//! How Qt Quick draws the windows, chosen once before the first window opens.

/// What draws the windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Renderer {
    /// Qt's own choice: the GPU, through Vulkan/OpenGL or Direct3D 11 on Windows, or what the
    /// user picked with `QT_QUICK_BACKEND` or `QSG_RHI_BACKEND`.
    Gpu,
    /// Qt Quick's software renderer, on the CPU.
    Software,
}

impl Renderer {
    /// Software on Linux: the windows are panels and lists with no effects, cheap to draw on the
    /// CPU (scrolling a list redraws only that list), and a GPU
    /// context costs a lot of memory for them (about 30 MB of driver memory for the overlay's
    /// surfaces on NVIDIA), all for a process that mostly sits in the tray. Windows keeps the
    /// GPU, unmeasured so far. Snapshots (`LOOTINGGLASS_SNAPSHOT`) keep it too: the blur over
    /// seller names is a `MultiEffect`, which the software renderer can't draw. A renderer the
    /// user picked (`user_choice`, from Qt's own variables) wins, as the way out should the
    /// software renderer misbehave somewhere.
    pub fn choose(linux: bool, snapshot: bool, user_choice: bool) -> Self {
        if linux && !snapshot && !user_choice { Renderer::Software } else { Renderer::Gpu }
    }

    /// Whether the user picked a renderer with Qt's own variables.
    pub fn user_choice() -> bool {
        ["QT_QUICK_BACKEND", "QSG_RHI_BACKEND"].iter().any(|v| std::env::var_os(v).is_some_and(|s| !s.is_empty()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn software_on_linux_only() {
        assert_eq!(Renderer::choose(true, false, false), Renderer::Software);
        assert_eq!(Renderer::choose(false, false, false), Renderer::Gpu, "Windows");
    }

    #[test]
    fn snapshots_keep_the_gpu_for_the_blur() {
        assert_eq!(Renderer::choose(true, true, false), Renderer::Gpu);
    }

    #[test]
    fn a_renderer_the_user_picked_wins() {
        assert_eq!(Renderer::choose(true, false, true), Renderer::Gpu);
    }
}
