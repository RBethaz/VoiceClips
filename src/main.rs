mod audio;
mod config;
mod hotkey;
mod model;
mod startup;

use std::io::{self, BufRead};
use std::sync::{Arc, Mutex};

use audio::start_listening;
use config::{prompt_language, prompt_shortcut, prompt_trigger_phrase, Config};
use hotkey::{format_shortcut, parse_shortcut};
use startup::{disable_startup, enable_startup};

fn main() {
    // Always set working directory to the exe's folder so relative paths
    // (config.json, model-fr/, model-en/) work even when launched at startup.
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            let _ = std::env::set_current_dir(exe_dir);
        }
    }

    // --- Load or create config ---
    let mut config = match Config::load() {
        Some(cfg) => {
            if parse_shortcut(&cfg.shortcut).is_none() {
                eprintln!(
                    "Raccourci invalide dans la config : \"{}\". Lancez /shortcut pour corriger.",
                    cfg.shortcut
                );
            }
            println!(
                "Configuration chargee : langue={}, phrase=\"{}\", raccourci={}",
                cfg.language.display_name(),
                cfg.trigger_phrase,
                format_shortcut(&cfg.shortcut)
            );
            cfg
        }
        None => {
            println!("=== Bienvenue dans VoiceClips ! ===");
            println!("Aucune configuration trouvee. Configuration initiale...");
            println!();

            let lang = prompt_language();
            println!();
            let phrase = prompt_trigger_phrase();
            println!();
            let shortcut = prompt_shortcut();

            let cfg = Config {
                trigger_phrase: phrase,
                language: lang,
                shortcut,
                startup: false,
            };
            cfg.save();
            println!("Configuration sauvegardee !");
            println!();
            cfg
        }
    };

    // Disable all Vosk internal logging
    unsafe { vosk_sys::vosk_set_log_level(-2) };

    let trigger_phrase = Arc::new(Mutex::new(config.trigger_phrase.clone()));
    let shortcut_keys = Arc::new(Mutex::new(
        parse_shortcut(&config.shortcut).unwrap_or_default(),
    ));
    let shortcut_display = Arc::new(Mutex::new(format_shortcut(&config.shortcut)));

    println!("=== VoiceClips ===");
    println!("Langue    : {}", config.language.display_name());
    println!("Phrase    : \"{}\"", trigger_phrase.lock().unwrap());
    println!("Raccourci : {}", shortcut_display.lock().unwrap());
    println!(
        "Demarrage : {}",
        if config.startup { "active" } else { "desactive" }
    );
    println!("Commandes : /setup, /shortcut, /language, /startup, /quit");
    println!();

    // Start audio listening
    let mut _stream = start_listening(
        Arc::clone(&shortcut_keys),
        Arc::clone(&shortcut_display),
        config.language,
        Arc::clone(&trigger_phrase),
    );
    println!("[*] Capture audio demarree. Parlez dans votre micro !");
    println!();

    // --- Listen for commands on stdin ---
    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => continue,
        };
        let cmd = line.trim().to_lowercase();

        match cmd.as_str() {
            "/setup" => {
                let new_phrase = prompt_trigger_phrase();
                config.trigger_phrase = new_phrase.clone();
                config.save();
                *trigger_phrase.lock().unwrap() = new_phrase.clone();
                println!("Phrase mise a jour : \"{}\"", new_phrase);
                println!();
            }
            "/shortcut" => {
                let new_shortcut = prompt_shortcut();
                config.shortcut = new_shortcut.clone();
                config.save();
                *shortcut_keys.lock().unwrap() =
                    parse_shortcut(&new_shortcut).unwrap_or_default();
                *shortcut_display.lock().unwrap() = format_shortcut(&new_shortcut);
                println!("Raccourci mis a jour : {}", format_shortcut(&new_shortcut));
                println!();
            }
            "/language" => {
                let new_lang = prompt_language();
                if new_lang == config.language {
                    println!("Langue deja selectionnee : {}", new_lang.display_name());
                    println!();
                    continue;
                }
                config.language = new_lang;
                config.save();

                println!(
                    "[*] Changement de langue vers {}...",
                    new_lang.display_name()
                );

                drop(_stream);
                _stream = start_listening(
                    Arc::clone(&shortcut_keys),
                    Arc::clone(&shortcut_display),
                    new_lang,
                    Arc::clone(&trigger_phrase),
                );
                println!(
                    "[*] Capture audio redemarree avec le modele {}.",
                    new_lang.display_name()
                );
                println!();
            }
            "/startup" => {
                if config.startup {
                    if disable_startup() {
                        config.startup = false;
                        config.save();
                        println!("[OK] VoiceClips ne se lancera plus au demarrage de Windows.");
                    }
                } else if enable_startup() {
                    config.startup = true;
                    config.save();
                    println!("[OK] VoiceClips se lancera au demarrage de Windows.");
                }
                println!();
            }
            "/quit" => {
                println!("Fermeture de VoiceClips...");
                std::process::exit(0);
            }
            "" => {}
            _ => {
                println!(
                    "Commande inconnue : '{}'. Commandes : /setup, /shortcut, /language, /startup, /quit",
                    line.trim()
                );
            }
        }
    }
}
