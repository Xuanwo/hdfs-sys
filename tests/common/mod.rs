#![cfg(all(feature = "runtime", not(feature = "vendored"), feature = "hdfs_2_2"))]

use std::path::{Path, PathBuf};
use std::process::Command;

/// Compile the benign libhdfs stand-in used by the runtime loading tests.
///
/// `omit` is an optional preprocessor define such as
/// `OMIT_HDFS_GET_CAPACITY`, used to build a library with a missing symbol.
pub fn build_stub(omit: Option<&str>) -> PathBuf {
    let target_tmp = std::env::var_os("CARGO_TARGET_TMPDIR")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let dir = target_tmp.join(format!(
        "hdfs-sys-runtime-{}-{}",
        std::process::id(),
        omit.unwrap_or("full")
    ));
    std::fs::create_dir_all(&dir).expect("create test fixture directory");

    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let stub = manifest.join("tests/fixtures/libhdfs_stub.c");
    let header_dir = manifest.join("libhdfs/hdfs_3_3/include");
    let library = dir.join(if cfg!(target_os = "macos") {
        "libhdfs_stub.dylib"
    } else {
        "libhdfs_stub.so"
    });

    let compiler = std::env::var_os("CC").unwrap_or_else(|| "cc".into());
    let mut command = Command::new(compiler);
    if cfg!(target_os = "macos") {
        command.arg("-dynamiclib");
    } else {
        command.arg("-shared");
    }
    command
        .arg("-fPIC")
        .arg(format!("-I{}", header_dir.display()))
        .arg(&stub);
    if let Some(define) = omit {
        command.arg(format!("-D{define}"));
    }
    command.arg("-o").arg(&library);

    let output = command.output().expect("run the C compiler");
    assert!(
        output.status.success(),
        "failed to build the libhdfs test stub:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );

    library
}
