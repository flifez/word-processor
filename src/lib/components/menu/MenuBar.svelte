<script lang="ts">
  import { documentStore } from '$lib/stores/document.svelte';
  import { newDocument, openDocument, saveDocument, saveDocumentAs } from '$lib/services/file-service';

  interface Props {
    onNewDocument: () => void;
    onOpenDocument: (content: Record<string, unknown>) => void;
    onToggleFind: () => void;
  }

  let { onNewDocument, onOpenDocument, onToggleFind }: Props = $props();

  let openMenu = $state<string | null>(null);

  function toggleMenu(name: string) {
    openMenu = openMenu === name ? null : name;
  }

  function closeMenus() {
    openMenu = null;
  }

  async function handleNew() {
    closeMenus();
    const response = await newDocument();
    onNewDocument();
  }

  async function handleOpen() {
    closeMenus();
    const response = await openDocument();
    if (response) {
      onOpenDocument(response.content);
    }
  }

  async function handleSave() {
    closeMenus();
    await saveDocument();
  }

  async function handleSaveAs() {
    closeMenus();
    await saveDocumentAs();
  }

  function handleUndo() {
    closeMenus();
    documentStore.editor?.chain().focus().undo().run();
  }

  function handleRedo() {
    closeMenus();
    documentStore.editor?.chain().focus().redo().run();
  }

  function handleSelectAll() {
    closeMenus();
    documentStore.editor?.chain().focus().selectAll().run();
  }

  function handleFind() {
    closeMenus();
    onToggleFind();
  }
</script>

<svelte:window
  onclick={() => closeMenus()}
/>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<!-- svelte-ignore a11y_click_events_have_key_events -->
<div class="menubar" onclick={(e) => e.stopPropagation()}>
  <div class="menu-item">
    <button class="menu-trigger" class:open={openMenu === 'file'} onclick={() => toggleMenu('file')}>
      File
    </button>
    {#if openMenu === 'file'}
      <div class="menu-dropdown">
        <button class="menu-option" onclick={handleNew}>
          <span>New</span><span class="shortcut">⌘N</span>
        </button>
        <button class="menu-option" onclick={handleOpen}>
          <span>Open...</span><span class="shortcut">⌘O</span>
        </button>
        <div class="menu-divider"></div>
        <button class="menu-option" onclick={handleSave}>
          <span>Save</span><span class="shortcut">⌘S</span>
        </button>
        <button class="menu-option" onclick={handleSaveAs}>
          <span>Save As...</span><span class="shortcut">⇧⌘S</span>
        </button>
      </div>
    {/if}
  </div>

  <div class="menu-item">
    <button class="menu-trigger" class:open={openMenu === 'edit'} onclick={() => toggleMenu('edit')}>
      Edit
    </button>
    {#if openMenu === 'edit'}
      <div class="menu-dropdown">
        <button class="menu-option" onclick={handleUndo}>
          <span>Undo</span><span class="shortcut">⌘Z</span>
        </button>
        <button class="menu-option" onclick={handleRedo}>
          <span>Redo</span><span class="shortcut">⇧⌘Z</span>
        </button>
        <div class="menu-divider"></div>
        <button class="menu-option" onclick={handleFind}>
          <span>Find & Replace</span><span class="shortcut">⌘F</span>
        </button>
        <div class="menu-divider"></div>
        <button class="menu-option" onclick={handleSelectAll}>
          <span>Select All</span><span class="shortcut">⌘A</span>
        </button>
      </div>
    {/if}
  </div>

  <div class="menu-item">
    <button class="menu-trigger" class:open={openMenu === 'format'} onclick={() => toggleMenu('format')}>
      Format
    </button>
    {#if openMenu === 'format'}
      <div class="menu-dropdown">
        <button
          class="menu-option"
          onclick={() => { closeMenus(); documentStore.editor?.chain().focus().toggleBold().run(); }}
        >
          <span>Bold</span><span class="shortcut">⌘B</span>
        </button>
        <button
          class="menu-option"
          onclick={() => { closeMenus(); documentStore.editor?.chain().focus().toggleItalic().run(); }}
        >
          <span>Italic</span><span class="shortcut">⌘I</span>
        </button>
        <button
          class="menu-option"
          onclick={() => { closeMenus(); documentStore.editor?.chain().focus().toggleUnderline().run(); }}
        >
          <span>Underline</span><span class="shortcut">⌘U</span>
        </button>
        <button
          class="menu-option"
          onclick={() => { closeMenus(); documentStore.editor?.chain().focus().toggleStrike().run(); }}
        >
          <span>Strikethrough</span>
        </button>
      </div>
    {/if}
  </div>

  <div class="menu-item">
    <button class="menu-trigger" class:open={openMenu === 'view'} onclick={() => toggleMenu('view')}>
      View
    </button>
    {#if openMenu === 'view'}
      <div class="menu-dropdown">
        <button class="menu-option" onclick={() => { closeMenus(); documentStore.zoomIn(); }}>
          <span>Zoom In</span><span class="shortcut">⌘+</span>
        </button>
        <button class="menu-option" onclick={() => { closeMenus(); documentStore.zoomOut(); }}>
          <span>Zoom Out</span><span class="shortcut">⌘-</span>
        </button>
        <button class="menu-option" onclick={() => { closeMenus(); documentStore.zoomReset(); }}>
          <span>Reset Zoom</span><span class="shortcut">⌘0</span>
        </button>
      </div>
    {/if}
  </div>

  <div class="menu-item">
    <button class="menu-trigger" class:open={openMenu === 'help'} onclick={() => toggleMenu('help')}>
      Help
    </button>
    {#if openMenu === 'help'}
      <div class="menu-dropdown">
        <button class="menu-option" onclick={closeMenus}>
          <span>About WordProcessor</span>
        </button>
      </div>
    {/if}
  </div>
</div>

<style>
  .menubar {
    display: flex;
    align-items: center;
    padding: 0 4px;
    background: #f0f0f0;
    border-bottom: 1px solid #ddd;
    height: 28px;
    user-select: none;
    -webkit-app-region: drag;
  }

  .menu-item {
    position: relative;
    -webkit-app-region: no-drag;
  }

  .menu-trigger {
    border: none;
    background: transparent;
    padding: 4px 8px;
    font-size: 13px;
    cursor: pointer;
    border-radius: 4px;
    color: #333;
  }

  .menu-trigger:hover,
  .menu-trigger.open {
    background: #ddd;
  }

  .menu-dropdown {
    position: absolute;
    top: 100%;
    left: 0;
    background: white;
    border: 1px solid #ccc;
    border-radius: 6px;
    box-shadow: 0 4px 12px rgba(0, 0, 0, 0.15);
    min-width: 200px;
    padding: 4px 0;
    z-index: 1000;
  }

  .menu-option {
    display: flex;
    justify-content: space-between;
    align-items: center;
    width: 100%;
    border: none;
    background: transparent;
    padding: 6px 12px;
    font-size: 13px;
    cursor: pointer;
    text-align: left;
    color: #333;
  }

  .menu-option:hover {
    background: #1a73e8;
    color: white;
  }

  .menu-option:hover .shortcut {
    color: rgba(255, 255, 255, 0.8);
  }

  .shortcut {
    color: #999;
    font-size: 12px;
    margin-left: 24px;
  }

  .menu-divider {
    height: 1px;
    background: #eee;
    margin: 4px 0;
  }
</style>
