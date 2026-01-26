use std::{env, fs, path::Path};

fn main() {
    tauri_build::build();

    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let json_path = Path::new(&manifest_dir).join("../src/shared/constants.json");
    let json_content = fs::read_to_string(json_path).expect("Failed to read constants.json");
    let constants: serde_json::Value = serde_json::from_str(&json_content).unwrap();
    let max_training = constants["maxTrainingDuration"].as_i64().unwrap();
    let single_training = constants["singleTrainingDuration"].as_i64().unwrap();
    let generated = format!(
        r#"
        pub const MAX_TRAINING_DURATION: i32 = {};
        pub const SINGLE_TRAINING_DURATION: i32 = {};
        pub const CPS_ARRAY_LENGTH: usize =
            MAX_TRAINING_DURATION as usize / SINGLE_TRAINING_DURATION as usize;
        "#,
        max_training, single_training
    );
    let out_dir = env::var("OUT_DIR").unwrap();
    fs::write(
        Path::new(&out_dir).join("generated_constants.rs"),
        generated,
    )
    .unwrap();
}
