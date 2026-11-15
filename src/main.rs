slint::include_modules!();

fn run() -> Result<(), Box<dyn std::error::Error>> {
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
