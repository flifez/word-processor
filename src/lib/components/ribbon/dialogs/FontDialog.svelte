<script lang="ts">
  import DialogWrapper from './DialogWrapper.svelte';
  import FontPicker from '../../toolbar/FontPicker.svelte';
  import FontSizePicker from '../../toolbar/FontSizePicker.svelte';
  import ToolbarButton from '../../toolbar/ToolbarButton.svelte';
  import ColorPicker from '../../toolbar/ColorPicker.svelte';
  import { documentStore } from '$lib/stores/document.svelte';

  interface Props {
    visible: boolean;
    anchorEl?: HTMLElement;
    onclose: () => void;
  }

  let { visible, anchorEl, onclose }: Props = $props();

  let editor = $derived(documentStore.editor);
  let _v = $derived(documentStore.transactionVersion);

  let isBold = $derived((_v, editor?.isActive('bold') ?? false));
  let isItalic = $derived((_v, editor?.isActive('italic') ?? false));
  let isUnderline = $derived((_v, editor?.isActive('underline') ?? false));
  let isStrike = $derived((_v, editor?.isActive('strike') ?? false));
  let isSubscript = $derived((_v, editor?.isActive('subscript') ?? false));
  let isSuperscript = $derived((_v, editor?.isActive('superscript') ?? false));

  let currentLetterSpacing = $derived.by(() => {
    if (!editor) return '';
    _v;
    const attrs = editor.getAttributes('textStyle');
    const val = attrs.letterSpacing;
    if (!val) return '';
    return parseFloat(val).toString();
  });

  let currentTextTransform = $derived.by(() => {
    if (!editor) return 'none';
    _v;
    const attrs = editor.getAttributes('paragraph');
    return attrs.textTransform || 'none';
  });

  let letterSpacingInput = $state('');

  $effect(() => {
    if (visible) {
      letterSpacingInput = currentLetterSpacing;
    }
  });

  function applyLetterSpacing() {
    if (!editor) return;
    const val = parseFloat(letterSpacingInput);
    if (isNaN(val) || val === 0) {
      editor.chain().focus().unsetLetterSpacing().run();
    } else {
      editor.chain().focus().setLetterSpacing(`${val}px`).run();
    }
  }

  function setTransform(value: string) {
    if (!editor) return;
    if (value === 'none') {
      editor.chain().focus().unsetTextTransform().run();
    } else {
      editor.chain().focus().setTextTransform(value).run();
    }
  }

  // Preview styles derived from editor state
  let previewStyle = $derived.by(() => {
    if (!editor) return '';
    _v;
    const textAttrs = editor.getAttributes('textStyle');
    const parts: string[] = [];
    if (textAttrs.fontFamily) parts.push(`font-family: ${textAttrs.fontFamily}`);
    if (textAttrs.fontSize) parts.push(`font-size: ${textAttrs.fontSize}`);
    if (textAttrs.color) parts.push(`color: ${textAttrs.color}`);
    if (textAttrs.letterSpacing) parts.push(`letter-spacing: ${textAttrs.letterSpacing}`);
    if (isBold) parts.push('font-weight: bold');
    if (isItalic) parts.push('font-style: italic');
    if (isUnderline && isStrike) parts.push('text-decoration: underline line-through');
    else if (isUnderline) parts.push('text-decoration: underline');
    else if (isStrike) parts.push('text-decoration: line-through');
    const pAttrs = editor.getAttributes('paragraph');
    if (pAttrs.textTransform) parts.push(`text-transform: ${pAttrs.textTransform}`);
    return parts.join('; ');
  });

  const transformOptions = [
    { label: 'None', value: 'none' },
    { label: 'AB', value: 'uppercase' },
    { label: 'ab', value: 'lowercase' },
    { label: 'Ab', value: 'capitalize' },
  ];
</script>

<DialogWrapper title="Font" {visible} {onclose} {anchorEl} width={380}>
  <div class="font-dialog">
    <div class="dialog-section">
      <div class="section-label">Font & Size</div>
      <div class="font-size-row">
        <FontPicker />
        <FontSizePicker />
      </div>
    </div>

    <div class="dialog-section">
      <div class="section-label">Style</div>
      <div class="style-toggles">
        <ToolbarButton onclick={() => editor?.chain().focus().toggleBold().run()} active={isBold} title="Bold">
          <i class="fa-solid fa-bold"></i>
        </ToolbarButton>
        <ToolbarButton onclick={() => editor?.chain().focus().toggleItalic().run()} active={isItalic} title="Italic">
          <i class="fa-solid fa-italic"></i>
        </ToolbarButton>
        <ToolbarButton onclick={() => editor?.chain().focus().toggleUnderline().run()} active={isUnderline} title="Underline">
          <i class="fa-solid fa-underline"></i>
        </ToolbarButton>
        <ToolbarButton onclick={() => editor?.chain().focus().toggleStrike().run()} active={isStrike} title="Strikethrough">
          <i class="fa-solid fa-strikethrough"></i>
        </ToolbarButton>
        <ToolbarButton onclick={() => editor?.chain().focus().toggleSubscript().run()} active={isSubscript} title="Subscript">
          <i class="fa-solid fa-subscript"></i>
        </ToolbarButton>
        <ToolbarButton onclick={() => editor?.chain().focus().toggleSuperscript().run()} active={isSuperscript} title="Superscript">
          <i class="fa-solid fa-superscript"></i>
        </ToolbarButton>
      </div>
    </div>

    <div class="dialog-section">
      <div class="section-label">Colors</div>
      <div class="color-row">
        <div class="color-item">
          <span class="color-label">Text</span>
          <ColorPicker type="text" />
        </div>
        <div class="color-item">
          <span class="color-label">Highlight</span>
          <ColorPicker type="highlight" />
        </div>
      </div>
    </div>

    <div class="dialog-section">
      <div class="section-label">Character Spacing</div>
      <div class="spacing-row">
        <input
          type="number"
          class="num-input"
          placeholder="0"
          step="0.5"
          bind:value={letterSpacingInput}
          onchange={applyLetterSpacing}
          onkeydown={(e) => { if (e.key === 'Enter') applyLetterSpacing(); }}
        />
        <span class="unit">px</span>
        <button
          class="reset-btn"
          onclick={() => { letterSpacingInput = ''; editor?.chain().focus().unsetLetterSpacing().run(); }}
        >Reset</button>
      </div>
    </div>

    <div class="dialog-section">
      <div class="section-label">Text Transform</div>
      <div class="segmented-control">
        {#each transformOptions as opt}
          <button
            class="seg-btn"
            class:active={currentTextTransform === opt.value}
            onmousedown={(e) => e.preventDefault()}
            onclick={() => setTransform(opt.value)}
            title={opt.value === 'none' ? 'None' : opt.value}
          >{opt.label}</button>
        {/each}
      </div>
    </div>

    <div class="dialog-section">
      <div class="section-label">Preview</div>
      <div class="preview-box" style={previewStyle}>
        AaBbCcDd 123
      </div>
    </div>
  </div>
</DialogWrapper>

<style>
  .font-dialog {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .dialog-section {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .section-label {
    font-size: 11px;
    font-weight: 600;
    color: #555;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .font-size-row {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .style-toggles {
    display: flex;
    gap: 2px;
  }

  .color-row {
    display: flex;
    gap: 16px;
    align-items: center;
  }

  .color-item {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .color-label {
    font-size: 12px;
    color: #555;
  }

  .spacing-row {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .num-input {
    width: 72px;
    height: 28px;
    padding: 0 8px;
    border: 1px solid #d4d4d4;
    border-radius: 4px;
    font-size: 12px;
    outline: none;
    transition: border-color 0.15s;
  }

  .num-input:focus {
    border-color: #1a73e8;
  }

  .unit {
    font-size: 12px;
    color: #888;
  }

  .reset-btn {
    padding: 4px 10px;
    border: 1px solid #d4d4d4;
    border-radius: 4px;
    background: white;
    color: #555;
    font-size: 11px;
    cursor: pointer;
    transition: background 0.15s, border-color 0.15s;
  }

  .reset-btn:hover {
    background: #f0f0f0;
    border-color: #bbb;
  }

  .segmented-control {
    display: flex;
    border: 1px solid #d4d4d4;
    border-radius: 6px;
    overflow: hidden;
    width: fit-content;
  }

  .seg-btn {
    padding: 6px 16px;
    border: none;
    border-right: 1px solid #d4d4d4;
    background: white;
    color: #333;
    font-size: 12px;
    cursor: pointer;
    transition: background 0.15s, color 0.15s;
  }

  .seg-btn:last-child {
    border-right: none;
  }

  .seg-btn:hover {
    background: #f0f4ff;
  }

  .seg-btn.active {
    background: #1a73e8;
    color: white;
  }

  .preview-box {
    padding: 12px 16px;
    border: 1px solid #e0e0e0;
    border-radius: 6px;
    background: #fafafa;
    font-size: 18px;
    color: #333;
    text-align: center;
    min-height: 48px;
    display: flex;
    align-items: center;
    justify-content: center;
  }
</style>
