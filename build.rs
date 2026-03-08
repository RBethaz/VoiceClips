fn main() {
    println!(
        "cargo:rustc-link-search=native={}",
        std::path::Path::new("vosk-win64-0.3.45")
            .canonicalize()
            .expect("vosk-win64-0.3.45 directory not found")
            .display()
    );
}
