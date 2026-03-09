# VoiceClips

Outil Windows qui écoute votre micro en continu et déclenche automatiquement un **raccourci clavier** lorsque vous prononcez une **phrase personnalisée**.

Idéal pour sauvegarder un moment de gameplay (instant replay) sans toucher au clavier.

## Fonctionnement

1. Capture audio en temps réel via le micro par défaut
2. Reconnaissance vocale offline avec [Vosk](https://alphacephei.com/vosk/)
3. Détection de la phrase déclencheuse dans le flux audio
4. Simulation du raccourci clavier configuré

## Fonctionnalités

- **Phrase personnalisée** — choisissez la phrase qui déclenche le raccourci
- **Raccourci clavier libre** — configurez n'importe quelle combinaison de touches (Ctrl+Shift+S, Alt+F10, etc.)
- **Multi-langue** — Français et Anglais, avec téléchargement automatique du modèle vocal
- **Démarrage automatique** — option pour lancer VoiceClips au démarrage de Windows
- **Configuration persistante** — tout est sauvegardé dans `config.json`

## Prérequis

- Windows 10/11
- [Rust](https://rustup.rs/) (édition 2021+)
- Un microphone
- Un logiciel d'instant replay (AMD Adrenaline, NVIDIA ShadowPlay, OBS, etc.)
- Connexion internet (uniquement au premier lancement, pour télécharger le modèle vocal)

## Installation

### 1. Cloner le repo

```bash
git clone https://github.com/<ton-user>/VoiceClips.git
cd VoiceClips
```

### 2. Télécharger le SDK Vosk

Téléchargez [vosk-win64-0.3.45](https://github.com/alphacep/vosk-api/releases) et extrayez le contenu à la racine du projet :

```
VoiceClips/
├── vosk-win64-0.3.45/
│   └── libvosk.dll, vosk.lib, ...
```

### 3. Compiler et lancer

```bash
cargo build --release
```

Copiez les DLLs nécessaires à côté de l'exécutable (`libvosk.dll`, `libgcc_s_seh-1.dll`, `libstdc++-6.dll`, `libwinpthread-1.dll`), puis :

```bash
./target/release/voice_clips.exe
```

Au premier lancement, VoiceClips vous guide pour configurer :
1. La **langue** (Français / English)
2. La **phrase de déclenchement** (ex: "clip ça", "save that")
3. Le **raccourci clavier** (ex: `ctrl+shift+s`, `alt+f10`)

Le modèle vocal (~40 Mo) est téléchargé automatiquement.

## Commandes

Une fois lancé, tapez ces commandes dans la console :

| Commande    | Description                                      |
|-------------|--------------------------------------------------|
| `/setup`    | Changer la phrase de déclenchement                |
| `/shortcut` | Changer le raccourci clavier                      |
| `/language` | Changer la langue (FR/EN), re-télécharge le modèle si nécessaire |
| `/startup`  | Activer/désactiver le lancement au démarrage de Windows |
| `/quit`     | Quitter VoiceClips                                |

## Structure du projet

```
src/
├── main.rs      — point d'entrée, boucle de commandes
├── config.rs    — configuration, langue, prompts utilisateur
├── audio.rs     — capture micro, reconnaissance vocale Vosk
├── hotkey.rs    — parsing et simulation des raccourcis clavier
├── model.rs     — téléchargement et extraction des modèles Vosk
└── startup.rs   — registre Windows pour le démarrage automatique
```

## Stack technique

- **Rust** — langage principal
- **[cpal](https://crates.io/crates/cpal)** — capture audio cross-platform
- **[vosk](https://crates.io/crates/vosk)** — reconnaissance vocale offline
- **[enigo](https://crates.io/crates/enigo)** — simulation de raccourcis clavier
- **[reqwest](https://crates.io/crates/reqwest)** — téléchargement HTTP des modèles
- **[serde](https://crates.io/crates/serde)** / **[serde_json](https://crates.io/crates/serde_json)** — sérialisation de la configuration

## Licence

MIT
