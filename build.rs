use std::{env, path::PathBuf};

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let projects_root = env::var_os("PETERSKY_CONTENT_PROJECTS_ROOT")
        .map(PathBuf::from)
        .map(|path| {
            if path.is_absolute() {
                path
            } else {
                manifest_dir.join(path)
            }
        })
        .unwrap_or_else(|| manifest_dir.join("content/projects"));

    println!("cargo:rerun-if-env-changed=PETERSKY_CONTENT_PROJECTS_ROOT");

    let report = content_compiler::compile_projects(
        projects_root,
        manifest_dir.join("content-schemas/v1"),
        out_dir,
    )
    .expect("public project content compilation failed");

    for path in report.inputs {
        println!("cargo:rerun-if-changed={}", path.display());
    }
    for warning in report.warnings {
        println!("cargo:warning={warning}");
    }
}
