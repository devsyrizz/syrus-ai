slint::include_modules!();

fn run() -> Result<(), slint::PlatformError> {
    let ui = Counter::new()?;
    ui.run()?;
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("Application startup failed: {error}");
        std::process::exit(1);
    }
}
