//! 窗口图标整定（PL035）：从 exe 的 RT_GROUP_ICON 按系统图标尺寸取帧，
//! 同时写入 ICON_BIG / ICON_SMALL，避免任务栏 / Alt+Tab 放大首帧发糊。
//! 资源号 32512 与 CT / CP（tauri-winres）一致；非 Windows 为空桩。

#[cfg(windows)]
const IDI_APP_ICON: u16 = 32512;

/// 把 exe 内嵌的应用图标按系统尺寸装进窗口两个槽位（失败仅日志，不阻断）。
#[cfg(windows)]
pub fn apply_app_icon(hwnd: isize) {
    use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, WPARAM};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::WindowsAndMessaging::{
        ICON_BIG, ICON_SMALL, IMAGE_ICON, LR_DEFAULTSIZE, LR_SHARED, LoadImageW, SendMessageW,
        WM_SETICON,
    };
    use windows::core::PCWSTR;

    let hwnd = HWND(hwnd as *mut _);
    unsafe {
        let module = match GetModuleHandleW(PCWSTR::null()) {
            Ok(module) => module,
            Err(e) => {
                tracing::warn!("窗口图标: GetModuleHandleW 失败: {e}");
                return;
            }
        };
        // LR_DEFAULTSIZE：让 Windows 按 SM_CXICON（随 DPI 32/40/48/64）挑帧
        let icon = match LoadImageW(
            Some(HINSTANCE(module.0)),
            PCWSTR(IDI_APP_ICON as usize as *const u16),
            IMAGE_ICON,
            0,
            0,
            LR_DEFAULTSIZE | LR_SHARED,
        ) {
            Ok(icon) => icon,
            Err(e) => {
                tracing::warn!("窗口图标: LoadImageW 失败（icon.ico 资源缺失?）: {e}");
                return;
            }
        };
        // LR_SHARED：不 DestroyIcon，进程退出由系统回收；两槽刻意同张大图
        SendMessageW(
            hwnd,
            WM_SETICON,
            Some(WPARAM(ICON_BIG as usize)),
            Some(LPARAM(icon.0 as isize)),
        );
        SendMessageW(
            hwnd,
            WM_SETICON,
            Some(WPARAM(ICON_SMALL as usize)),
            Some(LPARAM(icon.0 as isize)),
        );
    }
}

/// 非 Windows：无窗口图标资源，空转。
#[cfg(not(windows))]
pub fn apply_app_icon(_hwnd: isize) {}

// ===== src/platform/window_icon.rs 说明区 =====
// 输入：窗口 HWND（window.rs 首次缓存句柄时传入）
// 输出：无；副作用为 WM_SETICON 写入 ICON_BIG / ICON_SMALL
// 逻辑步骤：GetModuleHandleW(null) → LoadImageW(32512, LR_DEFAULTSIZE | LR_SHARED)
//   → SendMessageW(WM_SETICON, ICON_BIG) + SendMessageW(WM_SETICON, ICON_SMALL)
// 设计理由：exe 内嵌多帧 ICO，按系统 DPI 取原生帧；两槽刻意同张 ≥ 目标尺寸的图，
//   避免任务栏 / Alt+Tab 只能放大首帧发糊（照 CT/CP 的 window_icon.rs 成案）
// 异常处理：GetModuleHandleW / LoadImageW 失败只 warn，不阻断启动；
//   LR_SHARED 图标由系统回收，不 DestroyIcon
// 关联配置：app.rc 资源号 32512；assets/icons/icon.ico；消费方 window.rs
