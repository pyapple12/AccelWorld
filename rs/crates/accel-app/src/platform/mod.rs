//! 平台集成总装（system_tray.py 等系统层件的 Rust 对等物）
//! 托盘（PL015.01）/ 通知+热键（PL015.02）；Acrylic 随玻璃体系整体废弃（UIR）
//! Windows 真实现 + 非 Windows 降级桩（同接口空转——跨平台编译行为无损）

#[cfg(windows)]
pub mod hotkey;
/// 系统语言检测（PL038）：Windows 读 UI 语言，非 Windows 回退 en-US
pub mod locale;
#[cfg(windows)]
pub mod notify;
#[cfg(windows)]
pub mod tray;

/// 窗口图标整定（PL035）：Windows 从 exe 资源取帧，非 Windows 空桩
pub mod window_icon;

#[cfg(not(windows))]
pub mod tray {
    // 非 Windows 降级桩：构造恒失败（调用方降级无托盘），事件流恒空
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum TrayCommand {
        Show,
        Hide,
        Quit,
    }

    pub fn command_for(_id: &str) -> Option<TrayCommand> {
        None
    }

    pub struct TrayHandles;

    impl TrayHandles {
        pub fn new() -> Result<Self, String> {
            Err("非 Windows 平台无托盘".into())
        }

        pub fn set_status(&self, _rate: f64, _tooltip: &str) {}

        /// 与 Windows 同接口：非 Windows 无托盘，空转
        pub fn set_language(&self) {}

        pub fn poll(&self) -> Vec<TrayCommand> {
            Vec::new()
        }
    }
}

#[cfg(not(windows))]
pub mod hotkey {
    // 非 Windows 降级桩：构造恒失败，动作流恒空
    // （A009 #1：变体与 Windows 侧 hotkey.rs 严格同形——Save/Quit 两键；
    //   Theme 已随仅深色定案退役，桩多一变体即令 hotkey_action 匹配不穷尽）
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum HotkeyKind {
        Save,
        Quit,
    }

    pub struct HotkeyHandles;

    impl HotkeyHandles {
        pub fn new() -> Result<Self, String> {
            Err("非 Windows 平台无全局热键".into())
        }

        pub fn poll(&self) -> Vec<HotkeyKind> {
            Vec::new()
        }

        /// 与 Windows 同接口：非 Windows 永远没有注册热键
        pub fn has_any(&self) -> bool {
            false
        }

        /// 与 Windows 同接口：非 Windows 永远没有退出热键（FIX014.3）
        pub fn has_quit(&self) -> bool {
            false
        }
    }

    #[cfg(test)]
    mod tests {
        use super::HotkeyHandles;

        #[test]
        fn non_windows_hotkey_stub_is_empty() {
            let handles = HotkeyHandles;
            assert!(!handles.has_quit());
            assert!(handles.poll().is_empty());
        }
    }
}

#[cfg(not(windows))]
pub mod notify {
    // 非 Windows 降级桩：通知恒不发送（行为无损）
    pub fn notify_alarm(_label: &str, _time: &str) -> bool {
        false
    }

    pub fn notify_save_failed() -> bool {
        false
    }
}

// ===== src/platform/mod.rs 说明区 =====
// 对位：tray.rs ← ui/system_tray.py（tray-icon/muda）；
//   notify.rs ← WinRT toast（Python tray showMessage 对等）；hotkey.rs ← global-hotkey
//   acrylic.rs 已随玻璃体系整体废弃（UIR：实心窗口无 DWM 背板诉求）
// 降级纪律：全部平台能力失败可降级且行为无损（对齐 Python 版静默降级语义）——
//   Windows 内部构造失败由调用方降级，非 Windows 编译期即桩化（同接口零分叉）
