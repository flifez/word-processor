<script lang="ts">
  import { documentStore } from '$lib/stores/document.svelte';
  import ToolbarButton from '../toolbar/ToolbarButton.svelte';

  let editor = $derived(documentStore.editor);
  let _v = $derived(documentStore.transactionVersion);
  let canUndo = $derived((_v, editor?.can().undo() ?? false));
  let canRedo = $derived((_v, editor?.can().redo() ?? false));

  let activeTab = $state('home');
</script>

<div class="ribbon-tab-bar">
  <div class="quick-access">
    <ToolbarButton
      onclick={() => editor?.chain().focus().undo().run()}
      disabled={!canUndo}
      title="Undo (Cmd+Z)"
    ><i class="fa-solid fa-rotate-left"></i></ToolbarButton>
    <ToolbarButton
      onclick={() => editor?.chain().focus().redo().run()}
      disabled={!canRedo}
      title="Redo (Shift+Cmd+Z)"
    ><i class="fa-solid fa-rotate-right"></i></ToolbarButton>
  </div>

  <div class="tab-strip">
    <button
      class="tab-button"
      class:active={activeTab === 'home'}
      onclick={() => { activeTab = 'home'; }}
    >Home</button>
  </div>
</div>

<style>
  .ribbon-tab-bar {
    display: flex;
    align-items: center;
    height: 28px;
    background: #f0f0f0;
    border-bottom: 1px solid #d4d4d4;
    padding: 0 4px;
    gap: 8px;
    user-select: none;
  }

  .quick-access {
    display: flex;
    align-items: center;
    gap: 1px;
    padding-right: 8px;
    border-right: 1px solid #d4d4d4;
  }

  .tab-strip {
    display: flex;
    align-items: stretch;
    height: 100%;
    gap: 0;
  }

  .tab-button {
    display: flex;
    align-items: center;
    padding: 0 16px;
    border: none;
    background: transparent;
    font-size: 12px;
    color: #444;
    cursor: pointer;
    border-bottom: 2px solid transparent;
    transition: background 0.1s;
  }

  .tab-button:hover {
    background: #e0e0e0;
  }

  .tab-button.active {
    color: #1a73e8;
    border-bottom-color: #1a73e8;
    font-weight: 500;
  }
</style>
