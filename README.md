# vmbc-sys

[![Crates.io](https://img.shields.io/crates/v/vmbc-sys.svg)](https://crates.io/crates/vmbc-sys)

Rust wrapper of the Vimba X library for Allied Vision cameras

The library of VmbC is not linked. It is loaded when the program runs, so this
crate builds without Vimba X. Vimba X exists for 64-bit Linux, macOS and
Windows, and the bindings are for these. They are generated from Vimba X
2024-1 and are also for Vimba X 2026-4. With Vimba X 2023-4, which is the
newest for macOS, three error codes have other numbers. The documentation of
the crate lists them.

## Run example

There is an example of usage in `examples/synchronous-grab.rs`.

To run the example:

    cargo run --example synchronous-grab

## Test

    cargo test

One more test needs Vimba X, but no camera:

    VMBC_LIBRARY=/opt/VimbaX_2024-1/api/lib/libVmbC.so cargo test -- --include-ignored

## Regenerate the bindings

`src/bindings.rs` is generated from the headers of Vimba X, which are not in
this repository, by the program in `generate/`. It needs libclang and rustfmt:

    cargo run --manifest-path generate/Cargo.toml -- /opt/VimbaX_2024-1/api/include

The program also generates the bindings for the other platforms and checks that
they are the same, so it can run on any of them. What differs between the
platforms is written by hand, in `src/lib.rs`.

## Code of conduct

Anyone who interacts with this software in any space, including but not limited
to this GitHub repository, must follow our [code of
conduct](code_of_conduct.md).

## License

This crate is Copyright (C) 2021-2024 Andrew Straw <strawman@astraw.com>.

Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
http://www.apache.org/licenses/LICENSE-2.0> or the MIT license <LICENSE-MIT or
http://opensource.org/licenses/MIT>, at your option. This file may not be
copied, modified, or distributed except according to those terms.

Note that this license only covers this Rust crate. The underlying Vimba X library
has different license terms.
