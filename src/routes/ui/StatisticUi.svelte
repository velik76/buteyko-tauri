<script lang="ts">
    import { invoke } from '@tauri-apps/api/core';
    let { backHandler } = $props();

    // About UI button IDs
    const AboutUiButtons = {
        Back: 1,
    };

    // Statistic UI button IDs
    const StatisticUiButtons = {
        Back: 1,
    };
</script>

<section>
    Statistic UI

    <button
        class="btn btn-lg rounded-lg glass bg-primary-800 text-primary-50 hover:bg-primary-500 flex"
        onclick={() => backHandler()}
    >
        Back to Main UI
    </button>
</section>
