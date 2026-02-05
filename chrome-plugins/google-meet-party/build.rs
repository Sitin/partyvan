use std::{env, fs::{create_dir_all, remove_dir_all}, path::Path, process::Command};

use fs_extra::dir::{CopyOptions, copy};

fn main() {
    let manifest_dir = env::var_os("CARGO_MANIFEST_DIR").expect("`CARGO_MANIFEST_DIR` variable is not set!");
    let manifest_dir = Path::new(&manifest_dir);

    // Install NPM dependencies
    let out = Command::new("npm").args(["install"]).current_dir(manifest_dir).output().expect("Can't execute `npm install`");
    println!("`npm install`:\n{}", String::from_utf8_lossy(&out.stderr));
    if !out.status.success() {
        panic!("Can't install NPM dependencies.");
    }

    // Build plugin
    let dist_dir = manifest_dir.join("dist");
    _ = remove_dir_all(&dist_dir);
    Command::new("npm").args(["run", "build"]).current_dir(manifest_dir).output().expect("Can't execute `npm run build`");
    println!("`npm run build`:\n{}", String::from_utf8_lossy(&out.stderr));
    if !out.status.success() {
        panic!("Can't build Google Chrome plugin.");
    }
    if !dist_dir.exists() {
        panic!("Unable to build `dist`!");
    }

    // Define directory names
    let project_base_path = manifest_dir
        .parent().expect("Can't resolve base path")
        .parent().expect("Can't resolve base path");
    let target_dir = project_base_path
        .join("target");
    let output_dir = target_dir
        .join("chrome-plugins")
        .join("google-meet-party");

    // Prepare output directory
    _ = remove_dir_all(&output_dir);
    create_dir_all(&output_dir).expect("Can't create output directory!");

    // Copy distribution
    let options = CopyOptions::new().content_only(true);
    copy(&dist_dir, &output_dir, &options).expect("Can't copy `dist` to output directory!");
}
