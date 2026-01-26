<script lang="ts">
    import { invoke } from '@tauri-apps/api/core';
    import { ChartColumnDecreasing, FilePlus, LogOut, HouseHeart, Settings2 } from 'lucide-svelte';
    import { stateUi, UiStates } from '../../lib/sharedUiState.svelte.ts';
    import { Settings } from 'lucide';
    //import soundFile from './assets/5min.wav';

    // import { TrainingInfo } from '$lib/stores';

    // Main UI button IDs
    const MainUiButtons = {
        StartNewTraining: 1,
        Statistic: 2,
        Settings: 3,
        About: 4,
        Exit: 5,
    };

    async function onMainUiButtonClicked(butId: number) {
        console.log('Main UI. Button pressed:', butId);

        console.log('testColoir:', stateUi.state);

        if (butId === MainUiButtons.StartNewTraining) {
            console.log('Show Main ui');
            stateUi.state = UiStates.Training;
        } else if (butId === MainUiButtons.Statistic) {
            console.log('Show Statistic ui');
            stateUi.state = UiStates.Statistic;
        } else if (butId === MainUiButtons.Settings) {
            console.log('Show Settings ui');
            stateUi.state = UiStates.Settings;
        } else if (butId === MainUiButtons.About) {
            console.log('Show About ui');

            stateUi.state = UiStates.About;
        } else if (butId === MainUiButtons.Exit) {
            console.log('Exit app');
            // await invoke('exit_app');

            // let trainingInfo = await invoke('get_training_info');
            // // console.log('cp_start: %d, max_pause: %d', trainingInfo.cp_start, trainingInfo.max_pause);
            // console.log('Array length: %d', trainingInfo.cps.length);
            // console.log(
            //     'cp_start: %d, max_pause: %d, cp[0]: %d, cp[1]: %d',
            //     trainingInfo.cp_start,
            //     trainingInfo.max_pause,
            //     trainingInfo.cps[0],
            //     trainingInfo.cps[1],
            // );
        }
    }
</script>

<!-- Main UI -->
<section class="w-full">
    <div hidden={stateUi.state === UiStates.Main ? false : true} class="relative min-h-screen w-full">
        <section class="align-middle pt-20 pb-20 flex flex-col place-items-center">
            <div class="max-w-md w-full rounded-2xl shadow-xl border border-surface-500 p-6 space-y-4">
                <form class="flex flex-col gap-4 w-full">
                    <button
                        class="btn btn-lg rounded-lg glass bg-primary-800 text-primary-50 hover:bg-primary-500 flex"
                        onclick={() => onMainUiButtonClicked(MainUiButtons.StartNewTraining)}
                    >
                        <FilePlus class="w-6 h-6 mr-1 inline-block" />
                        <span>Training</span>
                    </button>
                    <button
                        class="btn btn-lg rounded-lg glass bg-primary-800 text-primary-50 hover:bg-primary-500 flex"
                        onclick={() => onMainUiButtonClicked(MainUiButtons.Statistic)}
                    >
                        <ChartColumnDecreasing class="w-6 h-6 mr-1 inline-block" />
                        <span>Statistic</span>
                    </button>
                    <button
                        class="btn btn-lg rounded-lg glass bg-primary-800 text-primary-50 hover:bg-primary-500 flex"
                        onclick={() => onMainUiButtonClicked(MainUiButtons.Settings)}
                    >
                        <Settings2 class="w-6 h-6 mr-1 inline-block" />
                        <span>Settings</span>
                    </button>
                    <button
                        class="btn btn-lg rounded-lg glass bg-primary-800 text-primary-50 hover:bg-primary-500 flex"
                        onclick={() => onMainUiButtonClicked(MainUiButtons.About)}
                    >
                        <HouseHeart class="w-6 h-6 mr-1 inline-block" />
                        <span>About</span>
                    </button>
                    <button
                        class="btn btn-lg rounded-lg glass bg-primary-800 text-primary-50 hover:bg-primary-500 flex"
                        onclick={() => onMainUiButtonClicked(MainUiButtons.Exit)}
                    >
                        <LogOut class="w-6 h-6 mr-1 inline-block" />
                        <span>Exit</span>
                    </button>
                </form>
            </div>
        </section>
    </div>
</section>
