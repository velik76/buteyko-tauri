<script lang="ts">
    import { invoke } from '@tauri-apps/api/core';
    let { backHandler } = $props();

    // Settings UI button IDs
    const SettingsUiButtons = {
        Back: 1,
    };
</script>

<!-- Settings UI -->
<section>
    Settings UI
    <button
        class="btn btn-lg rounded-lg glass bg-primary-800 text-primary-50 hover:bg-primary-500 flex"
        onclick={() => backHandler()}
    >
        Back to Main UI
    </button>
</section>
