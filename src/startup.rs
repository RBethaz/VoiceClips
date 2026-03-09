use std::process::Command;

const REGISTRY_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
const REGISTRY_VALUE: &str = "VoiceClips";

pub fn enable_startup() -> bool {
    let exe_path = match std::env::current_exe() {
        Ok(p) => p.to_string_lossy().to_string(),
        Err(_) => {
            println!("[ERR] Impossible de trouver le chemin de l'executable.");
            return false;
        }
    };

    let result = Command::new("reg")
        .args([
            "add",
            REGISTRY_KEY,
            "/v",
            REGISTRY_VALUE,
            "/t",
            "REG_SZ",
            "/d",
            &exe_path,
            "/f",
        ])
        .output();

    match result {
        Ok(output) if output.status.success() => true,
        _ => {
            println!("[ERR] Impossible d'ajouter VoiceClips au demarrage.");
            false
        }
    }
}

pub fn disable_startup() -> bool {
    let result = Command::new("reg")
        .args(["delete", REGISTRY_KEY, "/v", REGISTRY_VALUE, "/f"])
        .output();

    match result {
        Ok(output) if output.status.success() => true,
        _ => {
            println!("[ERR] Impossible de retirer VoiceClips du demarrage.");
            false
        }
    }
}
