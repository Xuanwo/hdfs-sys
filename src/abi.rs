//! Generate the libhdfs ABI from each version module's declaration list.
//!
//! Every `hdfs_*` module describes one HDFS release as a list of function
//! signatures. `hdfs_abi!` turns that list into either plain `extern "C"`
//! declarations linked at build time, or typed function pointers resolved by
//! `runtime`. The version modules therefore stay the single source of truth
//! for both linking modes.

#[cfg(all(feature = "runtime", not(feature = "vendored")))]
#[allow(unused_macros)] // No version feature may be enabled.
macro_rules! hdfs_abi {
    ($module:ident; $(pub fn $name:ident($($arg:ident: $ty:ty),* $(,)?) -> $ret:ty;)+) => {
        #[derive(Debug)]
        pub(crate) struct Symbols {
            $(
                pub(crate) $name: unsafe extern "C" fn($($ty),*) -> $ret,
            )+
        }

        impl Symbols {
            /// Resolve every function declared by this ABI module.
            ///
            /// # Safety
            ///
            /// `library` must stay loaded for as long as the resolved pointers
            /// are used.
            pub(crate) unsafe fn load(
                library: &libloading::Library,
                path: &std::path::Path,
            ) -> std::result::Result<Self, crate::runtime::LoadError> {
                Ok(Self {
                    $(
                        $name: unsafe {
                            *library
                                .get::<unsafe extern "C" fn($($ty),*) -> $ret>(
                                    concat!(stringify!($name), "\0").as_bytes(),
                                )
                                .map_err(|source| {
                                    crate::runtime::LoadError::missing_symbol(
                                        path,
                                        stringify!($module),
                                        stringify!($name),
                                        source,
                                    )
                                })?
                        },
                    )+
                })
            }
        }

        $(
            #[doc = "Calls the corresponding `libhdfs` function.\n\n# Safety\n\nAll pointers and handles must satisfy the libhdfs C contract. With the `runtime` feature the caller must first complete an unsafe `hdfs_sys::runtime::load` or `load_from`; no library is opened implicitly."]
            pub unsafe fn $name($($arg: $ty),*) -> $ret {
                unsafe {
                    crate::runtime::with_abi(|abi| (abi.$module.$name)($($arg),*))
                }
            }
        )+
    };
}

#[cfg(not(all(feature = "runtime", not(feature = "vendored"))))]
#[allow(unused_macros)] // No version feature may be enabled.
macro_rules! hdfs_abi {
    ($module:ident; $(pub fn $name:ident($($arg:ident: $ty:ty),* $(,)?) -> $ret:ty;)+) => {
        extern "C" {
            $(
                pub fn $name($($arg: $ty),*) -> $ret;
            )+
        }
    };
}
