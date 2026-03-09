use serde::{Deserialize, Serialize};
use std::io::{self, BufRead, Write};

use crate::hotkey::{format_shortcut, parse_shortcut};

const CONFIG_FILE: &str = "config.json";

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    Fr,
    En,
}

impl Language {
    pub fn model_url(&self) -> &'static str {
        match self {
            Language::Fr => "https://alphacephei.com/vosk/models/vosk-model-small-fr-0.22.zip",
            Language::En => "https://alphacephei.com/vosk/models/vosk-model-small-en-us-0.15.zip",
        }
    }

    pub fn model_dir(&self) -> &'static str {
        match self {
            Language::Fr => "model-fr",
            Language::En => "model-en",
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Language::Fr => "Francais",
            Language::En => "English",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub trigger_phrase: String,
    pub language: Language,
    pub shortcut: String,
    #[serde(default)]
    pub startup: bool,
}

impl Config {
    pub fn load() -> Option<Config> {
        let data = std::fs::read_to_string(CONFIG_FILE).ok()?;
        serde_json::from_str(&data).ok()
    }

    pub fn save(&self) {
        let data = serde_json::to_string_pretty(self).expect("Failed to serialize config");
        std::fs::write(CONFIG_FILE, data).expect("Failed to write config file");
    }
}

pub fn prompt_trigger_phrase() -> String {
    let stdin = io::stdin();
    loop {
        print!("Entrez votre phrase de declenchement : ");
        io::stdout().flush().unwrap();
        let mut line = String::new();
        stdin.lock().read_line(&mut line).unwrap();
        let phrase = line.trim().to_lowercase();
        if phrase.is_empty() {
            println!("La phrase ne peut pas etre vide !");
            continue;
        }
        return phrase;
    }
}

pub fn prompt_language() -> Language {
    loop {
        println!("Choisissez la langue / Choose language :");
        println!("  1) Francais");
        println!("  2) English");
        print!("Votre choix (1/2) : ");
        io::stdout().flush().unwrap();
        let mut line = String::new();
        io::stdin().lock().read_line(&mut line).unwrap();
        match line.trim() {
            "1" | "fr" => return Language::Fr,
            "2" | "en" => return Language::En,
            _ => println!("Choix invalide, reessayez."),
        }
    }
}

pub fn prompt_shortcut() -> String {
    loop {
        println!("Entrez votre raccourci clavier (ex: ctrl+shift+s, alt+f10, ctrl+alt+r) :");
        print!("> ");
        io::stdout().flush().unwrap();
        let mut line = String::new();
        io::stdin().lock().read_line(&mut line).unwrap();
        let shortcut = line.trim().to_lowercase();
        if shortcut.is_empty() {
            println!("Le raccourci ne peut pas etre vide !");
            continue;
        }
        match parse_shortcut(&shortcut) {
            Some(keys) if !keys.is_empty() => {
                println!("Raccourci reconnu : {}", format_shortcut(&shortcut));
                return shortcut;
            }
            _ => {
                println!("Raccourci invalide ! Utilisez le format : touche1+touche2+...");
                println!("Touches disponibles : ctrl, shift, alt, win, a-z, 0-9, f1-f12,");
                println!("  space, tab, enter, escape, delete, up, down, left, right, etc.");
            }
        }
    }
}
