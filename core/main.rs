use sigmaos_theme_core::{Component, Config, ThemeComponent};
fn main() {
    env_logger::init();
    let mut c = ThemeComponent::new(Config::default());
    if let Err(e) = c.initialize() {
        eprintln!("Failed: {}", e);
        std::process::exit(1);
    }
    println!("SigmaOS theme running");
    let _ = c.shutdown();
}
