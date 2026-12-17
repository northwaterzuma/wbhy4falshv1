//! Windows 开机自启注册表（HKCU\Software\Microsoft\Windows\CurrentVersion\Run）管理。

use std::path::Path;

pub const WINDOWS_RUN_SUBKEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
pub const AUTOSTART_VALUE_NAME: &str = "RustCatch";
pub const CHROME_NMH_SUBKEY: &str =
    r"Software\Google\Chrome\NativeMessagingHosts\com.rustcatch.bridge";
pub const EDGE_NMH_SUBKEY: &str =
    r"Software\Microsoft\Edge\NativeMessagingHosts\com.rustcatch.bridge";

/// 构造开机自启命令行（引号包裹可执行路径，可附带 `--start-minimized`）。
pub fn format_autostart_command(exe_path: &Path, start_minimized: bool) -> String {
    let raw = exe_path.to_string_lossy();
    let escaped = raw.replace('"', "\\\"");
    if start_minimized {
        format!("\"{}\" --start-minimized", escaped)
    } else {
        format!("\"{}\"", escaped)
    }
}

/// 检查当前测试/运行环境是否禁用了真实注册表写入。
pub fn registry_writes_disabled() -> bool {
    std::env::var("RUSTCATCH_DISABLE_AUTOSTART_REG")
        .map(|v| matches!(v.trim(), "1" | "true" | "TRUE" | "yes"))
        .unwrap_or(false)
}

#[cfg(windows)]
mod win_reg {
    use super::format_autostart_command;
    use std::ffi::c_void;
    use std::path::Path;
    use std::ptr;

    type HKey = *mut c_void;
    type LStatus = i32;

    const HKEY_CURRENT_USER: HKey = (0x8000_0001_u32 as i32) as isize as HKey;
    const KEY_READ: u32 = 0x0002_0019;
    const KEY_WRITE: u32 = 0x0002_0006;
    const REG_OPTION_NON_VOLATILE: u32 = 0;
    const REG_SZ: u32 = 1;
    const ERROR_SUCCESS: LStatus = 0;
    const ERROR_FILE_NOT_FOUND: LStatus = 2;

    #[link(name = "advapi32")]
    unsafe extern "system" {
        fn RegCreateKeyExW(
            h_key: HKey,
            lp_sub_key: *const u16,
            reserved: u32,
            lp_class: *const u16,
            dw_options: u32,
            sam_desired: u32,
            lp_security_attributes: *const c_void,
            phk_result: *mut HKey,
            lpdw_disposition: *mut u32,
        ) -> LStatus;
        fn RegOpenKeyExW(
            h_key: HKey,
            lp_sub_key: *const u16,
            ul_options: u32,
            sam_desired: u32,
            phk_result: *mut HKey,
        ) -> LStatus;
        fn RegSetValueExW(
            h_key: HKey,
            lp_value_name: *const u16,
            reserved: u32,
            dw_type: u32,
            lp_data: *const u8,
            cb_data: u32,
        ) -> LStatus;
        fn RegDeleteValueW(h_key: HKey, lp_value_name: *const u16) -> LStatus;
        fn RegDeleteKeyW(h_key: HKey, lp_sub_key: *const u16) -> LStatus;
        fn RegQueryValueExW(
            h_key: HKey,
            lp_value_name: *const u16,
            lp_reserved: *mut u32,
            lp_type: *mut u32,
            lp_data: *mut u8,
            lpcb_data: *mut u32,
        ) -> LStatus;
        fn RegCloseKey(h_key: HKey) -> LStatus;
    }

    fn to_wide_nul(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    pub fn set_registry_autostart_at(
        subkey: &str,
        value_name: &str,
        enabled: bool,
        exe_path: Option<&Path>,
    ) -> Result<bool, String> {
        let subkey_w = to_wide_nul(subkey);
        let name_w = to_wide_nul(value_name);
        let mut hkey: HKey = ptr::null_mut();

        if enabled {
            let exe = match exe_path {
                Some(p) => p.to_path_buf(),
                None => std::env::current_exe()
                    .map_err(|e| format!("无法获取当前可执行文件路径: {}", e))?,
            };
            let cmd = format_autostart_command(&exe, true);
            let data_w = to_wide_nul(&cmd);
            let byte_len = (data_w.len() * std::mem::size_of::<u16>()) as u32;
            let status = unsafe {
                RegCreateKeyExW(
                    HKEY_CURRENT_USER,
                    subkey_w.as_ptr(),
                    0,
                    ptr::null(),
                    REG_OPTION_NON_VOLATILE,
                    KEY_WRITE,
                    ptr::null(),
                    &mut hkey,
                    ptr::null_mut(),
                )
            };
            if status != ERROR_SUCCESS {
                return Err(format!("RegCreateKeyExW 失败 (code={})", status));
            }
            let set_status = unsafe {
                RegSetValueExW(
                    hkey,
                    name_w.as_ptr(),
                    0,
                    REG_SZ,
                    data_w.as_ptr().cast::<u8>(),
                    byte_len,
                )
            };
            unsafe {
                let _ = RegCloseKey(hkey);
            }
            if set_status != ERROR_SUCCESS {
                return Err(format!("RegSetValueExW 失败 (code={})", set_status));
            }
            Ok(true)
        } else {
            let status = unsafe {
                RegOpenKeyExW(
                    HKEY_CURRENT_USER,
                    subkey_w.as_ptr(),
                    0,
                    KEY_WRITE,
                    &mut hkey,
                )
            };
            if status == ERROR_FILE_NOT_FOUND {
                return Ok(false);
            }
            if status != ERROR_SUCCESS {
                return Err(format!("RegOpenKeyExW 失败 (code={})", status));
            }
            let del_status = unsafe { RegDeleteValueW(hkey, name_w.as_ptr()) };
            unsafe {
                let _ = RegCloseKey(hkey);
            }
            if del_status != ERROR_SUCCESS && del_status != ERROR_FILE_NOT_FOUND {
                return Err(format!("RegDeleteValueW 失败 (code={})", del_status));
            }
            Ok(false)
        }
    }

    pub fn query_registry_autostart_at(
        subkey: &str,
        value_name: &str,
    ) -> Result<Option<String>, String> {
        let subkey_w = to_wide_nul(subkey);
        let name_w = to_wide_nul(value_name);
        let mut hkey: HKey = ptr::null_mut();
        let status = unsafe {
            RegOpenKeyExW(
                HKEY_CURRENT_USER,
                subkey_w.as_ptr(),
                0,
                KEY_READ,
                &mut hkey,
            )
        };
        if status == ERROR_FILE_NOT_FOUND {
            return Ok(None);
        }
        if status != ERROR_SUCCESS {
            return Err(format!("RegOpenKeyExW 查询失败 (code={})", status));
        }

        let mut val_type: u32 = 0;
        let mut cb_data: u32 = 0;
        let probe = unsafe {
            RegQueryValueExW(
                hkey,
                name_w.as_ptr(),
                ptr::null_mut(),
                &mut val_type,
                ptr::null_mut(),
                &mut cb_data,
            )
        };
        if probe == ERROR_FILE_NOT_FOUND {
            unsafe {
                let _ = RegCloseKey(hkey);
            }
            return Ok(None);
        }
        if probe != ERROR_SUCCESS {
            unsafe {
                let _ = RegCloseKey(hkey);
            }
            return Err(format!("RegQueryValueExW 探测失败 (code={})", probe));
        }

        let word_len = (cb_data as usize).div_ceil(2);
        let mut buf = vec![0u16; word_len.max(1)];
        let mut actual_bytes = cb_data;
        let read_status = unsafe {
            RegQueryValueExW(
                hkey,
                name_w.as_ptr(),
                ptr::null_mut(),
                &mut val_type,
                buf.as_mut_ptr().cast::<u8>(),
                &mut actual_bytes,
            )
        };
        unsafe {
            let _ = RegCloseKey(hkey);
        }
        if read_status != ERROR_SUCCESS {
            return Err(format!("RegQueryValueExW 读取失败 (code={})", read_status));
        }
        let valid_words = (actual_bytes as usize / 2).min(buf.len());
        let trimmed = buf[..valid_words]
            .split(|&ch| ch == 0)
            .next()
            .unwrap_or(&[]);
        Ok(Some(String::from_utf16_lossy(trimmed)))
    }

    pub fn set_native_host_registry_at(
        subkey: &str,
        manifest_path: Option<&Path>,
    ) -> Result<bool, String> {
        let subkey_w = to_wide_nul(subkey);
        let default_name_w = to_wide_nul("");
        if let Some(path) = manifest_path {
            let mut hkey: HKey = ptr::null_mut();
            let status = unsafe {
                RegCreateKeyExW(
                    HKEY_CURRENT_USER,
                    subkey_w.as_ptr(),
                    0,
                    ptr::null(),
                    REG_OPTION_NON_VOLATILE,
                    KEY_WRITE,
                    ptr::null(),
                    &mut hkey,
                    ptr::null_mut(),
                )
            };
            if status != ERROR_SUCCESS {
                return Err(format!("RegCreateKeyExW 失败 (code={})", status));
            }
            let val_str = path.to_string_lossy();
            let data_w = to_wide_nul(&val_str);
            let byte_len = (data_w.len() * std::mem::size_of::<u16>()) as u32;
            let set_status = unsafe {
                RegSetValueExW(
                    hkey,
                    default_name_w.as_ptr(),
                    0,
                    REG_SZ,
                    data_w.as_ptr().cast::<u8>(),
                    byte_len,
                )
            };
            unsafe {
                let _ = RegCloseKey(hkey);
            }
            if set_status != ERROR_SUCCESS {
                return Err(format!("RegSetValueExW 失败 (code={})", set_status));
            }
            Ok(true)
        } else {
            let status = unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, subkey_w.as_ptr()) };
            if status == ERROR_FILE_NOT_FOUND || status == ERROR_SUCCESS {
                Ok(false)
            } else {
                Err(format!("RegDeleteKeyW 失败 (code={})", status))
            }
        }
    }

    pub fn query_native_host_registry_at(subkey: &str) -> Result<Option<String>, String> {
        query_registry_autostart_at(subkey, "")
    }
}

#[cfg(not(windows))]
mod win_reg {
    use std::path::Path;

    pub fn set_registry_autostart_at(
        _subkey: &str,
        _value_name: &str,
        enabled: bool,
        _exe_path: Option<&Path>,
    ) -> Result<bool, String> {
        Ok(enabled)
    }

    pub fn query_registry_autostart_at(
        _subkey: &str,
        _value_name: &str,
    ) -> Result<Option<String>, String> {
        Ok(None)
    }

    pub fn set_native_host_registry_at(
        _subkey: &str,
        manifest_path: Option<&Path>,
    ) -> Result<bool, String> {
        Ok(manifest_path.is_some())
    }

    pub fn query_native_host_registry_at(_subkey: &str) -> Result<Option<String>, String> {
        Ok(None)
    }
}

pub use win_reg::{
    query_native_host_registry_at, query_registry_autostart_at, set_native_host_registry_at,
    set_registry_autostart_at,
};

/// 将 RustCatch 开机自启配置写入或移除 `HKCU\...\Run`。
pub fn apply_windows_autostart(enabled: bool) -> Result<bool, String> {
    if registry_writes_disabled() {
        return Ok(enabled);
    }
    set_registry_autostart_at(WINDOWS_RUN_SUBKEY, AUTOSTART_VALUE_NAME, enabled, None)
}

/// 查询当前 `HKCU\...\Run\RustCatch` 是否已开启。
pub fn is_windows_autostart_enabled() -> bool {
    matches!(
        query_registry_autostart_at(WINDOWS_RUN_SUBKEY, AUTOSTART_VALUE_NAME),
        Ok(Some(_))
    )
}
