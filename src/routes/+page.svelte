<script lang="ts">
  import '@fortawesome/fontawesome-free/css/all.min.css';
  import MenuBar from '$lib/components/menu/MenuBar.svelte';
  import Ribbon from '$lib/components/ribbon/Ribbon.svelte';
  import Ruler from '$lib/components/toolbar/Ruler.svelte';
  import Editor from '$lib/components/editor/Editor.svelte';
  import StatusBar from '$lib/components/statusbar/StatusBar.svelte';
  import FindReplace from '$lib/components/findreplace/FindReplace.svelte';
  import { documentStore } from '$lib/stores/document.svelte';
  import { saveDocument, saveDocumentAs, openDocument, newDocument } from '$lib/services/file-service';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { onMount } from 'svelte';

  let editorComponent: Editor;
  let showFindReplace = $state(false);

  // Update window title reactively
  $effect(() => {
    const title = documentStore.windowTitle;
    getCurrentWindow().setTitle(title);
  });

  function handleNewDocument() {
    editorComponent.setContent({ type: 'doc', content: [{ type: 'paragraph' }] });
    documentStore.reset();
  }

  function handleOpenDocument(content: Record<string, unknown>) {
    editorComponent.setContent(content);
  }

  function toggleFindReplace() {
    showFindReplace = !showFindReplace;
  }

  function handleKeydown(event: KeyboardEvent) {
    const meta = event.metaKey || event.ctrlKey;

    if (meta && event.key === 's') {
      event.preventDefault();
      if (event.shiftKey) {
        saveDocumentAs();
      } else {
        saveDocument();
      }
    } else if (meta && event.key === 'o') {
      event.preventDefault();
      openDocument().then((response) => {
        if (response) handleOpenDocument(response.content);
      });
    } else if (meta && event.key === 'n') {
      event.preventDefault();
      handleNewDocument();
    } else if (meta && event.key === 'f') {
      event.preventDefault();
      showFindReplace = true;
    } else if (meta && event.key === 'h') {
      event.preventDefault();
      showFindReplace = true;
    }
  }

  onMount(() => {
    // Handle unsaved changes on close
    const appWindow = getCurrentWindow();
    const unlisten = appWindow.onCloseRequested(async (event) => {
      if (documentStore.isDirty) {
        const confirmed = confirm('You have unsaved changes. Are you sure you want to quit?');
        if (!confirmed) {
          event.preventDefault();
        }
      }
    });

    return () => {
      unlisten.then((fn) => fn());
    };
  });
</script>

<svelte:window onkeydown={handleKeydown} />

<div class="app-container">
  <MenuBar
    onNewDocument={handleNewDocument}
    onOpenDocument={handleOpenDocument}
    onToggleFind={toggleFindReplace}
  />
  <Ribbon onToggleFind={toggleFindReplace} />
  <FindReplace visible={showFindReplace} onclose={() => (showFindReplace = false)} />
  <Ruler />
  <Editor bind:this={editorComponent} />
  <StatusBar />
</div>

<style>
  :global(body) {
    margin: 0;
    padding: 0;
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, 'Helvetica Neue', Arial, sans-serif;
    font-size: 14px;
    overflow: hidden;
    background: #e8e8e8;
  }

  :global(*) {
    box-sizing: border-box;
  }

  .app-container {
    display: flex;
    flex-direction: column;
    height: 100vh;
    overflow: hidden;
  }
</style>
