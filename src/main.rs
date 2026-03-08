use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use enigo::{Direction, Enigo, Key, Keyboard, Settings};
use std::sync::{Arc, Mutex};
use vosk::{Model, Recognizer};

/// Size of the audio buffer before sending to Vosk (in samples at 16kHz).
/// 4000 samples = 250ms chunks.
const BUFFER_CHUNK_SIZE: usize = 4000;

/// The trigger phrase (lowercased) that activates instant replay.
const TRIGGER_PHRASE: &str = "claude enregistre";

/// Target sample rate for Vosk.
const TARGET_SAMPLE_RATE: u32 = 16000;

#[derive(Debug, Clone, Copy)]
enum GpuVendor {
    Amd,
    Nvidia,
}

fn trigger_replay(vendor: GpuVendor) {
    let mut enigo = Enigo::new(&Settings::default()).expect("Failed to create Enigo instance");

    match vendor {
        GpuVendor::Amd => {
            println!("\n[!] Phrase detectee ! Declenchement du replay AMD (Ctrl+Shift+S)...");
            let _ = enigo.key(Key::Control, Direction::Press);
            let _ = enigo.key(Key::Shift, Direction::Press);
            let _ = enigo.key(Key::Unicode('s'), Direction::Click);
            let _ = enigo.key(Key::Shift, Direction::Release);
            let _ = enigo.key(Key::Control, Direction::Release);
            println!("[OK] Raccourci Ctrl+Shift+S envoye !");
        }
        GpuVendor::Nvidia => {
            println!("\n[!] Phrase detectee ! Declenchement du replay NVIDIA (Alt+F10)...");
            let _ = enigo.key(Key::Alt, Direction::Press);
            let _ = enigo.key(Key::F10, Direction::Click);
            let _ = enigo.key(Key::Alt, Direction::Release);
            println!("[OK] Raccourci Alt+F10 envoye !");
        }
    }
}

/// Downsample audio from `from_rate` to `to_rate` (simple linear interpolation).
fn resample(samples: &[f32], from_rate: u32, to_rate: u32) -> Vec<f32> {
    if from_rate == to_rate {
        return samples.to_vec();
    }
    let ratio = from_rate as f64 / to_rate as f64;
    let output_len = (samples.len() as f64 / ratio) as usize;
    let mut output = Vec::with_capacity(output_len);
    for i in 0..output_len {
        let src_idx = i as f64 * ratio;
        let idx = src_idx as usize;
        let frac = src_idx - idx as f64;
        let sample = if idx + 1 < samples.len() {
            samples[idx] as f64 * (1.0 - frac) + samples[idx + 1] as f64 * frac
        } else {
            samples[idx.min(samples.len() - 1)] as f64
        };
        output.push(sample as f32);
    }
    output
}

/// Extract mono from interleaved multi-channel audio (take first channel).
fn to_mono(samples: &[f32], channels: u16) -> Vec<f32> {
    if channels == 1 {
        return samples.to_vec();
    }
    samples
        .chunks(channels as usize)
        .map(|frame| frame[0])
        .collect()
}

fn parse_gpu_vendor() -> GpuVendor {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(|s| s.to_lowercase()).as_deref() {
        Some("nvidia") | Some("--nvidia") => GpuVendor::Nvidia,
        Some("amd") | Some("--amd") => GpuVendor::Amd,
        Some(other) => {
            eprintln!(
                "GPU inconnu : '{}'. Utilisez 'amd' ou 'nvidia'. (defaut: amd)",
                other
            );
            GpuVendor::Amd
        }
        None => GpuVendor::Amd,
    }
}

fn main() {
    let vendor = parse_gpu_vendor();

    // Disable all Vosk internal logging
    unsafe { vosk_sys::vosk_set_log_level(-2) };

    println!("=== VoiceClips ({:?}) ===", vendor);
    println!("En attente de la phrase : \"{}\"", TRIGGER_PHRASE);
    println!();

    // --- Load Vosk model ---
    let model_path = "model";
    let model = Model::new(model_path).expect(
        "Impossible de charger le modele Vosk.\n\
         Telechargez un modele francais depuis https://alphacephei.com/vosk/models\n\
         et placez-le dans un dossier 'model' a cote de l'executable.",
    );

    let recognizer = Arc::new(Mutex::new(
        Recognizer::new(&model, TARGET_SAMPLE_RATE as f32)
            .expect("Impossible de creer le recognizer Vosk"),
    ));

    // --- Setup audio capture ---
    let host = cpal::default_host();
    let device = host
        .default_input_device()
        .expect("Aucun peripherique d'entree audio trouve");

    println!(
        "[*] Peripherique audio : {}",
        device.name().unwrap_or_default()
    );

    // Use the device's default/preferred config instead of forcing 16kHz mono
    let supported_config = device
        .default_input_config()
        .expect("Impossible d'obtenir la configuration audio par defaut");

    let device_sample_rate = supported_config.sample_rate().0;
    let device_channels = supported_config.channels();

    println!(
        "[*] Config audio : {} Hz, {} canal(aux)",
        device_sample_rate, device_channels
    );

    let config: cpal::StreamConfig = supported_config.into();

    let audio_buffer: Arc<Mutex<Vec<i16>>> =
        Arc::new(Mutex::new(Vec::with_capacity(BUFFER_CHUNK_SIZE)));
    let audio_buffer_clone = Arc::clone(&audio_buffer);
    let recognizer_clone = Arc::clone(&recognizer);

    let stream = device
        .build_input_stream(
            &config,
            move |data: &[f32], _: &cpal::InputCallbackInfo| {
                // Convert to mono
                let mono = to_mono(data, device_channels);
                // Resample to 16kHz
                let resampled = resample(&mono, device_sample_rate, TARGET_SAMPLE_RATE);
                // Convert f32 samples to i16 for Vosk
                let samples: Vec<i16> = resampled
                    .iter()
                    .map(|&s| (s * 32767.0).clamp(-32768.0, 32767.0) as i16)
                    .collect();

                let mut buffer = audio_buffer_clone.lock().unwrap();
                buffer.extend_from_slice(&samples);

                if buffer.len() >= BUFFER_CHUNK_SIZE {
                    let chunk: Vec<i16> = buffer.drain(..).collect();
                    drop(buffer);

                    let mut rec = recognizer_clone.lock().unwrap();

                    // Feed audio data to Vosk
                    let state = rec.accept_waveform(&chunk);

                    match state {
                        vosk::DecodingState::Running => {
                            let partial = rec.partial_result().partial;
                            if partial.to_lowercase().contains(TRIGGER_PHRASE) {
                                trigger_replay(vendor);
                                let _ = rec.final_result();
                            }
                        }
                        vosk::DecodingState::Finalized => {
                            let result = rec.result().single().map(|r| r.text.to_string());
                            if let Some(text) = result {
                                if text.to_lowercase().contains(TRIGGER_PHRASE) {
                                    trigger_replay(vendor);
                                }
                            }
                        }
                        vosk::DecodingState::Failed => {}
                    }
                }
            },
            |err| {
                eprintln!("[ERR] Erreur du flux audio : {}", err);
            },
            None,
        )
        .expect("Impossible de creer le flux audio");

    stream
        .play()
        .expect("Impossible de demarrer la capture audio");
    println!("[*] Capture audio demarree. Parlez dans votre micro !");
    println!("[*] Dites \"Claude enregistre\" pour sauvegarder le replay.");
    println!();

    // Keep the main thread alive
    loop {
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}
