#![cfg(all(feature = "runtime", not(feature = "vendored"), feature = "hdfs_2_2"))]

mod common;

use hdfs_sys::runtime::{self, LoadError};

#[test]
fn explicit_paths_are_validated_and_a_failed_preload_can_be_retried() {
    let missing = std::env::temp_dir().join(format!(
        "hdfs-sys-missing-{}-{}",
        std::process::id(),
        std::thread::current().name().unwrap_or("test")
    ));
    let missing = missing.join("libhdfs.so");

    let error = unsafe { runtime::load_from(&missing) }
        .expect_err("an explicit path that does not exist must not be opened");
    assert!(matches!(error, LoadError::Resolve { .. }), "{error}");
    assert!(!runtime::is_loaded());

    let empty_dir = missing
        .parent()
        .expect("missing path has a parent")
        .to_path_buf();
    std::fs::create_dir_all(&empty_dir).expect("create empty library directory");
    std::env::set_var("HDFS_LIB_DIR", &empty_dir);
    std::env::remove_var("HADOOP_HOME");

    let error = unsafe { runtime::load() }.expect_err("HDFS_LIB_DIR does not contain libhdfs");
    assert!(matches!(error, LoadError::Resolve { .. }), "{error}");
    assert!(!runtime::is_loaded());

    // A failed attempt must not poison the process: an application can recover
    // by pointing load_from at a valid installation afterwards.
    let library = common::build_stub(None);
    unsafe { runtime::load_from(&library) }.expect("a valid library loads after a failure");
    assert_eq!(runtime::path(), Some(library.as_path()));
    assert_eq!(
        runtime::resolved_path(),
        Some(std::fs::canonicalize(&library).unwrap().as_path())
    );
    assert!(runtime::is_loaded());
}
