<script lang="ts">
  import { documentStore } from '$lib/stores/document.svelte';
  import { formatPainterStore } from '$lib/stores/format-painter.svelte';
  import ToolbarButton from '../../toolbar/ToolbarButton.svelte';

  let editor = $derived(documentStore.editor);

  async function handlePaste() {
    try {
      const text = await navigator.clipboard.readText();
      if (text) {
        editor?.chain().focus().insertContent(text).run();
      }
    } catch {
      // Fallback: just focus editor and let browser handle
      editor?.commands.focus();
      document.execCommand('paste');
    }
  }

  async function handleCut() {
    if (!editor) return;
    const { from, to } = editor.state.selection;
    if (from === to) return;
    const text = editor.state.doc.textBetween(from, to, '\n');
    try {
      await navigator.clipboard.writeText(text);
    } catch { /* ignore */ }
    editor.chain().focus().deleteSelection().run();
  }

  async function handleCopy() {
    if (!editor) return;
    const { from, to } = editor.state.selection;
    if (from === to) return;
    const text = editor.state.doc.textBetween(from, to, '\n');
    try {
      await navigator.clipboard.writeText(text);
    } catch { /* ignore */ }
  }

  async function handlePasteAsText() {
    try {
      const text = await navigator.clipboard.readText();
      if (text) {
        editor?.chain().focus().clearNodes().unsetAllMarks().insertContent(text).run();
      }
    } catch {
      editor?.commands.focus();
    }
  }

  // --- Format Painter: single-click vs double-click ---
  let clickTimer: ReturnType<typeof setTimeout> | null = null;

  function handleFormatPainterClick() {
    if (!editor) return;

    // If already active, deactivate
    if (formatPainterStore.isActive) {
      formatPainterStore.deactivate();
      return;
    }

    // Wait to distinguish single vs double click
    if (clickTimer) clearTimeout(clickTimer);
    clickTimer = setTimeout(() => {
      clickTimer = null;
      formatPainterStore.capture(editor!, false); // single-use
    }, 250);
  }

  function handleFormatPainterDblClick() {
    if (!editor) return;
    if (clickTimer) {
      clearTimeout(clickTimer);
      clickTimer = null;
    }
    formatPainterStore.capture(editor, true); // persistent
  }

  // Attach mouseup handler on the editor when format painter is active
  $effect(() => {
    if (!formatPainterStore.isActive || !editor) return;

    const editorDom = editor.view.dom;
    editorDom.setAttribute('data-format-painter', '');

    const handleMouseUp = () => {
      // Let the selection settle before applying
      requestAnimationFrame(() => {
        if (formatPainterStore.isActive && editor) {
          formatPainterStore.apply(editor);
        }
      });
    };

    editorDom.addEventListener('mouseup', handleMouseUp);

    return () => {
      editorDom.removeAttribute('data-format-painter');
      editorDom.removeEventListener('mouseup', handleMouseUp);
    };
  });
</script>

<svelte:window onkeydown={(e) => {
  if (e.key === 'Escape' && formatPainterStore.isActive) {
    formatPainterStore.deactivate();
  }
}} />

<div class="clipboard-section">
  <button
    class="paste-large"
    onmousedown={(e) => e.preventDefault()}
    onclick={handlePaste}
    title="Paste (Cmd+V)"
  >
    <i class="fa-solid fa-paste" style="font-size: 18px;"></i>
    <span class="paste-label">Paste</span>
  </button>

  <div class="clipboard-grid">
    <ToolbarButton onclick={handleCut} title="Cut (Cmd+X)">
      <i class="fa-solid fa-scissors"></i>
    </ToolbarButton>
    <ToolbarButton onclick={handleCopy} title="Copy (Cmd+C)">
      <i class="fa-solid fa-copy"></i>
    </ToolbarButton>
    <ToolbarButton onclick={handlePasteAsText} title="Paste as Plain Text">
      <i class="fa-solid fa-clipboard"></i>
    </ToolbarButton>
    <ToolbarButton
      onclick={handleFormatPainterClick}
      ondblclick={handleFormatPainterDblClick}
      active={formatPainterStore.isActive}
      title="Format Painter — Click: apply once, Double-click: apply repeatedly"
    >
      <i class="fa-solid fa-paint-roller"></i>
    </ToolbarButton>
  </div>
</div>

<style>
  .clipboard-section {
    display: flex;
    align-items: flex-start;
    gap: 4px;
    height: 100%;
  }

  .paste-large {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    width: 48px;
    height: 56px;
    border: none;
    border-radius: 4px;
    background: transparent;
    color: #333;
    cursor: pointer;
    gap: 2px;
    transition: background 0.15s;
  }

  .paste-large:hover {
    background: #e0e0e0;
  }

  .paste-label {
    font-size: 10px;
    line-height: 1;
  }

  .clipboard-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 1px;
  }
</style>
