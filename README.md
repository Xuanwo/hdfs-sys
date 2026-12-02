# hdfs-sys &emsp; [![Build Status]][actions] [![Latest Version]][crates.io]

[Build Status]: https://img.shields.io/github/actions/workflow/status/Xuanwo/hdfs-sys/ci.yml
[actions]: https://github.com/Xuanwo/hdfs-sys/actions?query=branch%3Amain
[Latest Version]: https://img.shields.io/crates/v/hdfs-sys.svg
[crates.io]: https://crates.io/crates/hdfs-sys

Bindings to `HDFS` Native C API.

Work with these bindings directly is boring and error proven, please use [hdrs](https://github.com/Xuanwo/hdrs) instead if ever possible.

## Supported Platforms

- Linux
- macOS
- Windows

## Supported Versions

To target a version of `libhdfs`, enable a Cargo features such as one of the following:

- `hdfs_2_2` : requires hdfs 2.2 or later releases.
- `hdfs_2_3`: requires hdfs 2.3 or later releases.
- `hdfs_2_4`: requires hdfs 2.4 or later releases.
- `hdfs_2_5`: requires hdfs 2.5 or later releases.
- `hdfs_2_6`: (**default**) requires hdfs 2.6 or later releases.
- `hdfs_2_7`: requires hdfs 2.7 or later releases.
- `hdfs_2_8`: requires hdfs 2.8 or later releases.
- `hdfs_2_9`: requires hdfs 2.9 or later releases.
- `hdfs_2_10`: requires hdfs 2.10 or later releases.
- `hdfs_3_0`: requires hdfs 3.0 or later releases.
- `hdfs_3_1`: requires hdfs 3.1 or later releases.
- `hdfs_3_2`: requires hdfs 3.2 or later releases.
- `hdfs_3_3`: requires hdfs 3.3 or later releases.

Please note:

- If you do not enable one of these features, the API provided by `hdfs_2_6` will be available by default.
- Enable one feature will also enable all features before it. For example, enable `hdfs_2_4` will also enable `hdfs_2_3` and `hdfs_2_2`.
- Too old version of hdfs could contain bugs or can't compile on your platform.

## Compile

`hdfs-sys` supports both dynamic link, static link and vendor:

- If `vendored` feature has been enabled, `hdfs-sys` will compile and link `libhdfs` in static.
- Use `HDFS_LIB_DIR` to specify the path of `libhdfs.so` or `libhdfs.a`
- Use `HDFS_STATIC=1` to choose to switch between dynamic link and static link
- If `HDFS_LIB_DIR` is not set, we will try to find `${HADOOP_HOME}/lib/native`
- If all env are empty, we will try to compile libhdfs and link it in static

### Runtime loading

Enable the `runtime` feature (off by default) to build `hdfs-sys` without a JVM
or a Hadoop installation. When `vendored` is not also enabled, the crate does
not link `libhdfs` or `libjvm`; the executable starts normally and the library
must be preloaded explicitly before the first HDFS call.

`hdfs-sys` looks for `libhdfs` in this order:

1. `$HDFS_LIB_DIR/libhdfs.so` (or the platform file name)
2. `$HADOOP_HOME/lib/native/libhdfs.so` (or the platform file name)
3. The platform loader search path (`LD_LIBRARY_PATH`, `DYLD_LIBRARY_PATH` where
   permitted, or `PATH` on Windows), using the bare library name

The platform file name is `libhdfs.so` on Linux, `libhdfs.dylib` on macOS, and
`hdfs.dll` on Windows. When `HDFS_LIB_DIR` or `HADOOP_HOME` is set, only that
directory is tried; an empty environment variable is treated as unset.
`HDFS_STATIC` is a build-time linking option and has no effect with `runtime`.

A path without a directory component is treated as a loader name and follows
the platform loader policy. An explicit path is absolute or contains a directory
component; it must already exist and is canonicalized before the canonical path
is passed to the system loader. A missing explicit path returns
`LoadError::Resolve` without opening a library in this crate. That check does not
constrain OS loader behavior.

`runtime::path()` reports the path or loader name requested by the successful
preload. `runtime::resolved_path()` reports the canonicalized form of the
explicit requested path passed to the system loader. It is not evidence of the
module that was actually loaded: OS loader policy can still redirect an explicit
path, including on macOS and Windows. It is `None` for a loader name, because the
platform loader does not provide a portable mapping back to the selected file.

Repeating the same request is always accepted. A different request is accepted
when its normalized request matches the accepted request; aliases are compared
as canonicalized requests, not as loaded modules. A loader name and an explicit
path are not equated, and hard links are different paths even when they share an
inode. For an explicit request the crate passes the canonical path to the system
loader without a crate-level search or fallback; the OS loader may still redirect
it according to its own policy.

Platform notes: on macOS, protected processes may ignore `DYLD_LIBRARY_PATH`;
use `HDFS_LIB_DIR` or `load_from` when the library is not installed in a loader
path. Windows Hadoop packages do not always include `hdfs.dll`, so set
`HDFS_LIB_DIR` or put the DLL on `PATH`. Automated loader tests run on Unix
because the test fixture is built with a Unix C toolchain; Windows runtime
support is build-checked in CI.

The loaded `libhdfs` still needs to find `libjvm` and the Hadoop jars, so keep
`${JAVA_HOME}/lib/server` on the platform loader path and set `CLASSPATH` as
described in [Runtime](#runtime).

Call `unsafe { hdfs_sys::runtime::load() }` or
`unsafe { hdfs_sys::runtime::load_from(path) }` to load explicitly and handle
failures as errors. They are unsafe because opening a native library runs its
initialization code; only trusted installations may be selected. HDFS calls do
not load implicitly: before a successful preload they panic with a clear error
without opening any library. The successfully loaded library is retained for the
lifetime of the process, and a failed preload can be retried.

The `vendored` feature takes precedence over `runtime` for linking when both are
enabled. The `runtime` module stays available so the preload call still
compiles under Cargo feature unification: `load()` is a successful no-op,
`is_loaded()` is `true`, `path()` and `resolved_path()` are `None`, and
`load_from()` returns `LoadError::LinkedAtBuildTime`. Cargo unifies features
across the dependency graph, so a dependency enabling `runtime` adds the preload
API to the final binary, while a dependency enabling `vendored` selects the
linked library.

For `hdrs` users: forward a default-off `runtime` feature from `hdrs` to
`hdfs-sys/runtime`, and expose an unsafe preload entry (for example
`ClientBuilder::load_runtime()`) that calls
`unsafe { hdfs_sys::runtime::load() }` and maps `LoadError` to `io::Error`.
Keep `connect()` safe instead of hiding the library trust contract inside it;
applications call the preload entry once before connecting. In a runtime-only
build, `connect()` before preload fails clearly without opening a library. In a
vendored build the linked library works without a preload.

## Dependencies

Without the `runtime` feature, this crate will link to `libjvm` dynamically.

To make this crate works correctly, please make sure the following env set correctly:

- `JAVA_HOME`: `hdfs-sys` will search path like `${JAVA_HOME}/lib/server` to link `libjvm`.

NOTE: `hdfs-sys` will ignore linking if `DOCS_RS` is set to build docs.

## Runtime

`hdfs-sys` uses JNI to call functions provided by jars that provided by hadoop releases. Please make sure `CLASSPATH` is set correctly before calling any functions provided by `hdfs-sys`:

```shell
export JAVA_HOME=/path/to/java
export HADOOP_HOME=/path/to/hadoop
export LD_LIBRARY_PATH=${JAVA_HOME}/lib/server
export CLASSPATH=$(find $HADOOP_HOME -iname "*.jar" | xargs echo | tr ' ' ':')
```

## Contributing

Check out the [CONTRIBUTING.md](./CONTRIBUTING.md) guide for more details on getting started with contributing to this project.

## Getting help

Submit [issues](https://github.com/Xuanwo/hdfs-sys/issues/new/choose) for bug report or asking questions in [discussion](https://github.com/Xuanwo/hdfs-sys/discussions/new?category=q-a).

## Related Projects

- [hdfs-rs](https://github.com/hyunsik/hdfs-rs/): libhdfs binding and wrapper APIs for Rust, not maintained since 2015.
- [fs-hdfs](https://github.com/yahoNanJing/fs-hdfs): forks based on [hdfs-rs](https://github.com/hyunsik/hdfs-rs/), C files are from hadoop `2.7.3`.
- [dataFusion-hdfs-native](https://github.com/datafusion-contrib/datafusion-hdfs-native): bindings of [libhdfs3](https://github.com/ClickHouse/libhdfs3/)

## Acknowledgment

This project is highly inspired by [clang-sys](https://github.com/KyleMayes/clang-sys)

#### License

<sup>
Licensed under <a href="./LICENSE">Apache License, Version 2.0</a>.
</sup>
