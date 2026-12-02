#![cfg(all(feature = "runtime", feature = "vendored", feature = "hdfs_2_2"))]

use std::path::Path;

use hdfs_sys::runtime::{self, LoadError};

#[test]
fn preload_api_is_available_when_vendored_wins() {
    // The preload call documented for runtime builds must also compile and
    // succeed when feature unification selects the vendored linked library.
    unsafe { runtime::load() }.expect("vendored preload must be a successful no-op");
    assert!(runtime::is_loaded());
    assert_eq!(runtime::path(), None);
    assert_eq!(runtime::resolved_path(), None);

    let requested = Path::new("/nonexistent/libhdfs.so");
    let error = unsafe { runtime::load_from(requested) }
        .expect_err("vendored mode cannot replace the linked library");
    match error {
        LoadError::LinkedAtBuildTime { requested: path } => assert_eq!(path, requested),
        other => panic!("unexpected load error: {other:?}"),
    }

    // The HDFS API stays linked and available alongside the preload API.
    let _ = hdfs_sys::hdfsConnect;
}
