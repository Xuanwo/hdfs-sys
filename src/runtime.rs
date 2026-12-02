//! Explicit preload for `libhdfs`.
//!
//! This module is available when the `runtime` feature is enabled. [`load`]
//! opens `libhdfs`, resolves every function in the ABI selected by the enabled
//! `hdfs_*` features, and keeps the library loaded for the rest of the process.
//! The `hdfs_*` functions in this crate call [`load`] on first use when no
//! library has been loaded explicitly.
//!
//! When `vendored` is also enabled it takes precedence for linking: `libhdfs`
//! is built and linked at build time. The preload API remains available so a
//! call site works under Cargo feature unification. In that mode [`load`] is a
//! successful no-op, [`is_loaded`] returns `true`, [`path`] returns `None`, and
//! [`load_from`] returns [`LoadError::LinkedAtBuildTime`].
//!
//! # Search order
//!
//! [`load`] looks for `libhdfs` in this order:
//!
//! 1. `$HDFS_LIB_DIR/libhdfs.so` (or the platform-specific file name)
//! 2. `$HADOOP_HOME/lib/native/libhdfs.so` (or the platform-specific file name)
//! 3. The platform loader search path, using the bare library file name. On
//!    Linux this is controlled by `LD_LIBRARY_PATH` and the system library
//!    configuration; on macOS by `DYLD_LIBRARY_PATH` where the process permits
//!    it; on Windows by `PATH`.
//!
//! When `HDFS_LIB_DIR` or `HADOOP_HOME` is set, only that directory is tried; a
//! missing file there is reported instead of falling back to another
//! installation. An empty environment variable is treated as unset. Use
//! [`load_from`] to load a library from a specific path.
//!
//! A path without a directory component is treated as a loader name. Explicit
//! paths are canonicalized when possible before being recorded and compared, so
//! a relative path, an absolute path, and a symlink to the same file identify
//! the same loaded library. A loader name and an explicit path are not
//! equated, and hard links are different paths even when they share an inode.
//!
//! The loaded library remains responsible for finding `libjvm` and Hadoop
//! classes. Put `${JAVA_HOME}/lib/server` on the platform loader search path
//! and set `CLASSPATH` as described in the crate documentation before the
//! first use.
//!
//! # Safety
//!
//! [`load`] and [`load_from`] are unsafe because opening a native library runs
//! its initialization routines. The caller must ensure that the selected
//! `libhdfs`, `libjvm`, and everything they load come from a trusted
//! installation. In the `vendored` mode [`load`] loads nothing, but the same
//! unsafe signature keeps call sites uniform when feature unification selects
//! either mode.
//!
//! # Panics
//!
//! The `hdfs_*` functions load `libhdfs` on first use. If loading fails, they
//! panic with the underlying [`LoadError`]. Call [`load`] or [`load_from`] and
//! handle the error if the application needs to report a missing runtime
//! without panicking.

use std::error::Error;
use std::fmt;
use std::path::{Path, PathBuf};

#[cfg(not(feature = "vendored"))]
use std::env;
#[cfg(not(feature = "vendored"))]
use std::sync::{Mutex, OnceLock};

#[cfg(all(not(feature = "vendored"), target_os = "windows"))]
const LIBHDFS_FILE_NAME: &str = "hdfs.dll";
#[cfg(all(not(feature = "vendored"), target_os = "macos"))]
const LIBHDFS_FILE_NAME: &str = "libhdfs.dylib";
#[cfg(all(
    not(feature = "vendored"),
    not(target_os = "windows"),
    not(target_os = "macos")
))]
const LIBHDFS_FILE_NAME: &str = "libhdfs.so";

/// An error returned while preparing `libhdfs`.
#[derive(Debug)]
#[non_exhaustive]
pub enum LoadError {
    /// The shared library could not be opened.
    Open {
        /// The path or loader name that was tried.
        path: PathBuf,
        /// The error reported by the platform loader.
        source: libloading::Error,
    },
    /// The shared library does not export a function required by the selected ABI.
    MissingSymbol {
        /// The loaded shared library.
        path: PathBuf,
        /// The `hdfs_*` feature module that declares the function.
        abi: &'static str,
        /// The name of the missing function.
        symbol: &'static str,
        /// The error reported by the platform loader.
        source: libloading::Error,
    },
    /// A different `libhdfs` is already loaded in this process.
    AlreadyLoaded {
        /// The path of the library that is already loaded.
        loaded: PathBuf,
        /// The path that was requested.
        requested: PathBuf,
    },
    /// `load_from` was called while `vendored` links `libhdfs` at build time.
    LinkedAtBuildTime {
        /// The path that was requested.
        requested: PathBuf,
    },
}

impl LoadError {
    #[cfg(not(feature = "vendored"))]
    fn open(path: &Path, source: libloading::Error) -> Self {
        Self::Open {
            path: path.to_path_buf(),
            source,
        }
    }

    #[cfg(not(feature = "vendored"))]
    #[allow(dead_code)] // Only used when at least one version feature is enabled.
    pub(crate) fn missing_symbol(
        path: &Path,
        abi: &'static str,
        symbol: &'static str,
        source: libloading::Error,
    ) -> Self {
        Self::MissingSymbol {
            path: path.to_path_buf(),
            abi,
            symbol,
            source,
        }
    }

    #[cfg(feature = "vendored")]
    fn linked_at_build_time(path: &Path) -> Self {
        Self::LinkedAtBuildTime {
            requested: path.to_path_buf(),
        }
    }
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Open { path, source } => write!(
                f,
                "failed to open `{}`: {}",
                path.display(),
                describe(source)
            ),
            Self::MissingSymbol {
                path,
                abi,
                symbol,
                source,
            } => write!(
                f,
                "`{}` does not export `{symbol}`, required by the `{abi}` ABI: {}",
                path.display(),
                describe(source)
            ),
            Self::AlreadyLoaded { loaded, requested } => write!(
                f,
                "libhdfs is already loaded from `{}`, cannot load `{}` instead",
                loaded.display(),
                requested.display()
            ),
            Self::LinkedAtBuildTime { requested } => write!(
                f,
                "`{}` cannot be loaded at runtime because libhdfs is linked at build time by the `vendored` feature",
                requested.display()
            ),
        }
    }
}

/// Include the platform loader's own message instead of only libloading's
/// generic `dlopen failed`/`dlsym failed` summary.
fn describe(error: &libloading::Error) -> String {
    let mut description = error.to_string();
    let mut cause = error.source();
    while let Some(error) = cause {
        let message = error.to_string();
        if !message.is_empty() && !description.contains(&message) {
            description.push_str(": ");
            description.push_str(&message);
        }
        cause = error.source();
    }
    description
}

impl Error for LoadError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Open { source, .. } | Self::MissingSymbol { source, .. } => Some(source),
            Self::AlreadyLoaded { .. } | Self::LinkedAtBuildTime { .. } => None,
        }
    }
}

#[cfg(not(feature = "vendored"))]
struct Library {
    // Keep the platform library alive for as long as any resolved pointer is
    // reachable through this handle.
    _library: libloading::Library,
    path: PathBuf,
    #[allow(dead_code)] // Only read by the generated ABI wrappers.
    abi: Abi,
}

#[cfg(not(feature = "vendored"))]
impl Library {
    /// # Safety
    ///
    /// The caller must ensure that `path` and everything the library loads are
    /// trusted.
    unsafe fn open(path: &Path) -> Result<Self, LoadError> {
        // SAFETY: the caller of the public loading function has accepted the
        // trust contract. The handle is retained by the returned `Library`, so
        // all resolved pointers stay valid.
        let library = unsafe { libloading::Library::new(path) }
            .map_err(|source| LoadError::open(path, source))?;
        // SAFETY: `library` stays alive in the returned value, and every
        // resolved pointer is used only through that value.
        let abi = unsafe { Abi::load(&library, path)? };
        Ok(Self {
            _library: library,
            path: normalize_path(path),
            abi,
        })
    }

    /// # Safety
    ///
    /// The caller must ensure that every installation selectable by
    /// `HDFS_LIB_DIR`, `HADOOP_HOME`, or the platform loader is trusted.
    unsafe fn open_default() -> Result<Self, LoadError> {
        if let Some(lib_dir) = environment_path("HDFS_LIB_DIR") {
            return unsafe { Self::open(&lib_dir.join(LIBHDFS_FILE_NAME)) };
        }
        if let Some(hadoop_home) = environment_path("HADOOP_HOME") {
            return unsafe {
                Self::open(
                    &hadoop_home
                        .join("lib")
                        .join("native")
                        .join(LIBHDFS_FILE_NAME),
                )
            };
        }
        unsafe { Self::open(Path::new(LIBHDFS_FILE_NAME)) }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

#[cfg(not(feature = "vendored"))]
fn environment_path(name: &str) -> Option<PathBuf> {
    env::var_os(name)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

/// Return a stable path for alias comparison.
///
/// A bare library name is resolved by the platform loader, not relative to the
/// current directory, so it must not be canonicalized as a local file.
#[cfg(not(feature = "vendored"))]
fn normalize_path(path: &Path) -> PathBuf {
    if path.is_absolute() || path.components().count() > 1 {
        std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
    } else {
        path.to_path_buf()
    }
}

#[cfg(not(feature = "vendored"))]
static LIBRARY: OnceLock<Library> = OnceLock::new();
#[cfg(not(feature = "vendored"))]
static LOAD_LOCK: Mutex<()> = Mutex::new(());

/// Preload `libhdfs` using the documented search order.
///
/// The first successful load is kept for the lifetime of the process. Later
/// calls return `Ok(())` without opening the library again. If a previous
/// attempt failed, the next call tries again. With the `vendored` feature this
/// loads nothing because `libhdfs` is already linked and returns `Ok(())`.
///
/// # Safety
///
/// Opening a native library runs its initialization code. The caller must
/// ensure every installation that `HDFS_LIB_DIR`, `HADOOP_HOME`, or the
/// platform loader may select is trusted. The `vendored` mode loads nothing.
pub unsafe fn load() -> Result<(), LoadError> {
    #[cfg(feature = "vendored")]
    let result = Ok(());
    #[cfg(not(feature = "vendored"))]
    let result = init(|| unsafe { Library::open_default() }).map(|_| ());
    result
}

/// Preload `libhdfs` from `path`.
///
/// Like [`load`], the first successful load is kept for the lifetime of the
/// process. If a library is already loaded from a different canonical path,
/// this returns [`LoadError::AlreadyLoaded`] instead of silently using the
/// other library. With the `vendored` feature this returns
/// [`LoadError::LinkedAtBuildTime`] because the path cannot replace the linked
/// library.
///
/// # Safety
///
/// Opening a native library runs its initialization code. The caller must
/// ensure `path` and everything the library loads are trusted. The `vendored`
/// mode loads nothing.
pub unsafe fn load_from(path: impl AsRef<Path>) -> Result<(), LoadError> {
    let path = path.as_ref();
    #[cfg(feature = "vendored")]
    let result = Err(LoadError::linked_at_build_time(path));
    #[cfg(not(feature = "vendored"))]
    let result = {
        let library = init(|| unsafe { Library::open(path) })?;
        let requested = normalize_path(path);
        if library.path() == requested {
            Ok(())
        } else {
            Err(LoadError::AlreadyLoaded {
                loaded: library.path().to_path_buf(),
                requested,
            })
        }
    };
    result
}

/// Returns whether HDFS functions can use `libhdfs`.
///
/// This is `true` after a successful [`load`] or [`load_from`], and always
/// `true` when the `vendored` feature links `libhdfs` at build time.
pub fn is_loaded() -> bool {
    #[cfg(feature = "vendored")]
    {
        true
    }
    #[cfg(not(feature = "vendored"))]
    {
        LIBRARY.get().is_some()
    }
}

/// Returns the path recorded for a dynamically loaded `libhdfs`.
///
/// Returns `None` before a successful load and when the `vendored` feature
/// links `libhdfs` at build time. Explicit paths are canonicalized when
/// possible; a library selected by the platform loader is recorded by its
/// loader name.
pub fn path() -> Option<&'static Path> {
    #[cfg(feature = "vendored")]
    {
        None
    }
    #[cfg(not(feature = "vendored"))]
    {
        LIBRARY.get().map(Library::path)
    }
}

#[cfg(not(feature = "vendored"))]
fn init(open: impl FnOnce() -> Result<Library, LoadError>) -> Result<&'static Library, LoadError> {
    if let Some(library) = LIBRARY.get() {
        return Ok(library);
    }

    // Serialize loading so two threads cannot open different libraries and race
    // to install one of them. A panic while loading cannot leave partially
    // initialized state: the local `Library` is dropped before the lock is
    // released.
    let _guard = LOAD_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(library) = LIBRARY.get() {
        return Ok(library);
    }

    let library = open()?;
    let _ = LIBRARY.set(library);
    Ok(LIBRARY.get().expect("library was initialized"))
}

#[cfg(not(feature = "vendored"))]
#[allow(dead_code)] // Only used when at least one version feature is enabled.
/// # Safety
///
/// The generated `hdfs_*` wrappers are unsafe because their C contract
/// requires valid pointers and handles. Loading `libhdfs` at first use also
/// assumes the same trusted installation as [`load`].
pub(crate) unsafe fn with_abi<R>(f: impl FnOnce(&Abi) -> R) -> R {
    match init(|| unsafe { Library::open_default() }) {
        Ok(library) => f(&library.abi),
        Err(error) => panic!(
            "hdfs-sys: libhdfs could not be loaded at first use: {error}\n\
             Set HDFS_LIB_DIR or HADOOP_HOME, put libhdfs on the platform loader search path, \
             or call `unsafe {{ hdfs_sys::runtime::load() }}` before using an HDFS function to \
             handle this error without a panic."
        ),
    }
}

/// Symbol tables for the ABI modules that declare functions.
///
/// A new `hdfs_*` feature only needs an entry here when its module adds
/// functions; version modules without declarations have no symbol table.
#[cfg(not(feature = "vendored"))]
#[derive(Debug)]
pub(crate) struct Abi {
    #[cfg(feature = "hdfs_2_2")]
    pub(crate) hdfs_2_2: crate::hdfs_2_2::Symbols,
    #[cfg(feature = "hdfs_2_3")]
    pub(crate) hdfs_2_3: crate::hdfs_2_3::Symbols,
    #[cfg(feature = "hdfs_2_6")]
    pub(crate) hdfs_2_6: crate::hdfs_2_6::Symbols,
    #[cfg(feature = "hdfs_2_7")]
    pub(crate) hdfs_2_7: crate::hdfs_2_7::Symbols,
    #[cfg(feature = "hdfs_2_9")]
    pub(crate) hdfs_2_9: crate::hdfs_2_9::Symbols,
    #[cfg(feature = "hdfs_3_0")]
    pub(crate) hdfs_3_0: crate::hdfs_3_0::Symbols,
    #[cfg(feature = "hdfs_3_3")]
    pub(crate) hdfs_3_3: crate::hdfs_3_3::Symbols,
}

#[cfg(not(feature = "vendored"))]
impl Abi {
    /// Resolve every symbol required by the selected feature set.
    ///
    /// # Safety
    ///
    /// `library` must remain loaded for as long as the returned pointers are
    /// used.
    unsafe fn load(library: &libloading::Library, path: &Path) -> Result<Self, LoadError> {
        // No version feature means there is nothing to resolve.
        let _ = (library, path);
        Ok(Self {
            #[cfg(feature = "hdfs_2_2")]
            hdfs_2_2: unsafe { crate::hdfs_2_2::Symbols::load(library, path)? },
            #[cfg(feature = "hdfs_2_3")]
            hdfs_2_3: unsafe { crate::hdfs_2_3::Symbols::load(library, path)? },
            #[cfg(feature = "hdfs_2_6")]
            hdfs_2_6: unsafe { crate::hdfs_2_6::Symbols::load(library, path)? },
            #[cfg(feature = "hdfs_2_7")]
            hdfs_2_7: unsafe { crate::hdfs_2_7::Symbols::load(library, path)? },
            #[cfg(feature = "hdfs_2_9")]
            hdfs_2_9: unsafe { crate::hdfs_2_9::Symbols::load(library, path)? },
            #[cfg(feature = "hdfs_3_0")]
            hdfs_3_0: unsafe { crate::hdfs_3_0::Symbols::load(library, path)? },
            #[cfg(feature = "hdfs_3_3")]
            hdfs_3_3: unsafe { crate::hdfs_3_3::Symbols::load(library, path)? },
        })
    }
}
