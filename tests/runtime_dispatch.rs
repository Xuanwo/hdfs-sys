#![cfg(all(feature = "runtime", not(feature = "vendored"), feature = "hdfs_2_2"))]

mod common;

use std::ffi::CString;

use hdfs_sys::runtime::{self, LoadError};

#[test]
fn resolves_the_selected_abi_and_dispatches_hdfs_calls() {
    let library = common::build_stub(None);

    let loaded = runtime::load_from(&library).expect("the complete stub must load");
    assert!(runtime::is_loaded());
    assert_eq!(loaded.path(), library.as_path());
    assert_eq!(
        runtime::library().map(|library| library.path()),
        Some(library.as_path())
    );

    // A repeated load of the same library is idempotent.
    let loaded_again = runtime::load_from(&library).expect("loading the same library is a no-op");
    assert_eq!(loaded_again.path(), library.as_path());

    // Asking for a different library is reported instead of silently using the
    // one that is already loaded.
    let error = runtime::load_from("/nonexistent/libhdfs.so")
        .expect_err("a different library path must be rejected");
    assert!(matches!(error, LoadError::AlreadyLoaded { .. }), "{error}");

    let name_node = CString::new("namenode.invalid").expect("CString");
    let path = CString::new("/hello").expect("CString");

    let fs = unsafe { hdfs_sys::hdfsConnect(name_node.as_ptr(), 8020) };
    assert!(!fs.is_null(), "the stub should return a connection handle");

    let file = unsafe { hdfs_sys::hdfsOpenFile(fs, path.as_ptr(), 0, 0, 0, 0) };
    assert!(!file.is_null(), "the stub should return a file handle");

    let mut buffer = [0_u8; 16];
    let read =
        unsafe { hdfs_sys::hdfsRead(fs, file, buffer.as_mut_ptr().cast(), buffer.len() as i32) };
    assert_eq!(read, 6);
    assert_eq!(&buffer[..5], b"hello");

    assert_eq!(unsafe { hdfs_sys::hdfsCloseFile(fs, file) }, 0);
    assert_eq!(unsafe { hdfs_sys::hdfsDisconnect(fs) }, 0);
}
