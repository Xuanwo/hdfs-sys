#![cfg(all(feature = "runtime", not(feature = "vendored"), feature = "hdfs_2_2"))]

mod common;

use hdfs_sys::runtime::{self, LoadError};

#[test]
fn reports_the_missing_symbol_without_exposing_a_partial_abi() {
    let library = common::build_stub(Some("OMIT_HDFS_GET_CAPACITY"));
    let canonical = std::fs::canonicalize(&library).expect("canonical stub path");

    let error =
        unsafe { runtime::load_from(&library) }.expect_err("the stub omits hdfsGetCapacity");
    match error {
        LoadError::MissingSymbol {
            symbol, abi, path, ..
        } => {
            assert_eq!(symbol, "hdfsGetCapacity");
            assert_eq!(abi, "hdfs_2_2");
            assert_eq!(path, canonical);
        }
        other => panic!("unexpected load error: {other:?}"),
    }

    assert!(
        !runtime::is_loaded(),
        "a library with an incomplete ABI must not be published"
    );
}
