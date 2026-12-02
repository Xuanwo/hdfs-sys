#![cfg(all(feature = "runtime", not(feature = "vendored"), feature = "hdfs_2_2"))]

mod common;

use std::any::Any;
use std::ffi::CString;
use std::panic::{catch_unwind, AssertUnwindSafe};

use hdfs_sys::runtime;

#[test]
fn hdfs_calls_require_a_completed_preload_and_do_not_open_implicitly() {
    let stub = common::build_stub(None);
    let hadoop_home = stub
        .parent()
        .expect("stub has a parent")
        .join("preload-required-hadoop-home");
    let native_dir = hadoop_home.join("lib").join("native");
    std::fs::create_dir_all(&native_dir).expect("create HADOOP_HOME native directory");
    let library = native_dir.join(platform_library_name());
    std::fs::copy(&stub, &library).expect("copy stub into HADOOP_HOME");

    std::env::remove_var("HDFS_LIB_DIR");
    std::env::set_var("HADOOP_HOME", &hadoop_home);

    let name = CString::new("namenode.invalid").expect("CString");
    let panic = catch_unwind(AssertUnwindSafe(|| unsafe {
        hdfs_sys::hdfsConnect(name.as_ptr(), 8020)
    }))
    .expect_err("an HDFS call before preload must fail clearly");
    let message = panic_message(panic);
    assert!(
        message.contains("libhdfs is not preloaded"),
        "unexpected panic message: {message}"
    );
    assert!(
        message.contains("refusing to open a native library implicitly"),
        "panic should state that no library was opened: {message}"
    );

    // The library was available through HADOOP_HOME, but the failed call above
    // must not have loaded it.
    assert!(!runtime::is_loaded());
    assert_eq!(runtime::path(), None);
    assert_eq!(runtime::resolved_path(), None);

    unsafe { runtime::load() }.expect("the available library can now be preloaded explicitly");
    assert_eq!(runtime::path(), Some(library.as_path()));
    assert_eq!(
        runtime::resolved_path(),
        Some(std::fs::canonicalize(&library).unwrap().as_path())
    );

    let fs = unsafe { hdfs_sys::hdfsConnect(name.as_ptr(), 8020) };
    assert!(!fs.is_null());
    assert_eq!(unsafe { hdfs_sys::hdfsDisconnect(fs) }, 0);
}

fn panic_message(payload: Box<dyn Any + Send>) -> String {
    if let Some(message) = payload.downcast_ref::<&str>() {
        (*message).to_string()
    } else if let Some(message) = payload.downcast_ref::<String>() {
        message.clone()
    } else {
        "<non-string panic>".to_string()
    }
}

fn platform_library_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "hdfs.dll"
    } else if cfg!(target_os = "macos") {
        "libhdfs.dylib"
    } else {
        "libhdfs.so"
    }
}
