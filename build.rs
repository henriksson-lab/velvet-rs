use std::{env, fs, path::PathBuf};

fn setting(name: &str, default: usize, upper: usize) -> usize {
    println!("cargo:rerun-if-env-changed={name}");
    match env::var(name) {
        Ok(value) => value
            .parse::<usize>()
            .ok()
            .filter(|value| (1..=upper).contains(value))
            .unwrap_or_else(|| panic!("{name} must be an integer between 1 and {upper}")),
        Err(env::VarError::NotPresent) => default,
        Err(error) => panic!("could not read {name}: {error}"),
    }
}

fn main() {
    let kmer = setting("VELVET_MAX_KMER_LENGTH", 127, i32::MAX as usize / 2);
    let categories = setting("VELVET_CATEGORIES", 2, 62);
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo provides OUT_DIR"));
    fs::write(
        output.join("velvet_config.rs"),
        format!(
            "pub const MAXKMERLENGTH: i32 = {kmer};\npub const CATEGORIES: i32 = {categories};\n"
        ),
    )
    .expect("write Velvet configuration");
}
