<script lang="ts">
    import MainUi from './ui/MainUi.svelte';
    import AboutUi from './ui/AboutUi.svelte';
    import TrainingUi from './ui/TrainingUi.svelte';
    import StatisticUi from './ui/StatisticUi.svelte';
    import SettingsUi from './ui/SettingsUi.svelte';
    import { onMount } from 'svelte';
    import { stateUi, UiStates } from '../lib/sharedUiState.svelte.ts';

    // use a plain string for current theme
    let currentTheme = 'cerberus';
    onMount(() => {
        document.documentElement.setAttribute('data-theme', currentTheme);
    });

    function onBackButtonClicked() {
        console.log('Back in Main UI');
        stateUi.state = UiStates.Main;
    }
</script>

<!-- Main UI -->
<div hidden={stateUi.state === UiStates.Main ? false : true} class="px-2 py-2 flex flex-col place-items-center">
    <MainUi />
</div>

<!-- Training UI -->
<div hidden={stateUi.state === UiStates.Training ? false : true} class="px-2 py-2 flex flex-col place-items-center">
    <TrainingUi backHandler={onBackButtonClicked} />
</div>

<!-- Statistic UI -->
<div hidden={stateUi.state === UiStates.Statistic ? false : true} class="rounded-lg">
    <StatisticUi backHandler={onBackButtonClicked} />
</div>

<!-- Settings UI -->
<div hidden={stateUi.state === UiStates.Settings ? false : true} class="rounded-lg">
    <SettingsUi backHandler={onBackButtonClicked} />
</div>

<!-- About UI -->
<div hidden={stateUi.state === UiStates.About ? false : true} class="rounded-lg">
    <AboutUi backHandler={onBackButtonClicked} />
</div>
