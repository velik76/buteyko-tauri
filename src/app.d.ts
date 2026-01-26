declare global {
  namespace App {
    // interface Error {}
    // interface Locals {}
    // interface PageData {}
    // interface Platform {}
  }

  import constants from '../../shared/constants.json';
  const { maxTrainingDuration, singleTrainingDuration } = constants;
  const cpArraySize = maxTrainingDuration / singleTrainingDuration;

  interface TrainingInfo {
    timestamp_start: number,
    cp_start: number,
    cps: number[cpArraySize],
    // cps: Array<number>,
    max_pause: number,
  }
}

export { }