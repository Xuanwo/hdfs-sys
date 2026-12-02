#![cfg(all(feature = "runtime", not(feature = "vendored"), feature = "hdfs_2_2"))]

use std::any::Any;
use std::ffi::CString;
use std::panic::{catch_unwind, AssertUnwindSafe};

mod common;

use hdfs_sys::runtime::{self, LoadError};

#[test]
fn reports_missing_library_instead_of_calling_an_unresolved_pointer() {
    let empty_dir = std::env::temp_dir().join(format!(
        "hdfs-sys-empty-{}-{}",
        std::process::id(),
        std::thread::current().name().unwrap_or("test")
    ));
    std::fs::create_dir_all(&empty_dir).expect("create empty library directory");
    std::env::set_var("HDFS_LIB_DIR", &empty_dir);
    std::env::remove_var("HADOOP_HOME");

    let error =
        unsafe { runtime::load() }.expect_err("an empty HDFS_LIB_DIR cannot provide libhdfs");
    assert!(matches!(error, LoadError::Open { .. }), "{error}");
    assert!(!runtime::is_loaded());

    let name = CString::new("namenode.invalid").expect("CString");
    let panic = catch_unwind(AssertUnwindSafe(|| unsafe {
        hdfs_sys::hdfsConnect(name.as_ptr(), 8020)
    }))
    .expect_err("first use without libhdfs must report the load failure");

    let message = panic_message(panic);
    assert!(
        message.contains("libhdfs could not be loaded at first use"),
        "unexpected panic message: {message}"
    );
    assert!(
        message.contains("HDFS_LIB_DIR"),
        "panic should describe how to fix the missing runtime: {message}"
    );
    assert!(!runtime::is_loaded());

    // A failed attempt must not poison the process: an application can recover
    // by pointing load_from at a valid installation afterwards.
    let library = common::build_stub(None);
    unsafe { runtime::load_from(&library) }.expect("a valid library loads after a failure");
    assert_eq!(
        runtime::path(),
        Some(std::fs::canonicalize(&library).unwrap().as_path())
    );
    assert!(runtime::is_loaded());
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
