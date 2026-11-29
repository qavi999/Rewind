#[allow(
    non_snake_case,
    non_upper_case_globals,
    non_camel_case_types,
    dead_code,
    clippy::all
)]
pub(crate) mod loader {
    use std::fs;
    use std::os::windows::ffi::OsStrExt;
    use std::path::PathBuf;
    use std::sync::OnceLock;

    static WEBVIEW2_LOADER_DLL: &[u8] = include_bytes!("../x64/WebView2Loader.dll");
    static HMODULE_CACHE: OnceLock<isize> = OnceLock::new();

    #[link(name = "kernel32")]
    extern "system" {
        fn LoadLibraryW(lpLibFileName: *const u16) -> isize;
        fn GetProcAddress(hModule: isize, lpProcName: *const u8) -> *const core::ffi::c_void;
    }

    pub fn module() -> isize {
        *HMODULE_CACHE.get_or_init(|| {
            let base = std::env::var_os("LOCALAPPDATA")
                .map(PathBuf::from)
                .unwrap_or_else(std::env::temp_dir);
            let dir = base.join("Rewind").join("bin");
            let _ = fs::create_dir_all(&dir);
            let dll_path = dir.join("WebView2Loader.dll");

            let needs_write = match fs::metadata(&dll_path) {
                Ok(m) => m.len() != WEBVIEW2_LOADER_DLL.len() as u64,
                Err(_) => true,
            };
            if needs_write {
                let _ = fs::write(&dll_path, WEBVIEW2_LOADER_DLL);
            }

            let wide: Vec<u16> = dll_path
                .as_os_str()
                .encode_wide()
                .chain(std::iter::once(0))
                .collect();
            let h = unsafe { LoadLibraryW(wide.as_ptr()) };
            if h != 0 {
                return h;
            }

            // Fallback to system/exe directory lookup
            let fallback: Vec<u16> = "WebView2Loader.dll\0"
                .encode_utf16()
                .collect();
            unsafe { LoadLibraryW(fallback.as_ptr()) }
        })
    }

    pub unsafe fn get_proc(hmod: isize, name: *const u8) -> *const core::ffi::c_void {
        if hmod == 0 {
            return core::ptr::null();
        }
        GetProcAddress(hmod, name)
    }
}

#[allow(
    non_snake_case,
    non_upper_case_globals,
    non_camel_case_types,
    dead_code,
    clippy::all
)]
pub mod Microsoft {
    pub mod Web {
        pub mod WebView2 {
            pub mod Win32 {
                mod windows_link {
                    macro_rules! link_webview2 {
                        ($library:literal $abi:literal fn $name:ident ($($arg:ident : $argty:ty),* $(,)?) -> $ret:ty) => {
                            #[allow(non_snake_case)]
                            unsafe fn $name($($arg: $argty),*) -> $ret {
                                static PTR: ::std::sync::OnceLock<usize> = ::std::sync::OnceLock::new();
                                let addr = *PTR.get_or_init(|| {
                                    let hmod = crate::loader::module();
                                    let sym = concat!(stringify!($name), "\0");
                                    crate::loader::get_proc(hmod, sym.as_ptr()) as usize
                                });
                                if addr == 0 {
                                    return ::windows_core::HRESULT(-2147467259i32);
                                }
                                let f: unsafe extern $abi fn($($argty),*) -> $ret = ::core::mem::transmute(addr);
                                f($($arg),*)
                            }
                        }
                    }

                    pub(crate) use link_webview2 as link;
                }

                include!("bindings.rs");
            }
        }
    }
}

pub mod declared_interfaces;
