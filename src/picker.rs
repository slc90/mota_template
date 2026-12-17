use std::path::PathBuf;

#[cfg(not(windows))]
pub fn pick() -> Result<Option<PathBuf>, String> {
    Err("当前平台不支持文件对话框，请将 .mota 工程拖放到查看器窗口。".into())
}

#[cfg(windows)]
pub fn pick() -> Result<Option<PathBuf>, String> {
    windows::pick()
}

#[cfg(windows)]
mod windows {
    use super::PathBuf;
    use std::ffi::{OsString, c_void};
    use std::os::windows::ffi::OsStringExt;
    use std::ptr::null_mut;

    type Ptr = *mut c_void;
    type Hr = i32;

    #[repr(C)]
    struct Guid(u32, u16, u16, [u8; 8]);
    const FILE_OPEN_DIALOG: Guid = Guid(
        0xdc1c5a9c,
        0xe88a,
        0x4dde,
        [0xa5, 0xa1, 0x60, 0xf8, 0x2a, 0x20, 0xae, 0xf7],
    );
    const IID_FILE_OPEN_DIALOG: Guid = Guid(
        0xd57c7288,
        0xd4ad,
        0x4768,
        [0xbe, 0x02, 0x9d, 0x96, 0x95, 0x32, 0xd9, 0x60],
    );

    #[link(name = "ole32")]
    unsafe extern "system" {
        fn CoInitializeEx(reserved: Ptr, flags: u32) -> Hr;
        fn CoUninitialize();
        fn CoCreateInstance(
            class: *const Guid,
            outer: Ptr,
            context: u32,
            iid: *const Guid,
            out: *mut Ptr,
        ) -> Hr;
        fn CoTaskMemFree(mem: Ptr);
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetActiveWindow() -> Ptr;
    }

    #[repr(C)]
    struct Filter {
        name: *const u16,
        spec: *const u16,
    }

    // Only the required prefixes of the COM vtables. Unused slots are pointer-sized.
    #[repr(C)]
    struct Unknown {
        _query_and_add_ref: [Ptr; 2],
        release: unsafe extern "system" fn(Ptr) -> u32,
    }
    #[repr(C)]
    struct FileDialog {
        _unknown: Unknown,
        show: unsafe extern "system" fn(Ptr, Ptr) -> Hr,
        set_file_types: unsafe extern "system" fn(Ptr, u32, *const Filter) -> Hr,
        _index_and_events: [Ptr; 4],
        set_options: unsafe extern "system" fn(Ptr, u32) -> Hr,
        _options_folders_and_names: [Ptr; 7],
        set_title: unsafe extern "system" fn(Ptr, *const u16) -> Hr,
        _labels: [Ptr; 2],
        get_result: unsafe extern "system" fn(Ptr, *mut Ptr) -> Hr,
    }
    #[repr(C)]
    struct ShellItem {
        _unknown: Unknown,
        _bind_and_parent: [Ptr; 2],
        get_display_name: unsafe extern "system" fn(Ptr, u32, *mut *mut u16) -> Hr,
    }

    struct Apartment;
    impl Drop for Apartment {
        fn drop(&mut self) {
            unsafe { CoUninitialize() }
        }
    }

    struct Interface(Ptr);
    impl Drop for Interface {
        fn drop(&mut self) {
            // Each successful COM out-parameter owns one IUnknown reference.
            unsafe {
                ((**self.0.cast::<*const Unknown>()).release)(self.0);
            }
        }
    }

    fn check(hr: Hr) -> Result<(), String> {
        if hr < 0 {
            Err(format!(
                "无法选择工程（0x{hr:08X}），请尝试拖放 .mota 文件。"
            ))
        } else {
            Ok(())
        }
    }

    pub(super) fn pick() -> Result<Option<PathBuf>, String> {
        const COINIT_APARTMENTTHREADED: u32 = 2;
        const RPC_E_CHANGED_MODE: Hr = 0x80010106u32 as Hr;
        let hr = unsafe { CoInitializeEx(null_mut(), COINIT_APARTMENTTHREADED) };
        if hr == RPC_E_CHANGED_MODE {
            // An MTA caller cannot switch apartments. Keep all COM work on a fresh STA.
            return std::thread::Builder::new()
                .spawn(show_on_sta)
                .map_err(|e| format!("无法创建文件选择线程：{e}"))?
                .join()
                .map_err(|_| "文件选择线程异常退出".to_owned())?;
        }
        check(hr)?;
        let _apartment = Apartment;
        show()
    }

    fn show_on_sta() -> Result<Option<PathBuf>, String> {
        check(unsafe { CoInitializeEx(null_mut(), 2) })?;
        let _apartment = Apartment;
        show()
    }

    fn show() -> Result<Option<PathBuf>, String> {
        const CLSCTX_INPROC_SERVER: u32 = 1;
        const FOS_NOCHANGEDIR: u32 = 0x8;
        const FOS_FORCEFILESYSTEM: u32 = 0x40;
        const FOS_PATHMUSTEXIST: u32 = 0x800;
        const FOS_FILEMUSTEXIST: u32 = 0x1000;
        const FOS_DONTADDTORECENT: u32 = 0x02000000;
        const CANCELLED: Hr = 0x800704c7u32 as Hr;
        const SIGDN_FILESYSPATH: u32 = 0x80058000;
        let name: Vec<_> = "魔塔工程 (*.mota)\0".encode_utf16().collect();
        let pattern: Vec<_> = "*.mota\0".encode_utf16().collect();
        let title: Vec<_> = "打开工程\0".encode_utf16().collect();
        let filter = Filter {
            name: name.as_ptr(),
            spec: pattern.as_ptr(),
        };
        let flags = FOS_NOCHANGEDIR
            | FOS_FORCEFILESYSTEM
            | FOS_PATHMUSTEXIST
            | FOS_FILEMUSTEXIST
            | FOS_DONTADDTORECENT;
        // All pointers stay in this apartment. The filter buffers outlive the dialog;
        // GetDisplayName returns a COM-allocated NUL-terminated string, not a MAX_PATH buffer.
        unsafe {
            let mut raw = null_mut();
            check(CoCreateInstance(
                &FILE_OPEN_DIALOG,
                null_mut(),
                CLSCTX_INPROC_SERVER,
                &IID_FILE_OPEN_DIALOG,
                &mut raw,
            ))?;
            let dialog = Interface(raw);
            let api = &**dialog.0.cast::<*const FileDialog>();
            check((api.set_options)(dialog.0, flags))?;
            check((api.set_file_types)(dialog.0, 1, &filter))?;
            check((api.set_title)(dialog.0, title.as_ptr()))?;
            let hr = (api.show)(dialog.0, GetActiveWindow());
            if hr == CANCELLED {
                return Ok(None);
            }
            check(hr)?;
            let mut selected = null_mut();
            check((api.get_result)(dialog.0, &mut selected))?;
            let item = Interface(selected);
            let shell = &**item.0.cast::<*const ShellItem>();
            let mut text = null_mut();
            check((shell.get_display_name)(
                item.0,
                SIGDN_FILESYSPATH,
                &mut text,
            ))?;
            let mut len = 0;
            while *text.add(len) != 0 {
                len += 1;
            }
            let path = PathBuf::from(OsString::from_wide(std::slice::from_raw_parts(text, len)));
            CoTaskMemFree(text.cast());
            if !path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("mota"))
            {
                return Err("请选择 .mota 工程文件。".into());
            }
            Ok(Some(path))
        }
    }
}
