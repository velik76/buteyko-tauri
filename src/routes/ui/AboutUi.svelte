<script lang="ts">
    import { invoke } from '@tauri-apps/api/core';
    let { backHandler } = $props();

    // About UI button IDs
    const AboutUiButtons = {
        Back: 1,
    };
</script>

<!-- About UI -->
<section>
    <table>
        <tbody>
            <tr>
                <td>App version:</td>
                <td>0.1.0</td>
            </tr>
            <tr>
                <td>Buteyko method version:</td>
                <td>1.0</td>
            </tr>
            <tr>
                <td>Developed by:</td>
                <td>John Doe</td>
            </tr>
        </tbody>
    </table>
    <button
        class="btn btn-lg rounded-lg glass bg-primary-800 text-primary-50 hover:bg-primary-500 flex"
        onclick={() => backHandler()}
    >
        Back to Main UI
    </button>
</section>
