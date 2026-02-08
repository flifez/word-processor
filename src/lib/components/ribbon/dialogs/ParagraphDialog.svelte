<script lang="ts">
  import DialogWrapper from './DialogWrapper.svelte';
  import { documentStore } from '$lib/stores/document.svelte';

  interface Props {
    visible: boolean;
    anchorEl?: HTMLElement;
    onclose: () => void;
  }

  let { visible, anchorEl, onclose }: Props = $props();

  let editor = $derived(documentStore.editor);
  let _v = $derived(documentStore.transactionVersion);

  let currentAlign = $derived.by(() => {
    if (!editor) return 'left';
    _v;
    if (editor.isActive({ textAlign: 'center' })) return 'center';
    if (editor.isActive({ textAlign: 'right' })) return 'right';
    if (editor.isActive({ textAlign: 'justify' })) return 'justify';
    return 'left';
  });

  let currentLineSpacing = $derived.by(() => {
    if (!editor) return '1.5';
    _v;
    const attrs = editor.getAttributes('paragraph');
    return attrs.lineSpacing || '1.5';
  });

  let currentSpaceBefore = $derived.by(() => {
    if (!editor) return '';
    _v;
    const attrs = editor.getAttributes('paragraph');
    return attrs.spaceBefore != null ? String(attrs.spaceBefore) : '';
  });

  let currentSpaceAfter = $derived.by(() => {
    if (!editor) return '';
    _v;
    const attrs = editor.getAttributes('paragraph');
    return attrs.spaceAfter != null ? String(attrs.spaceAfter) : '';
  });

  let currentIndent = $derived.by(() => {
    if (!editor) return '';
    _v;
    const attrs = editor.getAttributes('paragraph');
    return attrs.indent ? String(attrs.indent) : '';
  });

  let currentHangingIndent = $derived.by(() => {
    if (!editor) return '';
    _v;
    const attrs = editor.getAttributes('paragraph');
    return attrs.hangingIndent ? String(attrs.hangingIndent) : '';
  });

  let spaceBeforeInput = $state('');
  let spaceAfterInput = $state('');
  let indentInput = $state('');
  let hangingIndentInput = $state('');

  $effect(() => {
    if (visible) {
      spaceBeforeInput = currentSpaceBefore;
      spaceAfterInput = currentSpaceAfter;
      indentInput = currentIndent;
      hangingIndentInput = currentHangingIndent;
    }
  });

  function setAlign(value: string) {
    editor?.chain().focus().setTextAlign(value).run();
  }

  function applySpaceBefore() {
    if (!editor) return;
    const val = parseFloat(spaceBeforeInput);
    if (isNaN(val)) {
      editor.chain().focus().unsetParagraphSpacing().run();
    } else {
      editor.chain().focus().setSpaceBefore(val).run();
    }
  }

  function applySpaceAfter() {
    if (!editor) return;
    const val = parseFloat(spaceAfterInput);
    if (isNaN(val)) {
      editor.chain().focus().unsetParagraphSpacing().run();
    } else {
      editor.chain().focus().setSpaceAfter(val).run();
    }
  }

  function applyIndent() {
    if (!editor) return;
    const val = parseFloat(indentInput);
    editor.chain().focus().setIndent(isNaN(val) ? 0 : val).run();
  }

  function applyHangingIndent() {
    if (!editor) return;
    const val = parseFloat(hangingIndentInput);
    editor.chain().focus().setHangingIndent(isNaN(val) ? 0 : val).run();
  }

  const spacingOptions = ['1.0', '1.15', '1.5', '2.0', '2.5', '3.0'];

  const alignOptions = [
    { value: 'left', icon: 'fa-align-left', label: 'Left' },
    { value: 'center', icon: 'fa-align-center', label: 'Center' },
    { value: 'right', icon: 'fa-align-right', label: 'Right' },
    { value: 'justify', icon: 'fa-align-justify', label: 'Justify' },
  ];
</script>

<DialogWrapper title="Paragraph" {visible} {onclose} {anchorEl} width={340}>
  <div class="paragraph-dialog">
    <div class="dialog-section">
      <div class="section-label">Alignment</div>
      <div class="segmented-control">
        {#each alignOptions as opt}
          <button
            class="seg-btn"
            class:active={currentAlign === opt.value}
            onmousedown={(e) => e.preventDefault()}
            onclick={() => setAlign(opt.value)}
            title={opt.label}
          >
            <i class="fa-solid {opt.icon}"></i>
          </button>
        {/each}
      </div>
    </div>

    <div class="dialog-section">
      <div class="section-label">Line Spacing</div>
      <select
        class="spacing-select"
        value={currentLineSpacing}
        onchange={(e) => editor?.chain().focus().setLineSpacing(e.currentTarget.value).run()}
        onmousedown={(e) => e.stopPropagation()}
      >
        {#each spacingOptions as opt}
          <option value={opt}>{opt}</option>
        {/each}
      </select>
    </div>

    <div class="dialog-section">
      <div class="section-label">Paragraph Spacing</div>
      <div class="input-grid">
        <label class="field-label">
          <span>Before (pt)</span>
          <input
            type="number"
            class="num-input"
            placeholder="0"
            min="0"
            max="100"
            step="1"
            bind:value={spaceBeforeInput}
            onchange={applySpaceBefore}
            onkeydown={(e) => { if (e.key === 'Enter') applySpaceBefore(); }}
          />
        </label>
        <label class="field-label">
          <span>After (pt)</span>
          <input
            type="number"
            class="num-input"
            placeholder="0"
            min="0"
            max="100"
            step="1"
            bind:value={spaceAfterInput}
            onchange={applySpaceAfter}
            onkeydown={(e) => { if (e.key === 'Enter') applySpaceAfter(); }}
          />
        </label>
      </div>
    </div>

    <div class="dialog-section">
      <div class="section-label">Indentation</div>
      <div class="input-grid">
        <label class="field-label">
          <span>Left indent (px)</span>
          <input
            type="number"
            class="num-input"
            placeholder="0"
            min="0"
            step="1"
            bind:value={indentInput}
            onchange={applyIndent}
            onkeydown={(e) => { if (e.key === 'Enter') applyIndent(); }}
          />
        </label>
        <label class="field-label">
          <span>First line (px)</span>
          <input
            type="number"
            class="num-input"
            placeholder="0"
            step="1"
            bind:value={hangingIndentInput}
            onchange={applyHangingIndent}
            onkeydown={(e) => { if (e.key === 'Enter') applyHangingIndent(); }}
          />
        </label>
      </div>
    </div>
  </div>
</DialogWrapper>

<style>
  .paragraph-dialog {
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

  .segmented-control {
    display: flex;
    border: 1px solid #d4d4d4;
    border-radius: 6px;
    overflow: hidden;
    width: fit-content;
  }

  .seg-btn {
    padding: 6px 14px;
    border: none;
    border-right: 1px solid #d4d4d4;
    background: white;
    color: #333;
    font-size: 13px;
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

  .spacing-select {
    height: 30px;
    padding: 0 8px;
    border: 1px solid #d4d4d4;
    border-radius: 4px;
    font-size: 12px;
    background: white;
    outline: none;
    width: 100px;
    cursor: pointer;
  }

  .spacing-select:focus {
    border-color: #1a73e8;
  }

  .input-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 10px;
  }

  .field-label {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 12px;
    color: #555;
  }

  .num-input {
    width: 100%;
    height: 28px;
    padding: 0 8px;
    border: 1px solid #d4d4d4;
    border-radius: 4px;
    font-size: 12px;
    outline: none;
    box-sizing: border-box;
    transition: border-color 0.15s;
  }

  .num-input:focus {
    border-color: #1a73e8;
  }
</style>
