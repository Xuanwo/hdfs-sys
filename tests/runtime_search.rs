#![cfg(all(feature = "runtime", not(feature = "vendored"), feature = "hdfs_2_2"))]

mod common;

use hdfs_sys::runtime;

#[test]
fn empty_hdfs_lib_dir_is_ignored_and_hadoop_home_is_used() {
    let stub = common::build_stub(None);
    let hadoop_home = stub
        .parent()
        .expect("stub has a parent")
        .join("hadoop-home");
    let native_dir = hadoop_home.join("lib").join("native");
    std::fs::create_dir_all(&native_dir).expect("create HADOOP_HOME native directory");
    let library = native_dir.join(platform_library_name());
    std::fs::copy(&stub, &library).expect("copy stub into HADOOP_HOME");

    std::env::set_var("HDFS_LIB_DIR", "");
    std::env::set_var("HADOOP_HOME", &hadoop_home);

    unsafe { runtime::load() }.expect("empty HDFS_LIB_DIR must fall through to HADOOP_HOME");
    assert_eq!(runtime::path(), Some(library.as_path()));
    assert_eq!(
        runtime::resolved_path(),
        Some(std::fs::canonicalize(&library).unwrap().as_path())
    );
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
