# Building from source

```sh
cargo build --release
```

The executable is `target/release/bare86`. `cargo test --release` runs the test
suite (it needs `/dev/kvm`).

The DLLs that run inside the guest (`guest/`, such as `glide2x.dll`) are
prebuilt and committed; rebuilding them needs `clang` and `lld`
(`guest/glide2x/build.sh`, `guest/opengl32/build.sh`, which also needs
Python).
