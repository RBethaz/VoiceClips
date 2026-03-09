use std::path::Path;

use crate::config::Language;

pub fn ensure_model(lang: Language) {
    let model_dir = lang.model_dir();
    if Path::new(model_dir).exists() {
        return;
    }

    println!(
        "[*] Modele {} non trouve. Telechargement en cours...",
        lang.display_name()
    );
    println!("[*] URL : {}", lang.model_url());

    let response = reqwest::blocking::get(lang.model_url())
        .expect("Erreur lors du telechargement du modele");

    if !response.status().is_success() {
        panic!(
            "Echec du telechargement (HTTP {}). Verifiez votre connexion internet.",
            response.status()
        );
    }

    let bytes = response
        .bytes()
        .expect("Erreur lors de la lecture du telechargement");
    println!(
        "[*] Telechargement termine ({:.1} Mo). Extraction...",
        bytes.len() as f64 / 1_048_576.0
    );

    let cursor = std::io::Cursor::new(&bytes);
    let mut archive = zip::ZipArchive::new(cursor).expect("Erreur lors de l'ouverture du ZIP");

    std::fs::create_dir_all(model_dir).expect("Impossible de creer le dossier modele");

    let prefix = archive
        .file_names()
        .next()
        .unwrap_or("")
        .split('/')
        .next()
        .unwrap_or("")
        .to_string();

    for i in 0..archive.len() {
        let mut file = archive.by_index(i).unwrap();
        let full_name = file.name().to_string();

        let relative = if !prefix.is_empty() && full_name.starts_with(&prefix) {
            full_name[prefix.len()..].trim_start_matches('/')
        } else {
            &full_name
        };

        if relative.is_empty() {
            continue;
        }

        let out_path = Path::new(model_dir).join(relative);

        if file.is_dir() {
            std::fs::create_dir_all(&out_path).ok();
        } else {
            if let Some(parent) = out_path.parent() {
                std::fs::create_dir_all(parent).ok();
            }
            let mut out_file = std::fs::File::create(&out_path)
                .unwrap_or_else(|e| panic!("Impossible de creer {:?}: {}", out_path, e));
            std::io::copy(&mut file, &mut out_file).expect("Erreur d'extraction");
        }
    }

    println!(
        "[OK] Modele {} installe dans '{}'.",
        lang.display_name(),
        model_dir
    );
}
