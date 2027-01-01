//! Generates `src/bindings.rs` of vmbc-sys from the headers of Vimba X.
//!
//! ```text
//! cargo run --manifest-path generate/Cargo.toml -- /opt/VimbaX_2024-1/api/include
//! ```
//!
//! Nothing but the headers of VmbC and the headers that come with clang are
//! read, so the result does not depend on the platform this runs on.

mod doxygen;

use std::path::Path;

/// The bindings are the same for all of these, which is checked.
const TARGETS: [&str; 5] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-gnu",
];

/// For these, the bindings differ only in the signedness of two kinds of type,
/// which is checked.
///
/// The compiler of Microsoft makes every enumeration an `int` and `__int8` a
/// `char`. Other compilers choose `unsigned int` for an enumeration without
/// negative values, and VmbC has `signed char` where the other has `__int8`.
/// No function and no struct of VmbC has an enumeration as a type. They have
/// integers of fixed size, so what the enumerations are is of no consequence
/// to the ABI. Using `unsigned int` on all platforms gives the constants of an
/// enumeration the signedness of the integer type that VmbC passes them as.
const MSVC_TARGETS: [&str; 2] = ["x86_64-pc-windows-msvc", "aarch64-pc-windows-msvc"];

#[derive(Debug)]
struct Callbacks;

impl bindgen::callbacks::ParseCallbacks for Callbacks {
    fn process_comment(&self, comment: &str) -> Option<String> {
        Some(doxygen::to_markdown(comment))
    }
}

fn bindings(include: &Path, target: &str, formatter: bindgen::Formatter) -> String {
    let mut clang_args = vec![
        format!("--target={target}"),
        // Read no header of the platform, only those that come with clang.
        "-ffreestanding".into(),
        "-nostdlibinc".into(),
        format!("-I{}", include.display()),
    ];
    if target.contains("windows") {
        let stand_ins = Path::new(env!("CARGO_MANIFEST_DIR")).join("windows-include");
        clang_args.push(format!("-I{}", stand_ins.display()));
    }
    bindgen::Builder::default()
        .header_contents(
            "vmbc-sys.h",
            "#include <VmbC/VmbC.h>\n#include <VmbC/VmbConstants.h>\n",
        )
        .clang_args(clang_args)
        .rust_target(bindgen::RustTarget::stable(88, 0).expect("Rust 1.88 is known to bindgen"))
        .rust_edition(bindgen::RustEdition::Edition2024)
        .use_core()
        .ctypes_prefix("::core::ffi")
        .allowlist_file(r".*[/\\]VmbC[/\\][A-Za-z]+\.h")
        // These differ between Windows and the other platforms, and bindgen
        // does not know wide characters. `src/lib.rs` defines them.
        .blocklist_type("VmbFilePathChar_t")
        .blocklist_type("wchar_t")
        .blocklist_var("VMB_PATH_SEPARATOR_(CHAR|STRING)")
        // A `static const` of the header and no symbol of the library, which is
        // what bindgen takes it for. `src/lib.rs` defines it.
        .blocklist_var("gVmbHandle")
        .raw_line("use crate::VmbFilePathChar_t;")
        .dynamic_library_name("VimbaC")
        .default_enum_style(bindgen::EnumVariation::ModuleConsts)
        .bitfield_enum("VmbFeatureFlagsType")
        .bitfield_enum("VmbFrameFlagsType")
        .derive_partialeq(true)
        .derive_default(true)
        .generate_cstr(true)
        .wrap_unsafe_ops(true)
        .merge_extern_blocks(true)
        .parse_callbacks(Box::new(Callbacks))
        .formatter(formatter)
        .generate()
        .unwrap_or_else(|error| panic!("bindgen failed for {target}: {error}"))
        .to_string()
}

/// Panics with the first difference between the bindings for two targets.
fn assert_same(bindings: &str, reference: &str, target: &str, allowed: &str) {
    // Unformatted bindings are one long line. Items end in `;` or `}`.
    let items = |text: &str| text.replace(';', ";\n").replace('}', "}\n");
    let (bindings, reference) = (items(bindings), items(reference));
    if let Some((ours, theirs)) = bindings
        .lines()
        .zip(reference.lines())
        .find(|(a, b)| a != b)
    {
        panic!(
            "the bindings for {target} differ from those for {}{allowed}:\n{ours}\n{theirs}",
            TARGETS[0]
        );
    }
    assert_eq!(bindings.lines().count(), reference.lines().count());
}

fn main() {
    let mut args = std::env::args_os().skip(1);
    let (Some(include), None) = (args.next(), args.next()) else {
        eprintln!("usage: vmbc-sys-generate <Vimba X>/api/include");
        std::process::exit(2);
    };
    let include = Path::new(&include);
    assert!(
        include.join("VmbC/VmbC.h").is_file(),
        "no VmbC/VmbC.h in {}",
        include.display()
    );

    // What is compared is not formatted, so that a line that is broken in
    // another place is no difference.
    let unformatted = |target| bindings(include, target, bindgen::Formatter::None);
    let reference = unformatted(TARGETS[0]);
    for target in &TARGETS[1..] {
        assert_same(&unformatted(target), &reference, target, "");
    }
    let unsigned = |bindings: &str| {
        bindings
            .replace(":: core :: ffi :: c_int", ":: core :: ffi :: c_uint")
            .replace(":: core :: ffi :: c_char", ":: core :: ffi :: c_schar")
    };
    for target in MSVC_TARGETS {
        assert_same(
            &unsigned(&unformatted(target)),
            &unsigned(&reference),
            target,
            " in more than signedness",
        );
    }

    let out = Path::new(env!("CARGO_MANIFEST_DIR")).join("../src/bindings.rs");
    // The bindings are written as bindgen generates them. No line is changed.
    let formatted = bindings(include, TARGETS[0], bindgen::Formatter::Rustfmt);
    std::fs::write(&out, formatted)
        .unwrap_or_else(|error| panic!("cannot write {}: {error}", out.display()));
}
