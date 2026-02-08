<script lang="ts">
  import { documentStore } from '$lib/stores/document.svelte';
  import ToolbarButton from '../../toolbar/ToolbarButton.svelte';

  interface Props {
    onToggleFind: () => void;
  }

  let { onToggleFind }: Props = $props();

  let editor = $derived(documentStore.editor);
</script>

<div class="editing-section">
  <ToolbarButton onclick={onToggleFind} title="Find & Replace (Cmd+F)">
    <i class="fa-solid fa-magnifying-glass"></i>
  </ToolbarButton>
  <ToolbarButton
    onclick={() => editor?.chain().focus().selectAll().run()}
    title="Select All (Cmd+A)"
  >
    <i class="fa-solid fa-object-group"></i>
  </ToolbarButton>
</div>

<style>
  .editing-section {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
</style>
