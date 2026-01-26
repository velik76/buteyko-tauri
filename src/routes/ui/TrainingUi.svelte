<script lang="ts">
    import { invoke } from '@tauri-apps/api/core';
    import { ask } from '@tauri-apps/plugin-dialog';
    import { onMount } from 'svelte';
    import { ArrowBigRight, ArrowBigLeft, Check, Power, Timer } from 'lucide-svelte';

    import constants from '../../shared/constants.json';
    const { maxTrainingDuration, singleTrainingDuration } = constants;

    // Training UI button IDs
    const TrainingUiButtons = {
        Back: 1,
        StartStopTraining: 2,
        StartStopTimer: 3,
    };

    // Training states
    const TrainingMainStates = {
        NotStarted: 0,
        BeforeMeasureInitialCp: 1,
        MeasureInitialCp: 2,
        Training: 3, // Training state contains substates of TrainingSubStates below
        BeforeMeasureMp: 4,
        MeasureMp: 5,
        Finished: 6,
    };
    // Count * 5Min. For example for 4 means 4 x 5min = 20min training
    let CountTraining5MinStates = 6;

    // Substates for TrainingMainStates.Training state above
    const TrainingSubStates = {
        NotExistent: 0,
        Training: 1,
        BeforeMeasureCp: 2,
        MeasureCp: 3,
    };

    let { backHandler } = $props();

    // Application state variables
    let stateTraining = $state(TrainingMainStates.NotStarted);
    let substateTraining = $state(TrainingSubStates.NotExistent);
    let cpBeforeStart = $state<number>(-1);
    let timer5MinValue = $state<number>(-1);
    let cpAfterEach5MinTraining = $state<number[]>([-1]); // Array for cp after each 5min training
    let indexCpAfterEach5MinTraining = $state<number>(0); // Index for cpAfter above
    let mp = $state<number>(-1);
    let timestampStartTraining_ms = $state<number>(-1);

    let timer5MinInitialValue = 5 * 60; // 5 minutes in seconds
    // let timer5MinInitialValue = 5;
    let intervalCp = 0;
    let intervalTraining = 0;

    onMount(() => {
        // Calculate the number of 5-minute training states based on the constants from the JSON file
        CountTraining5MinStates = constants.maxTrainingDuration / constants.singleTrainingDuration;

        initCpAfterArray();
    });

    function initCpAfterArray() {
        // Remove old values
        cpAfterEach5MinTraining = [];
        // Initialize new values
        for (let i = 0; i < CountTraining5MinStates; i++) {
            cpAfterEach5MinTraining.push(-1);
        }
        indexCpAfterEach5MinTraining = 0;
    }

    function onKeyDown(e: KeyboardEvent) {
        console.log('Key pressed: %s', e.key);
        switch (e.key) {
            case ' ': // Space
                if (stateTraining === TrainingMainStates.NotStarted) {
                    onTrainingUiButtonClicked(TrainingUiButtons.StartStopTraining);
                } else {
                    if (isButtonTimerStartStopEnabled()) {
                        onStartStopTrainingTimerButtonClicked();
                    }
                }
                break;
        }
    }

    function setTrainingState(mainState: number, subState: number) {
        console.log('Setting state: %d, substate: %d', mainState, subState);
        stateTraining = mainState;
        substateTraining = subState;
    }

    async function wannaStopTraining() {
        const yes: boolean = await ask(`Are you sure you want to stop it?`, {
            title: 'Training in progress',
            kind: 'warning',
            okLabel: 'Yes',
            cancelLabel: 'No',
        });
        return yes;
    }

    function clearTrainingVariables() {
        console.log('Training UI. Clearing training state and variables');
        cpBeforeStart = -1;
        initCpAfterArray();
        mp = -1;
        timer5MinValue = -1;
        clearInterval(intervalCp);
        intervalCp = 0;
        clearInterval(intervalTraining);
        intervalTraining = 0;
        setTrainingState(TrainingMainStates.NotStarted, TrainingSubStates.NotExistent);
    }

    function getStatusBarText() {
        switch (stateTraining) {
            case TrainingMainStates.NotStarted:
                return 'Press "Start training" or press Space button to begin';
            case TrainingMainStates.BeforeMeasureInitialCp:
                return 'Press "Start timer" or press Space button to start control pause measurement';
            case TrainingMainStates.MeasureInitialCp:
                return 'Press "Stop timer" or press Space button to finish control pause measurement';
            case TrainingMainStates.Training:
                switch (substateTraining) {
                    case TrainingSubStates.Training:
                        return 'Training active. Try to breath with less volume';
                    case TrainingSubStates.BeforeMeasureCp:
                        return 'Press "Start timer" or press Space button to start control pause measurement';
                    case TrainingSubStates.MeasureCp:
                        return 'Press "Stop timer" or press Space button to finish control pause measurement';
                    default:
                        return '';
                }
                break;
            case TrainingMainStates.BeforeMeasureMp:
                return 'Press "Start timer" or press Space button to start maximal pause measurement';
            case TrainingMainStates.MeasureMp:
                return 'Press "Stop timer" or press Space button to finish maximal pause measurement';
            case TrainingMainStates.Finished:
                return 'Training finished';
            default:
                return '';
        }
    }

    function isButtonTrainingStartStopEnabled() {
        switch (stateTraining) {
            case TrainingMainStates.Finished:
                return false;
            default:
                return true;
        }
    }

    function isButtonTimerStartStopEnabled() {
        switch (stateTraining) {
            case TrainingMainStates.NotStarted:
                return false;
            case TrainingMainStates.BeforeMeasureInitialCp:
            case TrainingMainStates.MeasureInitialCp:
            case TrainingMainStates.BeforeMeasureMp:
            case TrainingMainStates.MeasureMp:
                return true;
            case TrainingMainStates.Training:
                switch (substateTraining) {
                    case TrainingSubStates.NotExistent:
                    case TrainingSubStates.Training:
                        return false;
                    default:
                        return true;
                }
                return true;
        }
        return false;
    }

    function getTextButtonStartStopTraining() {
        switch (stateTraining) {
            case TrainingMainStates.NotStarted:
                return 'Start training';
            case TrainingMainStates.Finished:
                return 'Finished';
            default:
                return 'Stop training';
        }
    }

    function getTextButtonTimerStartStop() {
        switch (stateTraining) {
            case TrainingMainStates.NotStarted:
            case TrainingMainStates.BeforeMeasureInitialCp:
                return 'Start CP';
            case TrainingMainStates.MeasureInitialCp:
                return 'Stop CP';
            case TrainingMainStates.BeforeMeasureMp:
                return 'Start MP';
            case TrainingMainStates.MeasureMp:
                return 'Stop MP';
            case TrainingMainStates.Training:
                switch (substateTraining) {
                    case TrainingSubStates.BeforeMeasureCp:
                        return 'Start CP';
                    case TrainingSubStates.MeasureCp:
                        return 'Stop CP';
                    default:
                        return 'Training...';
                }
            case TrainingMainStates.Finished:
                return 'Finished';
            default:
                return 'Start timer';
        }
    }

    function startCpTimer() {
        cpAfterEach5MinTraining[indexCpAfterEach5MinTraining] = 0;
        console.log('Training UI. Starting timer for measuring CP after training');
        intervalCp = setInterval(cpTimer, 1000);
    }

    function cpTimer() {
        switch (stateTraining) {
            case TrainingMainStates.MeasureInitialCp:
                cpBeforeStart++;
                console.log('Measuring cp before start. cpBeforeStart: ', cpBeforeStart);
                break;
            case TrainingMainStates.Training:
                if (substateTraining == TrainingSubStates.MeasureCp) {
                    cpAfterEach5MinTraining[indexCpAfterEach5MinTraining]++;
                    console.log('Measuring CP. CP: %d', cpAfterEach5MinTraining[indexCpAfterEach5MinTraining]);
                } else {
                    clearInterval(intervalCp);
                }
                break;
            case TrainingMainStates.MeasureMp:
                mp++;
                console.log('Measuring MP. MP: %d', mp);
                break;
            default:
                console.log('Cp measuring timer running in wrong state: ', stateTraining);
                return;
        }
    }

    function start5MinTrainingTimer() {
        console.log('Training UI. Starting timer for training');
        timer5MinValue = timer5MinInitialValue;
        intervalTraining = setInterval(training5MinTimer, 1000);
        setTrainingState(stateTraining, TrainingSubStates.Training);
    }

    async function training5MinTimer() {
        if (timer5MinValue > 0) {
            timer5MinValue--;
            console.log('5 min training timer. timer5MinValue: ', timer5MinValue);

            if (timer5MinValue === 3) {
                console.log('5 min training finishing. Play sound');
                await invoke('play_wav', { path: 'assets/5min_2.mp3' });
            }
        } else if (timer5MinValue === 0) {
            console.log('5 min training finished');
            clearInterval(intervalTraining);
            intervalTraining = 0;
            timer5MinValue = -1;
            setTrainingState(stateTraining, TrainingSubStates.BeforeMeasureCp);
        }
    }

    function get5MinTimerText() {
        if (timer5MinValue === -1) {
            return '----';
        }
        const minutes = Math.floor(timer5MinValue / 60);
        const seconds = timer5MinValue % 60;
        return `${minutes.toString().padStart(2, '0')}:${seconds.toString().padStart(2, '0')}`;
    }

    function onStartStopTrainingTimerButtonClicked() {
        switch (stateTraining) {
            case TrainingMainStates.NotStarted:
                break;
            case TrainingMainStates.BeforeMeasureInitialCp:
                console.log('Training UI. Starting timer for measuring initial CP');
                cpBeforeStart = 0;
                intervalCp = setInterval(cpTimer, 1000);
                setTrainingState(TrainingMainStates.MeasureInitialCp, TrainingSubStates.Training);
                break;
            case TrainingMainStates.MeasureInitialCp:
                console.log('Training UI. Stopping timer for measuring initial CP');
                start5MinTrainingTimer();
                setTrainingState(TrainingMainStates.Training, TrainingSubStates.Training);
                break;
            case TrainingMainStates.Training:
                if (substateTraining === TrainingSubStates.BeforeMeasureCp) {
                    startCpTimer();
                    setTrainingState(stateTraining, TrainingSubStates.MeasureCp);
                } else {
                    console.log('Training UI. Stopping timer for measuring CP after training');
                    clearInterval(intervalCp);
                    intervalCp = 0;
                    indexCpAfterEach5MinTraining++;
                    if (indexCpAfterEach5MinTraining >= CountTraining5MinStates) {
                        setTrainingState(TrainingMainStates.BeforeMeasureMp, TrainingSubStates.NotExistent);
                    } else {
                        start5MinTrainingTimer();
                        setTrainingState(TrainingMainStates.Training, TrainingSubStates.Training);
                    }
                }
                break;
            case TrainingMainStates.BeforeMeasureMp:
                console.log('Training UI. Starting timer for measuring of MP');
                mp = 0;
                intervalCp = setInterval(cpTimer, 1000);
                setTrainingState(TrainingMainStates.MeasureMp, TrainingSubStates.Training);
                break;
            case TrainingMainStates.MeasureMp:
                console.log('Training UI. Stopping timer for measuring MP');
                setTrainingState(TrainingMainStates.Finished, TrainingSubStates.NotExistent);
                break;
        }
    }

    function transferTrainingInfoToBackend() {
        if (cpBeforeStart === -1) {
            console.log('Training UI. No training info to transfer to backend');
            return;
        }

        const info: TrainingInfo = {
            timestamp_start: timestampStartTraining_ms,
            cp_start: cpBeforeStart,
            cps: cpAfterEach5MinTraining,
            max_pause: mp,
        };
        invoke('set_training_info', { info });
    }

    async function onTrainingUiButtonClicked(butId: number) {
        console.log('Training UI. Button pressed:', butId);

        if (intervalCp !== 0) {
            clearInterval(intervalCp);
            intervalCp = 0;
        }
        if (intervalTraining !== 0) {
            clearInterval(intervalTraining);
            intervalTraining = 0;
        }

        if (butId === TrainingUiButtons.Back) {
            if (stateTraining !== TrainingMainStates.NotStarted && stateTraining !== TrainingMainStates.Finished) {
                console.log('Training UI. Stopping training before leaving to Main UI');
                if (await wannaStopTraining()) {
                    clearTrainingVariables();
                    backHandler();
                }
            } else {
                console.log('Training UI. Going back to Main UI');
                clearTrainingVariables();
                backHandler();
            }
        } else if (butId === TrainingUiButtons.StartStopTraining) {
            if (stateTraining === TrainingMainStates.NotStarted) {
                console.log('Training UI. Starting training');
                clearTrainingVariables();
                timestampStartTraining_ms = Date.now();
                setTrainingState(TrainingMainStates.BeforeMeasureInitialCp, TrainingSubStates.Training);
            } else {
                if (stateTraining !== TrainingMainStates.Finished) {
                    console.log('Training UI. Stopping training');

                    if (await wannaStopTraining()) {
                        console.log('User confirmed to stop the training');

                        // Do not call the clearTrainingVariables() function here, because it clears the cp variables
                        // clearTrainingVariables();

                        transferTrainingInfoToBackend();
                        stateTraining = TrainingMainStates.NotStarted;
                    } else {
                        console.log('User canceled to stop the training');
                        return;
                    }
                }
            }
        } else if (butId === TrainingUiButtons.StartStopTimer) {
            onStartStopTrainingTimerButtonClicked();
        }
    }
</script>

<!-- Training UI -->
<section class="w-full">
    <table class="w-full border-2 border-surface-500">
        <tbody>
            <tr>
                <td style="width:5%">
                    {#if stateTraining === TrainingMainStates.NotStarted}
                        <ArrowBigRight class="w-5 h-5 mr-1 inline-block animate-pulse" />
                    {:else if stateTraining > TrainingMainStates.NotStarted}
                        <Check class="w-5 h-5 mr-1 inline-block" />
                    {/if}
                </td>
                <td style="width:80%" class="text-left text-xl">Waiting for training start</td>
                <td></td>
            </tr>
            <tr>
                <td>
                    {#if stateTraining === TrainingMainStates.BeforeMeasureInitialCp || stateTraining === TrainingMainStates.MeasureInitialCp}
                        <ArrowBigRight class="w-5 h-5 mr-1 inline-block animate-pulse" />
                    {:else if stateTraining > TrainingMainStates.MeasureInitialCp}
                        <Check class="w-5 h-5 mr-1 inline-block" />
                    {/if}
                </td>
                <td class="text-left text-xl">Control pause before training</td>
                <td id="cp_before_start" class="text-left text-xl">
                    {#if cpBeforeStart === -1}
                        ----
                    {:else}
                        {cpBeforeStart}
                    {/if}
                </td>
            </tr>
            {#each cpAfterEach5MinTraining as item, i}
                <!-- Time of training -->
                <tr>
                    <td>
                        {#if stateTraining < TrainingMainStates.Training}
                            <!-- No icon -->
                        {:else if stateTraining === TrainingMainStates.Training}
                            {#if i < indexCpAfterEach5MinTraining}
                                <Check class="w-5 h-5 mr-1 inline-block" />
                            {:else if i === indexCpAfterEach5MinTraining}
                                {#if substateTraining < TrainingSubStates.Training}
                                    <!-- No icon -->
                                {:else if substateTraining === TrainingSubStates.Training}
                                    <ArrowBigRight class="w-5 h-5 mr-1 inline-block animate-pulse" />
                                {:else}
                                    <Check class="w-5 h-5 mr-1 inline-block" />
                                {/if}
                            {:else}
                                <!-- No icon -->
                            {/if}
                        {:else}
                            <Check class="w-5 h-5 mr-1 inline-block animate-pulse" />
                        {/if}
                    </td>
                    <td class="text-left text-xl">5 minutes training</td>
                    <td
                        id="training_5min"
                        class={[
                            'text-left text-xl',
                            i == indexCpAfterEach5MinTraining &&
                                stateTraining === TrainingMainStates.Training &&
                                substateTraining === TrainingSubStates.BeforeMeasureCp &&
                                'animate-bounce',
                        ]}
                    >
                        {#if stateTraining < TrainingMainStates.Training}
                            ----
                        {:else if stateTraining === TrainingMainStates.Training}
                            {#if i < indexCpAfterEach5MinTraining}
                                00:00
                            {:else if i === indexCpAfterEach5MinTraining}
                                {#if substateTraining < TrainingSubStates.Training}
                                    ----
                                {:else if substateTraining === TrainingSubStates.Training}
                                    {get5MinTimerText()}
                                {:else}
                                    00:00
                                {/if}
                            {:else}
                                ----
                            {/if}
                        {:else}
                            00:00
                        {/if}
                    </td>
                </tr>
                <!-- Control pause after each 5 min training -->
                <tr>
                    <td>
                        {#if stateTraining < TrainingMainStates.Training}
                            <!-- No icon -->
                        {:else if stateTraining === TrainingMainStates.Training}
                            {#if i < indexCpAfterEach5MinTraining}
                                <Check class="w-5 h-5 mr-1 inline-block" />
                            {:else if i === indexCpAfterEach5MinTraining}
                                {#if substateTraining < TrainingSubStates.BeforeMeasureCp}
                                    <!-- No icon -->
                                {:else if substateTraining === TrainingSubStates.BeforeMeasureCp || substateTraining === TrainingSubStates.MeasureCp}
                                    <ArrowBigRight class="w-5 h-5 mr-1 inline-block animate-pulse" />
                                {:else}
                                    <Check class="w-5 h-5 mr-1 inline-block" />
                                {/if}
                            {:else}
                                <!-- No icon -->
                            {/if}
                        {:else}
                            <Check class="w-5 h-5 mr-1 inline-block animate-pulse" />
                        {/if}
                    </td>
                    <td class="text-left text-xl">Control pause after {5 * (i + 1)} min training</td>
                    <td id={`cp_after_${i}`} class="text-left text-xl">
                        {#if item === -1}
                            ----
                        {:else}
                            {item}
                        {/if}
                    </td>
                </tr>
            {/each}
            <tr>
                <td>
                    {#if stateTraining === TrainingMainStates.BeforeMeasureMp || stateTraining === TrainingMainStates.MeasureMp}
                        <ArrowBigRight class="w-5 h-5 mr-1 inline-block animate-pulse" />
                    {:else if stateTraining > TrainingMainStates.MeasureMp}
                        <Check class="w-5 h-5 mr-1 inline-block" />
                    {/if}
                </td>
                <td class="text-left text-xl">Maximal pause after training</td>
                <td id="mp" class="text-left text-xl">
                    {#if mp === -1}
                        ----
                    {:else}
                        {mp}
                    {/if}
                </td>
            </tr>
        </tbody>
    </table>

    <div class="my-4 flex place-items-start gap-4">
        <button
            class="btn btn-lg rounded-lg glass bg-primary-800 text-primary-50 hover:bg-primary-500 flex w-full"
            onclick={() => onTrainingUiButtonClicked(TrainingUiButtons.Back)}
        >
            <ArrowBigLeft class="w-6 h-6 mr-1 inline-block" />
            Back to Main UI
        </button>
        <button
            class="btn btn-lg rounded-lg glass bg-primary-800 text-primary-50 hover:bg-primary-500 flex w-full"
            disabled={!isButtonTrainingStartStopEnabled()}
            onclick={() => onTrainingUiButtonClicked(TrainingUiButtons.StartStopTraining)}
        >
            <Power class="w-6 h-6 mr-1 inline-block" />
            {getTextButtonStartStopTraining()}
        </button>
        <button
            class="btn btn-lg rounded-lg glass bg-primary-800 text-primary-50 hover:bg-primary-500 flex w-full"
            disabled={!isButtonTimerStartStopEnabled()}
            onclick={() => onTrainingUiButtonClicked(TrainingUiButtons.StartStopTimer)}
        >
            <Timer class="w-6 h-6 mr-1 inline-block" />
            {getTextButtonTimerStartStop()}
        </button>
    </div>

    <!-- Status bar -->
    <div class="w-full fixed bottom-0 left-0 pl-2 pr-2 border-t border-surface-400 bg-base-100">
        <h5>{getStatusBarText()}</h5>
    </div>
</section>

<svelte:window on:keydown|preventDefault={onKeyDown} />
