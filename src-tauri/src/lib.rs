mod custom_types;
mod data_base;

use crate::custom_types::{TrainingInfo, MAX_TRAINING_DURATION, SINGLE_TRAINING_DURATION};
use crate::data_base::Database;

use rodio::{Decoder, OutputStream, Sink};
use std::fs::File;
use std::io::BufReader;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn exit_app() {
    std::process::exit(0);
}

#[tauri::command]
fn get_training_info() -> TrainingInfo {
    let mut t = TrainingInfo {
        // dt: chrono::NaiveDateTime::from_timestamp(0, 0),
        timestamp_start: 0,
        cp_start: 1,
        cps: [0; MAX_TRAINING_DURATION as usize / SINGLE_TRAINING_DURATION as usize],
        max_pause: 2,
    };
    t.cps[0] = 1;
    t.cps[1] = 2;
    t
}

#[tauri::command]
fn set_training_info(info: TrainingInfo) -> Result<(), String> {
    println!(
        "Got training info from Svelte: cp_start={}, max_pause={}",
        info.cp_start, info.max_pause
    );

    let db = Database::new();
    db.store(&info).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn play_wav(path: String) -> Result<(), String> {
    std::thread::spawn(move || {
        // Get output stream handle
        let (_stream, stream_handle) = OutputStream::try_default().map_err(|e| e.to_string())?;
        let sink = Sink::try_new(&stream_handle).map_err(|e| e.to_string())?;

        // Load file
        let file = File::open(&path).map_err(|e| e.to_string())?;
        let source = Decoder::new(BufReader::new(file)).map_err(|e| e.to_string())?;

        // Play audio synchronously until finished
        sink.append(source);
        sink.sleep_until_end();
        Ok::<(), String>(())
    });

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            get_training_info,
            set_training_info,
            play_wav,
            exit_app
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
