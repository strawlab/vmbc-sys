# vmbc-sys

[![Crates.io](https://img.shields.io/crates/v/vmbc-sys.svg)](https://crates.io/crates/vmbc-sys)

Rust wrapper of the Vimba X library for Allied Vision cameras

The library of VmbC is not linked. It is loaded when the program runs, so this
crate builds without Vimba X. Vimba X exists for 64-bit Linux, macOS and
Windows, and the bindings are for these. They are generated from Vimba X
2024-1 and are also for Vimba X 2026-4. With Vimba X 2023-4, which is the
newest for macOS, three error codes have other numbers. The documentation of
the crate lists them.

## Run the example

`examples/synchronous-grab.rs` lists the cameras and grabs a frame from the
first one:

    cargo run --example synchronous-grab

The example loads the library of VmbC from where Vimba X 2024-1 installs it. To
load another one, give its path:

    cargo run --example synchronous-grab -- /opt/VimbaX_2024-1/api/lib/libVmbC.so

### Without a camera

Vimba X 2026-4 has a transport layer with three simulated cameras. To use only
that one, so that the example does not open a real camera, put links to its
files in a directory of their own and point `GENICAM_GENTL64_PATH` there:

    mkdir simulator
    ln -s /opt/VimbaX_2026-4/cti/VimbaCameraSimulatorTL* simulator/
    GENICAM_GENTL64_PATH=$PWD/simulator cargo run --example synchronous-grab -- /opt/VimbaX_2026-4/api/lib/libVmbC.so

With `GENICAM_GENTL64_PATH=/opt/VimbaX_2026-4/cti` the other transport layers
of Vimba X are loaded too, and the simulated cameras come after the real ones.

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

## Releases

Releases are made by [release-plz](https://release-plz.dev/). After CI passes
on `main`, release-plz prepares or updates a pull request with the next version
and its `CHANGELOG.md` entry. Once that pull request is merged and CI passes
on the merged commit, release-plz publishes the crate to crates.io and tags
the release.

The version and the changelog are computed from the commit messages, so these
must follow [Conventional Commits](https://www.conventionalcommits.org/):
`feat:` for a new feature, `fix:` for a bug fix, `perf:` for a speedup,
`deprecated:` for a deprecation, `changed:` for another change to what the
crate does or requires, `chore(deps):` for a dependency update and `docs:` for
documentation, with `!` after the type (`feat!:`) for a breaking change. A new
version of libloading is a breaking change, because its types are part of the
API of this crate. Other commits that do not change the published crate (`ci:`,
`test:`, `chore:`, `style:`, `build:`) are left out of the changelog.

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
