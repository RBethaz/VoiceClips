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

## Installation

### Option 1 : Télécharger la release (recommandé)

1. Rendez-vous sur la page [Releases](https://github.com/RBethaz/VoiceClips/releases)
2. Téléchargez `VoiceClips-v1.0.0-windows-x64.zip`
3. Extrayez le ZIP dans un dossier de votre choix
4. Lancez `voice_clips.exe`

C'est tout ! Pas besoin d'installer Rust ni de compiler quoi que ce soit.

Au premier lancement, VoiceClips vous guide pour configurer :
1. La **langue** (Français / English)
2. La **phrase de déclenchement** (ex: "clip ça", "save that")
3. Le **raccourci clavier** (ex: `ctrl+shift+s`, `alt+f10`)

Le modèle de reconnaissance vocale (~40 Mo) est téléchargé automatiquement.

### Option 2 : Compiler depuis les sources

<details>
<summary>Pour les développeurs</summary>

#### Prérequis

- [Rust](https://rustup.rs/) (édition 2021+)
- Un microphone

#### Étapes

1. Cloner le repo :
```bash
git clone https://github.com/RBethaz/VoiceClips.git
cd VoiceClips
```

2. Télécharger le [SDK Vosk (vosk-win64-0.3.45)](https://github.com/alphacep/vosk-api/releases) et l'extraire à la racine du projet.

3. Compiler et lancer :
```bash
cargo build --release
```

4. Copier les DLLs (`libvosk.dll`, `libgcc_s_seh-1.dll`, `libstdc++-6.dll`, `libwinpthread-1.dll`) à côté de l'exécutable, puis :
```bash
./target/release/voice_clips.exe
```

</details>

## Prérequis

- Windows 10/11
- Un microphone
- Un logiciel d'instant replay (AMD Adrenaline, NVIDIA ShadowPlay, OBS, etc.)
- Connexion internet (uniquement au premier lancement, pour télécharger le modèle vocal)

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
