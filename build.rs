fn main() {
    println!("cargo:rerun-if-changed=ui/main.slint");

    slint_build::compile("ui/main.slint").unwrap_or_else(|error| {
        eprintln!("Failed to compile Slint UI: {error}");
        std::process::exit(1);
    });
}
