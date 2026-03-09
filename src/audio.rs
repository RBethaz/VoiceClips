use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use enigo::Key;
use std::sync::{Arc, Mutex};
use vosk::{Model, Recognizer};

use crate::config::Language;
use crate::hotkey::trigger_replay;
use crate::model::ensure_model;

const BUFFER_CHUNK_SIZE: usize = 4000;
const TARGET_SAMPLE_RATE: u32 = 16000;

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

fn to_mono(samples: &[f32], channels: u16) -> Vec<f32> {
    if channels == 1 {
        return samples.to_vec();
    }
    samples
        .chunks(channels as usize)
        .map(|frame| frame[0])
        .collect()
}

pub fn start_listening(
    shortcut_keys: Arc<Mutex<Vec<Key>>>,
    shortcut_display: Arc<Mutex<String>>,
    lang: Language,
    trigger_phrase: Arc<Mutex<String>>,
) -> cpal::Stream {
    ensure_model(lang);

    let model = Model::new(lang.model_dir()).expect(
        "Impossible de charger le modele Vosk. Supprimez le dossier modele et relancez pour re-telecharger.",
    );

    let recognizer = Arc::new(Mutex::new(
        Recognizer::new(&model, TARGET_SAMPLE_RATE as f32)
            .expect("Impossible de creer le recognizer Vosk"),
    ));

    let host = cpal::default_host();
    let device = host
        .default_input_device()
        .expect("Aucun peripherique d'entree audio trouve");

    println!(
        "[*] Peripherique audio : {}",
        device.name().unwrap_or_default()
    );

    let supported_config = device
        .default_input_config()
        .expect("Impossible d'obtenir la configuration audio par defaut");

    let device_sample_rate = supported_config.sample_rate().0;
    let device_channels = supported_config.channels();

    println!(
        "[*] Config audio : {} Hz, {} canal(aux)",
        device_sample_rate, device_channels
    );

    let config_stream: cpal::StreamConfig = supported_config.into();

    let audio_buffer: Arc<Mutex<Vec<i16>>> =
        Arc::new(Mutex::new(Vec::with_capacity(BUFFER_CHUNK_SIZE)));
    let audio_buffer_clone = Arc::clone(&audio_buffer);
    let recognizer_clone = Arc::clone(&recognizer);
    let trigger_phrase_clone = Arc::clone(&trigger_phrase);
    let shortcut_keys_clone = Arc::clone(&shortcut_keys);
    let shortcut_display_clone = Arc::clone(&shortcut_display);

    let stream = device
        .build_input_stream(
            &config_stream,
            move |data: &[f32], _: &cpal::InputCallbackInfo| {
                let mono = to_mono(data, device_channels);
                let resampled = resample(&mono, device_sample_rate, TARGET_SAMPLE_RATE);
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
                    let current_phrase = trigger_phrase_clone.lock().unwrap().clone();

                    let state = rec.accept_waveform(&chunk);

                    let detected = match state {
                        vosk::DecodingState::Running => {
                            let partial = rec.partial_result().partial;
                            if partial.to_lowercase().contains(&current_phrase) {
                                let _ = rec.final_result();
                                true
                            } else {
                                false
                            }
                        }
                        vosk::DecodingState::Finalized => {
                            let result = rec.result().single().map(|r| r.text.to_string());
                            matches!(result, Some(text) if text.to_lowercase().contains(&current_phrase))
                        }
                        vosk::DecodingState::Failed => false,
                    };

                    if detected {
                        let keys = shortcut_keys_clone.lock().unwrap();
                        let display = shortcut_display_clone.lock().unwrap();
                        trigger_replay(&keys, &display);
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

    stream
}
