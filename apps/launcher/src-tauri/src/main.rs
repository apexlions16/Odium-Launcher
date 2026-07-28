fn main() {
    if let Err(error) = odium_launcher_lib::run() {
        eprintln!("Odium Launcher başlatılamadı: {error}");
        std::process::exit(1);
    }
}
