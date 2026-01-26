import { writable } from 'svelte/store'


// export const trainingInfo = writable({
//   "cp_start": 0,
//   "max_pause": 0,

// })

// let storedDocumentsShown: TrainingInfo[] = [];

// export const trainingInfo = writable({
//   cp_start: 0,
//   cps: [0, 0, 0, 0, 0, 0], // Assuming a maximum of 6 training sessions (30 minutes / 5 minutes per session)
//   max_pause: 0,
// })

let storedDocumentsShown: TrainingInfo[] = [];

export const MAX_TRAINING_DURATION  = writable(45); // in minutes
export const SINGLE_TRAINING_DURATION  = writable(5); // in minutes

