<script lang="ts">
  import { documentStore } from '$lib/stores/document.svelte';
  import ToolbarButton from './ToolbarButton.svelte';
  import FontPicker from './FontPicker.svelte';
  import FontSizePicker from './FontSizePicker.svelte';
  import ColorPicker from './ColorPicker.svelte';

  let editor = $derived(documentStore.editor);
  let _v = $derived(documentStore.transactionVersion);

  let canUndo = $derived((_v, editor?.can().undo() ?? false));
  let canRedo = $derived((_v, editor?.can().redo() ?? false));
  let isBold = $derived((_v, editor?.isActive('bold') ?? false));
  let isItalic = $derived((_v, editor?.isActive('italic') ?? false));
  let isUnderline = $derived((_v, editor?.isActive('underline') ?? false));
  let isStrike = $derived((_v, editor?.isActive('strike') ?? false));
  let headingLevel = $derived((_v,
    editor?.isActive('heading', { level: 1 }) ? '1' :
    editor?.isActive('heading', { level: 2 }) ? '2' :
    editor?.isActive('heading', { level: 3 }) ? '3' : '0'));
  let isAlignLeft = $derived((_v, editor?.isActive({ textAlign: 'left' }) ?? false));
  let isAlignCenter = $derived((_v, editor?.isActive({ textAlign: 'center' }) ?? false));
  let isAlignRight = $derived((_v, editor?.isActive({ textAlign: 'right' }) ?? false));

  function insertImage() {
    const url = prompt('Enter image URL:');
    if (url) {
      editor?.chain().focus().setImage({ src: url }).run();
    }
  }
</script>

<div class="toolbar">
  <!-- Undo / Redo -->
  <div class="toolbar-group">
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

  <div class="separator"></div>

  <!-- Font Family & Size -->
  <div class="toolbar-group">
    <FontPicker />
    <FontSizePicker />
  </div>

  <div class="separator"></div>

  <!-- Bold / Italic / Underline / Strikethrough -->
  <div class="toolbar-group">
    <ToolbarButton
      onclick={() => editor?.chain().focus().toggleBold().run()}
      active={isBold}
      title="Bold (Cmd+B)"
    ><i class="fa-solid fa-bold"></i></ToolbarButton>
    <ToolbarButton
      onclick={() => editor?.chain().focus().toggleItalic().run()}
      active={isItalic}
      title="Italic (Cmd+I)"
    ><i class="fa-solid fa-italic"></i></ToolbarButton>
    <ToolbarButton
      onclick={() => editor?.chain().focus().toggleUnderline().run()}
      active={isUnderline}
      title="Underline (Cmd+U)"
    ><i class="fa-solid fa-underline"></i></ToolbarButton>
    <ToolbarButton
      onclick={() => editor?.chain().focus().toggleStrike().run()}
      active={isStrike}
      title="Strikethrough"
    ><i class="fa-solid fa-strikethrough"></i></ToolbarButton>
  </div>

  <div class="separator"></div>

  <!-- Colors -->
  <div class="toolbar-group">
    <ColorPicker type="text" />
    <ColorPicker type="highlight" />
  </div>

  <div class="separator"></div>

  <!-- Heading -->
  <div class="toolbar-group">
    <select
      class="heading-select"
      value={headingLevel}
      onchange={(e) => {
        const level = parseInt((e.target as HTMLSelectElement).value);
        if (level === 0) {
          editor?.chain().focus().setParagraph().run();
        } else {
          editor?.chain().focus().toggleHeading({ level: level as 1 | 2 | 3 }).run();
        }
      }}
      title="Heading level"
    >
      <option value="0">Paragraph</option>
      <option value="1">Heading 1</option>
      <option value="2">Heading 2</option>
      <option value="3">Heading 3</option>
    </select>
  </div>

  <div class="separator"></div>

  <!-- Alignment -->
  <div class="toolbar-group">
    <ToolbarButton
      onclick={() => editor?.chain().focus().setTextAlign('left').run()}
      active={isAlignLeft}
      title="Align left"
    ><i class="fa-solid fa-align-left"></i></ToolbarButton>
    <ToolbarButton
      onclick={() => editor?.chain().focus().setTextAlign('center').run()}
      active={isAlignCenter}
      title="Align center"
    ><i class="fa-solid fa-align-center"></i></ToolbarButton>
    <ToolbarButton
      onclick={() => editor?.chain().focus().setTextAlign('right').run()}
      active={isAlignRight}
      title="Align right"
    ><i class="fa-solid fa-align-right"></i></ToolbarButton>
  </div>

  <div class="separator"></div>

  <!-- Indent -->
  <div class="toolbar-group">
    <ToolbarButton
      onclick={() => editor?.chain().focus().decreaseIndent().run()}
      title="Decrease indent"
    ><i class="fa-solid fa-outdent"></i></ToolbarButton>
    <ToolbarButton
      onclick={() => editor?.chain().focus().increaseIndent().run()}
      title="Increase indent"
    ><i class="fa-solid fa-indent"></i></ToolbarButton>
  </div>

  <div class="separator"></div>

  <!-- Extras -->
  <div class="toolbar-group">
    <ToolbarButton onclick={() => editor?.chain().focus().setHorizontalRule().run()} title="Horizontal rule"
    ><i class="fa-solid fa-minus"></i></ToolbarButton>
    <ToolbarButton onclick={insertImage} title="Insert image"><i class="fa-solid fa-image"></i></ToolbarButton>
  </div>
</div>

<style>
  .toolbar {
    display: flex;
    align-items: center;
    padding: 4px 8px;
    background: #f8f9fa;
    border-bottom: 1px solid #ddd;
    gap: 2px;
    flex-wrap: wrap;
    min-height: 36px;
    user-select: none;
  }

  .toolbar-group {
    display: flex;
    align-items: center;
    gap: 1px;
  }

  .separator {
    width: 1px;
    height: 20px;
    background: #ddd;
    margin: 0 4px;
  }

  .heading-select {
    height: 28px;
    border: 1px solid #ddd;
    border-radius: 4px;
    padding: 0 4px;
    font-size: 12px;
    background: white;
    cursor: pointer;
  }

  .heading-select:focus {
    outline: none;
    border-color: #1a73e8;
  }
</style>
