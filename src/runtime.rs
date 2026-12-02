//! Load `libhdfs` at runtime instead of linking against it at build time.
//!
//! This module is available when the `runtime` feature is enabled and the
//! `vendored` feature is not. [`load`] opens `libhdfs`, resolves every function
//! in the ABI selected by the enabled `hdfs_*` features, and keeps the library
//! loaded for the rest of the process. The `hdfs_*` functions in this crate call
//! [`load`] on first use when no library has been loaded explicitly.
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
//! When `HDFS_LIB_DIR` or `HADOOP_HOME` is set, only that directory is tried;
//! a missing file there is reported instead of falling back to another
//! installation. Use [`load_from`] to load a library from a specific path.
//!
//! The loaded library remains responsible for finding `libjvm` and Hadoop
//! classes. Put `${JAVA_HOME}/lib/server` on the platform loader search path
//! and set `CLASSPATH` as described in the crate documentation before the
//! first use.
//!
//! # Trust
//!
//! Loading a native library runs its initialization code. `libhdfs` and the
//! JVM are trusted components of the application, so the search paths above
//! must point to trusted installations.
//!
//! # Panics
//!
//! The `hdfs_*` functions load `libhdfs` on first use. If loading fails, they
//! panic with the underlying [`LoadError`]. Call [`load`] or [`load_from`] and
//! handle the error if the application needs to report a missing runtime
//! without panicking.

use std::env;
use std::error::Error;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

#[cfg(target_os = "windows")]
const LIBHDFS_FILE_NAME: &str = "hdfs.dll";
#[cfg(target_os = "macos")]
const LIBHDFS_FILE_NAME: &str = "libhdfs.dylib";
#[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
const LIBHDFS_FILE_NAME: &str = "libhdfs.so";

/// An error returned while loading `libhdfs`.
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
}

impl LoadError {
    fn open(path: &Path, source: libloading::Error) -> Self {
        Self::Open {
            path: path.to_path_buf(),
            source,
        }
    }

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
            Self::AlreadyLoaded { .. } => None,
        }
    }
}

/// A loaded `libhdfs` and the resolved functions of the selected ABI.
///
/// The handle is owned by the process-wide runtime. It stays valid for the
/// lifetime of the process, and holds both the platform library and the
/// function pointers resolved from it.
pub struct Library {
    // Keep the platform library alive for as long as any resolved pointer is
    // reachable through this handle.
    _library: libloading::Library,
    path: PathBuf,
    #[allow(dead_code)] // Only read by the generated ABI wrappers.
    abi: Abi,
}

impl Library {
    fn open(path: &Path) -> Result<Self, LoadError> {
        // SAFETY: the caller of the public loading functions is responsible for
        // pointing at a trusted libhdfs installation. The handle is retained
        // by the returned `Library`, so all resolved pointers stay valid.
        let library = unsafe { libloading::Library::new(path) }
            .map_err(|source| LoadError::open(path, source))?;
        // SAFETY: `library` stays alive in the returned value, and every
        // resolved pointer is used only through that value.
        let abi = unsafe { Abi::load(&library, path)? };
        Ok(Self {
            _library: library,
            path: path.to_path_buf(),
            abi,
        })
    }

    fn open_default() -> Result<Self, LoadError> {
        if let Some(lib_dir) = env::var_os("HDFS_LIB_DIR") {
            return Self::open(&PathBuf::from(lib_dir).join(LIBHDFS_FILE_NAME));
        }
        if let Some(hadoop_home) = env::var_os("HADOOP_HOME") {
            return Self::open(
                &PathBuf::from(hadoop_home)
                    .join("lib")
                    .join("native")
                    .join(LIBHDFS_FILE_NAME),
            );
        }
        Self::open(Path::new(LIBHDFS_FILE_NAME))
    }

    /// Returns the path or loader name used to open this library.
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl fmt::Debug for Library {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Library")
            .field("path", &self.path)
            .finish_non_exhaustive()
    }
}

static LIBRARY: OnceLock<Library> = OnceLock::new();
static LOAD_LOCK: Mutex<()> = Mutex::new(());

/// Load `libhdfs` using the documented search order and return its handle.
///
/// The first successful load is kept for the lifetime of the process. Later
/// calls return the existing handle without opening the library again. If a
/// previous attempt failed, the next call tries again.
pub fn load() -> Result<&'static Library, LoadError> {
    init(Library::open_default)
}

/// Load `libhdfs` from `path` and return its handle.
///
/// Like [`load`], the first successful load is kept for the lifetime of the
/// process. If a library is already loaded from a different path, this returns
/// [`LoadError::AlreadyLoaded`] instead of silently using the other library.
pub fn load_from(path: impl AsRef<Path>) -> Result<&'static Library, LoadError> {
    let path = path.as_ref().to_path_buf();
    let library = init(|| Library::open(&path))?;
    if library.path() == path {
        Ok(library)
    } else {
        Err(LoadError::AlreadyLoaded {
            loaded: library.path().to_path_buf(),
            requested: path,
        })
    }
}

/// Returns whether a `libhdfs` has been loaded in this process.
pub fn is_loaded() -> bool {
    LIBRARY.get().is_some()
}

/// Returns the loaded `libhdfs`, if any.
pub fn library() -> Option<&'static Library> {
    LIBRARY.get()
}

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

#[allow(dead_code)] // Only used when at least one version feature is enabled.
pub(crate) fn with_abi<R>(f: impl FnOnce(&Abi) -> R) -> R {
    match init(Library::open_default) {
        Ok(library) => f(&library.abi),
        Err(error) => panic!(
            "hdfs-sys: libhdfs could not be loaded at first use: {error}\n\
             Set HDFS_LIB_DIR or HADOOP_HOME, put libhdfs on the platform loader search path, \
             or call `hdfs_sys::runtime::load()` before using an HDFS function to handle \
             this error without a panic."
        ),
    }
}

/// Symbol tables for the ABI modules that declare functions.
///
/// A new `hdfs_*` feature only needs an entry here when its module adds
/// functions; version modules without declarations have no symbol table.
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
