use serde::{Deserialize, Serialize};

// Include generated file
include!(concat!(env!("OUT_DIR"), "/generated_constants.rs"));

#[derive(Debug, Copy, Clone, Serialize, Deserialize)]
pub(crate) struct TrainingInfo {
    pub timestamp_start: i64,
    pub cp_start: i32,
    pub cps: [i32; CPS_ARRAY_LENGTH],
    pub max_pause: i32,
}
