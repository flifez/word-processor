<script lang="ts">
  import { documentStore } from '$lib/stores/document.svelte';
  import ToolbarButton from '../../toolbar/ToolbarButton.svelte';
  import FontPicker from '../../toolbar/FontPicker.svelte';
  import FontSizePicker from '../../toolbar/FontSizePicker.svelte';
  import ColorPicker from '../../toolbar/ColorPicker.svelte';

  let editor = $derived(documentStore.editor);
  let _v = $derived(documentStore.transactionVersion);

  let isBold = $derived((_v, editor?.isActive('bold') ?? false));
  let isItalic = $derived((_v, editor?.isActive('italic') ?? false));
  let isUnderline = $derived((_v, editor?.isActive('underline') ?? false));
  let isStrike = $derived((_v, editor?.isActive('strike') ?? false));
  let isSubscript = $derived((_v, editor?.isActive('subscript') ?? false));
  let isSuperscript = $derived((_v, editor?.isActive('superscript') ?? false));
</script>

<div class="font-section">
  <div class="font-row">
    <FontPicker />
    <FontSizePicker />
  </div>
  <div class="font-row">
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
    <ToolbarButton
      onclick={() => editor?.chain().focus().toggleSubscript().run()}
      active={isSubscript}
      title="Subscript"
    ><i class="fa-solid fa-subscript"></i></ToolbarButton>
    <ToolbarButton
      onclick={() => editor?.chain().focus().toggleSuperscript().run()}
      active={isSuperscript}
      title="Superscript"
    ><i class="fa-solid fa-superscript"></i></ToolbarButton>
    <ColorPicker type="text" />
    <ColorPicker type="highlight" />
  </div>
</div>

<style>
  .font-section {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .font-row {
    display: flex;
    align-items: center;
    gap: 1px;
    height: 28px;
  }
</style>
