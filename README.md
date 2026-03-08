# VoiceClips

Outil Windows qui écoute votre micro en continu et déclenche automatiquement le **replay instantané** lorsque vous dites **"Claude enregistre"**.

Compatible **AMD Adrenaline** (Ctrl+Shift+S) et **NVIDIA ShadowPlay** (Alt+F10).

Idéal pour sauvegarder un moment de gameplay sans toucher au clavier.

## Fonctionnement

1. Capture audio en temps réel via le micro par défaut
2. Reconnaissance vocale offline avec [Vosk](https://alphacephei.com/vosk/)
3. Détection de la phrase déclencheuse dans le flux audio
4. Simulation du raccourci clavier correspondant (AMD ou NVIDIA)

## Prérequis

- Windows 10/11
- [Rust](https://rustup.rs/) (édition 2021+)
- **AMD** : AMD Software Adrenaline avec l'instant replay activé, ou
- **NVIDIA** : GeForce Experience / NVIDIA App avec ShadowPlay activé
- Un microphone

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

### 3. Télécharger un modèle français

Téléchargez un modèle depuis [alphacephei.com/vosk/models](https://alphacephei.com/vosk/models) (ex: `vosk-model-small-fr-0.22`) et placez-le dans un dossier `model/` :

```
VoiceClips/
├── model/
│   ├── am/
│   ├── conf/
│   ├── graph/
│   └── ...
```

### 4. Compiler et lancer

```bash
cargo build --release
```

Copiez les DLLs nécessaires à côté de l'exécutable (`libvosk.dll`, `libgcc_s_seh-1.dll`, `libstdc++-6.dll`, `libwinpthread-1.dll`), puis :

```bash
./target/release/voice_clips.exe
```

## Utilisation

Par défaut, VoiceClips utilise le mode AMD. Passez `nvidia` en argument pour NVIDIA :

```bash
# AMD (défaut)
voice_clips.exe

# NVIDIA ShadowPlay
voice_clips.exe nvidia
```

Dites **"Claude enregistre"** dans votre micro et le replay sera déclenché automatiquement.

## Stack technique

- **Rust** — langage principal
- **[cpal](https://crates.io/crates/cpal)** — capture audio cross-platform
- **[vosk](https://crates.io/crates/vosk)** — reconnaissance vocale offline
- **[enigo](https://crates.io/crates/enigo)** — simulation de raccourcis clavier

## Licence

MIT
