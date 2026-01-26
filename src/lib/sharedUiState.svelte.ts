// Share state between svelte components.
// See for additional info https://dev.to/mandrasch/svelte-5-share-state-between-components-for-dummies-4gd2
// and https://svelte.dev/playground/bce842d6da9b442bbc227355df7c2e4c?version=5.16.0
export const UiStates = {
    Main: 1,
    Training: 2,
    Statistic: 3,
    Settings: 4,
    About: 5
};
export const stateUi = $state({ state : UiStates.Main });
