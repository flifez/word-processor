<script lang="ts">
  import { documentStore } from '$lib/stores/document.svelte';

  interface Props {
    type: 'text' | 'highlight';
  }

  let { type }: Props = $props();

  let isOpen = $state(false);
  let wrapperEl = $state<HTMLDivElement>(null!);
  let customInputEl = $state<HTMLInputElement>(null!);

  let currentColor = $derived.by(() => {
    const editor = documentStore.editor;
    if (!editor) return type === 'text' ? '#000000' : '#ffff00';
    documentStore.transactionVersion;
    if (type === 'text') {
      return editor.getAttributes('textStyle').color || '';
    } else {
      return editor.getAttributes('highlight').color || '';
    }
  });

  let displayColor = $derived(currentColor || (type === 'text' ? '#000000' : 'transparent'));
  let hasColor = $derived(currentColor !== '');

  const swatches = [
    '#000000', '#434343', '#666666', '#999999', '#b7b7b7', '#cccccc', '#d9d9d9', '#efefef', '#f3f3f3', '#ffffff',
    '#980000', '#ff0000', '#ff9900', '#ffff00', '#00ff00', '#00ffff', '#4a86e8', '#0000ff', '#9900ff', '#ff00ff',
    '#e6b8af', '#f4cccc', '#fce5cd', '#fff2cc', '#d9ead3', '#d0e0e3', '#c9daf8', '#cfe2f3', '#d9d2e9', '#ead1dc',
    '#dd7e6b', '#ea9999', '#f9cb9c', '#ffe599', '#b6d7a8', '#a2c4c9', '#a4c2f4', '#9fc5e8', '#b4a7d6', '#d5a6bd',
    '#cc4125', '#e06666', '#f6b26b', '#ffd966', '#93c47d', '#76a5af', '#6d9eeb', '#6fa8dc', '#8e7cc3', '#c27ba0',
    '#a61c00', '#cc0000', '#e69138', '#f1c232', '#6aa84f', '#45818e', '#3c78d8', '#3d85c6', '#674ea7', '#a64d79',
    '#85200c', '#990000', '#b45f06', '#bf9000', '#38761d', '#134f5c', '#1155cc', '#0b5394', '#351c75', '#741b47',
  ];

  function pickColor(color: string) {
    const editor = documentStore.editor;
    if (!editor) return;
    if (type === 'text') {
      editor.chain().focus().setColor(color).run();
    } else {
      editor.chain().focus().toggleHighlight({ color }).run();
    }
    isOpen = false;
  }

  function removeColor() {
    const editor = documentStore.editor;
    if (!editor) return;
    if (type === 'text') {
      editor.chain().focus().unsetColor().run();
    } else {
      editor.chain().focus().unsetHighlight().run();
    }
    isOpen = false;
  }

  function openCustom() {
    customInputEl?.click();
  }

  function handleCustomColor(event: Event) {
    const input = event.target as HTMLInputElement;
    pickColor(input.value);
  }

  function handleWindowClick(e: MouseEvent) {
    if (isOpen && wrapperEl && !wrapperEl.contains(e.target as Node)) {
      isOpen = false;
    }
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<svelte:window onclick={handleWindowClick} />

<div class="color-picker-wrapper" bind:this={wrapperEl}>
  <button
    class="color-trigger"
    class:active={isOpen}
    title={type === 'text' ? 'Text color' : 'Highlight color'}
    onmousedown={(e) => e.preventDefault()}
    onclick={(e) => { e.stopPropagation(); isOpen = !isOpen; }}
  >
    <span class="color-icon" style="border-bottom: 3px solid {displayColor}">
      {#if type === 'text'}A{:else}<i class="fa-solid fa-highlighter" style="font-size: 11px"></i>{/if}
    </span>
    <svg class="chevron" width="8" height="5" viewBox="0 0 8 5">
      <path d="M1 1l3 3 3-3" stroke="currentColor" stroke-width="1.2" fill="none" stroke-linecap="round" stroke-linejoin="round"/>
    </svg>
  </button>

  {#if isOpen}
    <div class="swatch-dropdown" onclick={(e) => e.stopPropagation()}>
      <button
        class="no-color-btn"
        onmousedown={(e) => e.preventDefault()}
        onclick={removeColor}
      >
        <span class="no-color-swatch" class:highlight-type={type === 'highlight'}>
          {#if !hasColor}<i class="fa-solid fa-check" style="font-size: 9px; color: #1a73e8;"></i>{/if}
        </span>
        <span>{type === 'text' ? 'Automatic' : 'No Color'}</span>
      </button>
      <div class="swatch-grid">
        {#each swatches as color}
          <button
            class="swatch"
            class:active={currentColor === color}
            style="background: {color}; {color === '#ffffff' ? 'border: 1px solid #d4d4d4;' : ''}"
            title={color}
            onmousedown={(e) => e.preventDefault()}
            onclick={() => pickColor(color)}
          ></button>
        {/each}
      </div>
      <button
        class="custom-color-btn"
        onmousedown={(e) => e.preventDefault()}
        onclick={openCustom}
      >
        <i class="fa-solid fa-palette" style="font-size: 11px;"></i>
        <span>Custom Color...</span>
      </button>
      <input
        type="color"
        bind:this={customInputEl}
        value={currentColor || '#000000'}
        oninput={handleCustomColor}
        class="hidden-input"
      />
    </div>
  {/if}
</div>

<style>
  .color-picker-wrapper {
    position: relative;
    display: inline-flex;
  }

  .color-trigger {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 1px;
    height: 28px;
    padding: 0 4px;
    border: none;
    border-radius: 4px;
    background: transparent;
    cursor: pointer;
    transition: background 0.15s;
  }

  .color-trigger:hover {
    background: #e0e0e0;
  }

  .color-trigger.active {
    background: #d0d0d0;
  }

  .color-icon {
    font-size: 14px;
    font-weight: bold;
    line-height: 1;
    padding-bottom: 1px;
  }

  .chevron {
    color: #666;
    flex-shrink: 0;
  }

  .swatch-dropdown {
    position: absolute;
    top: calc(100% + 4px);
    left: 0;
    background: white;
    border: 1px solid #ddd;
    border-radius: 8px;
    box-shadow: 0 4px 16px rgba(0, 0, 0, 0.14);
    z-index: 1200;
    padding: 8px;
    width: 220px;
  }

  .no-color-btn {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 6px 8px;
    border: none;
    border-radius: 4px;
    background: none;
    cursor: pointer;
    font-size: 12px;
    color: #333;
    transition: background 0.15s;
  }

  .no-color-btn:hover {
    background: #f0f4ff;
  }

  .no-color-swatch {
    width: 18px;
    height: 18px;
    border: 1px solid #ccc;
    border-radius: 3px;
    background: white;
    display: flex;
    align-items: center;
    justify-content: center;
    position: relative;
  }

  .no-color-swatch.highlight-type {
    background: linear-gradient(
      135deg,
      white 40%,
      transparent 40%,
      transparent 50%,
      #cc0000 50%,
      #cc0000 55%,
      transparent 55%
    );
  }

  .swatch-grid {
    display: grid;
    grid-template-columns: repeat(10, 1fr);
    gap: 2px;
    padding: 6px 0;
  }

  .swatch {
    width: 18px;
    height: 18px;
    border: 1px solid transparent;
    border-radius: 2px;
    cursor: pointer;
    padding: 0;
    transition: transform 0.1s, border-color 0.1s;
  }

  .swatch:hover {
    transform: scale(1.2);
    border-color: #666;
    z-index: 1;
  }

  .swatch.active {
    border-color: #1a73e8;
    border-width: 2px;
    border-radius: 3px;
  }

  .custom-color-btn {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 6px 8px;
    border: none;
    border-top: 1px solid #eee;
    border-radius: 0 0 4px 4px;
    background: none;
    cursor: pointer;
    font-size: 12px;
    color: #333;
    transition: background 0.15s;
  }

  .custom-color-btn:hover {
    background: #f0f4ff;
  }

  .hidden-input {
    position: absolute;
    width: 0;
    height: 0;
    opacity: 0;
    pointer-events: none;
  }
</style>
