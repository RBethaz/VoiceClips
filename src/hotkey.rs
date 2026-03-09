use enigo::{Direction, Enigo, Key, Keyboard, Settings};

pub fn parse_key(name: &str) -> Option<Key> {
    match name {
        "ctrl" | "control" => Some(Key::Control),
        "shift" => Some(Key::Shift),
        "alt" => Some(Key::Alt),
        "meta" | "win" | "super" => Some(Key::Meta),
        "tab" => Some(Key::Tab),
        "space" => Some(Key::Space),
        "enter" | "return" => Some(Key::Return),
        "escape" | "esc" => Some(Key::Escape),
        "backspace" => Some(Key::Backspace),
        "delete" | "del" => Some(Key::Delete),
        "up" => Some(Key::UpArrow),
        "down" => Some(Key::DownArrow),
        "left" => Some(Key::LeftArrow),
        "right" => Some(Key::RightArrow),
        "home" => Some(Key::Home),
        "end" => Some(Key::End),
        "pageup" => Some(Key::PageUp),
        "pagedown" => Some(Key::PageDown),
        "f1" => Some(Key::F1),
        "f2" => Some(Key::F2),
        "f3" => Some(Key::F3),
        "f4" => Some(Key::F4),
        "f5" => Some(Key::F5),
        "f6" => Some(Key::F6),
        "f7" => Some(Key::F7),
        "f8" => Some(Key::F8),
        "f9" => Some(Key::F9),
        "f10" => Some(Key::F10),
        "f11" => Some(Key::F11),
        "f12" => Some(Key::F12),
        s if s.len() == 1 => Some(Key::Unicode(s.chars().next().unwrap())),
        _ => None,
    }
}

pub fn parse_shortcut(shortcut: &str) -> Option<Vec<Key>> {
    let keys: Vec<&str> = shortcut.split('+').map(|s| s.trim()).collect();
    if keys.is_empty() {
        return None;
    }
    let mut result = Vec::new();
    for key_name in &keys {
        match parse_key(&key_name.to_lowercase()) {
            Some(k) => result.push(k),
            None => return None,
        }
    }
    Some(result)
}

pub fn format_shortcut(shortcut: &str) -> String {
    shortcut
        .split('+')
        .map(|s| {
            let s = s.trim();
            let lower = s.to_lowercase();
            match lower.as_str() {
                "ctrl" | "control" => "Ctrl".to_string(),
                "shift" => "Shift".to_string(),
                "alt" => "Alt".to_string(),
                "meta" | "win" | "super" => "Win".to_string(),
                _ => s.to_uppercase(),
            }
        })
        .collect::<Vec<_>>()
        .join("+")
}

pub fn trigger_replay(shortcut: &[Key], shortcut_display: &str) {
    let mut enigo = Enigo::new(&Settings::default()).expect("Failed to create Enigo instance");

    println!(
        "\n[!] Phrase detectee ! Declenchement du raccourci ({})...",
        shortcut_display
    );

    let (modifiers, final_key) = shortcut.split_at(shortcut.len() - 1);

    for key in modifiers {
        let _ = enigo.key(*key, Direction::Press);
    }
    if let Some(key) = final_key.first() {
        let _ = enigo.key(*key, Direction::Click);
    }
    for key in modifiers.iter().rev() {
        let _ = enigo.key(*key, Direction::Release);
    }

    println!("[OK] Raccourci {} envoye !", shortcut_display);
}
