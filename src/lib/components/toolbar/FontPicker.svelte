<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { documentStore } from '$lib/stores/document.svelte';

  const DEFAULT_FONT = 'Helvetica Neue';
  const RECENT_FONTS_KEY = 'fontPicker.recentFonts';
  const MAX_RECENTS = 6;
  const ITEM_HEIGHT = 29;
  const LIST_HEIGHT = 320;
  const BUFFER = 5;

  const FALLBACK_FONTS = [
    'Arial',
    'Comic Sans MS',
    'Courier New',
    'Georgia',
    'Helvetica',
    'Helvetica Neue',
    'Impact',
    'Lucida Console',
    'Times New Roman',
    'Trebuchet MS',
    'Verdana',
  ];

  let allFonts = $state<string[]>(FALLBACK_FONTS);
  let recentFonts = $state<string[]>([]);
  let isOpen = $state(false);
  let searchQuery = $state('');
  let highlightIndex = $state(-1);
  let scrollTop = $state(0);
  let dropdownEl = $state<HTMLDivElement>(null!);
  let searchInputEl = $state<HTMLInputElement>(null!);
  let listEl = $state<HTMLDivElement>(null!);

  let currentFont = $derived.by(() => {
    const editor = documentStore.editor;
    if (!editor) return DEFAULT_FONT;
    documentStore.transactionVersion;
    const attrs = editor.getAttributes('textStyle');
    return attrs.fontFamily || DEFAULT_FONT;
  });

  let filteredFonts = $derived.by(() => {
    if (!searchQuery) return allFonts;
    const q = searchQuery.toLowerCase();
    return allFonts.filter((f) => f.toLowerCase().includes(q));
  });

  type ListItem = { type: 'font'; name: string; section: 'recent' | 'all' } | { type: 'separator' };
  let displayList = $derived.by((): ListItem[] => {
    const items: ListItem[] = [];
    if (!searchQuery && recentFonts.length > 0) {
      for (const f of recentFonts) {
        items.push({ type: 'font', name: f, section: 'recent' });
      }
      items.push({ type: 'separator' });
    }
    for (const f of filteredFonts) {
      items.push({ type: 'font', name: f, section: 'all' });
    }
    return items;
  });

  let selectableItems = $derived(
    displayList.filter((item): item is Extract<ListItem, { type: 'font' }> => item.type === 'font')
  );

  // Build a map from display index -> selectable index (precomputed)
  let selectableIndexMap = $derived.by(() => {
    const map: number[] = [];
    let count = -1;
    for (let i = 0; i < displayList.length; i++) {
      if (displayList[i].type === 'font') count++;
      map.push(count);
    }
    return map;
  });

  // Virtual scroll: which slice of displayList to render
  let totalHeight = $derived(displayList.length * ITEM_HEIGHT);
  let visibleStart = $derived(Math.max(0, Math.floor(scrollTop / ITEM_HEIGHT) - BUFFER));
  let visibleEnd = $derived(
    Math.min(displayList.length, Math.ceil((scrollTop + LIST_HEIGHT) / ITEM_HEIGHT) + BUFFER)
  );
  let visibleItems = $derived(displayList.slice(visibleStart, visibleEnd));
  let offsetY = $derived(visibleStart * ITEM_HEIGHT);

  onMount(() => {
    loadRecentFonts();
    loadSystemFonts();
  });

  async function loadSystemFonts() {
    try {
      const fonts = await invoke<string[]>('get_system_fonts');
      if (fonts.length > 0) {
        allFonts = fonts;
      }
    } catch {
      // Keep fallback fonts
    }
  }

  function loadRecentFonts() {
    try {
      const stored = localStorage.getItem(RECENT_FONTS_KEY);
      if (stored) {
        recentFonts = JSON.parse(stored);
      }
    } catch {
      recentFonts = [];
    }
  }

  function saveRecentFonts() {
    localStorage.setItem(RECENT_FONTS_KEY, JSON.stringify(recentFonts));
  }

  function addToRecents(font: string) {
    recentFonts = [font, ...recentFonts.filter((f) => f !== font)].slice(0, MAX_RECENTS);
    saveRecentFonts();
  }

  function toggle() {
    if (isOpen) {
      close();
    } else {
      open();
    }
  }

  function open() {
    isOpen = true;
    searchQuery = '';
    highlightIndex = -1;
    scrollTop = 0;
    requestAnimationFrame(() => {
      searchInputEl?.focus();
      if (listEl) listEl.scrollTop = 0;
    });
  }

  function close() {
    isOpen = false;
    searchQuery = '';
    highlightIndex = -1;
  }

  function selectFont(font: string) {
    documentStore.editor?.chain().focus().setFontFamily(font).run();
    addToRecents(font);
    close();
  }

  function scrollHighlightIntoView() {
    if (highlightIndex < 0) return;
    // Find the display index for this selectable index
    let displayIdx = 0;
    let count = -1;
    for (let i = 0; i < displayList.length; i++) {
      if (displayList[i].type === 'font') count++;
      if (count === highlightIndex) { displayIdx = i; break; }
    }
    const itemTop = displayIdx * ITEM_HEIGHT;
    const itemBottom = itemTop + ITEM_HEIGHT;
    if (listEl) {
      if (itemTop < listEl.scrollTop) {
        listEl.scrollTop = itemTop;
      } else if (itemBottom > listEl.scrollTop + LIST_HEIGHT) {
        listEl.scrollTop = itemBottom - LIST_HEIGHT;
      }
    }
  }

  function handleKeydown(e: KeyboardEvent) {
    if (!isOpen) return;

    switch (e.key) {
      case 'ArrowDown':
        e.preventDefault();
        highlightIndex = Math.min(highlightIndex + 1, selectableItems.length - 1);
        scrollHighlightIntoView();
        break;
      case 'ArrowUp':
        e.preventDefault();
        highlightIndex = Math.max(highlightIndex - 1, 0);
        scrollHighlightIntoView();
        break;
      case 'Enter':
        e.preventDefault();
        if (highlightIndex >= 0 && highlightIndex < selectableItems.length) {
          selectFont(selectableItems[highlightIndex].name);
        }
        break;
      case 'Escape':
        e.preventDefault();
        close();
        break;
    }
  }

  function handleClickOutside(e: MouseEvent) {
    if (isOpen && dropdownEl && !dropdownEl.contains(e.target as Node)) {
      close();
    }
  }

  function handleScroll() {
    if (listEl) scrollTop = listEl.scrollTop;
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<svelte:window onclick={handleClickOutside} />

<div class="font-picker-wrapper" bind:this={dropdownEl}>
  <button
    class="font-trigger"
    onclick={toggle}
    onmousedown={(e) => e.preventDefault()}
    title="Font family"
    style="font-family: '{currentFont}', sans-serif"
  >
    <span class="font-name">{currentFont}</span>
    <svg class="chevron" class:open={isOpen} width="10" height="6" viewBox="0 0 10 6">
      <path d="M1 1l4 4 4-4" stroke="currentColor" stroke-width="1.5" fill="none" stroke-linecap="round" stroke-linejoin="round"/>
    </svg>
  </button>

  {#if isOpen}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="font-dropdown" onkeydown={handleKeydown}>
      <div class="search-container">
        <input
          bind:this={searchInputEl}
          bind:value={searchQuery}
          class="search-input"
          type="text"
          placeholder="Search fonts..."
          onmousedown={(e) => e.stopPropagation()}
        />
      </div>
      <div class="font-list" bind:this={listEl} onscroll={handleScroll}>
        <div style="height: {totalHeight}px; position: relative;">
          <div style="position: absolute; top: {offsetY}px; left: 0; right: 0;">
            {#each visibleItems as item, vi}
              {@const displayIdx = visibleStart + vi}
              {#if item.type === 'separator'}
                <div class="separator" style="height: {ITEM_HEIGHT}px;">
                  <span class="separator-label">All Fonts</span>
                </div>
              {:else}
                {@const selIdx = selectableIndexMap[displayIdx]}
                <button
                  class="font-item"
                  class:highlighted={highlightIndex === selIdx}
                  class:active={item.name === currentFont}
                  style="font-family: '{item.name}', sans-serif; height: {ITEM_HEIGHT}px;"
                  onmousedown={(e) => e.preventDefault()}
                  onclick={() => selectFont(item.name)}
                  onmouseenter={() => { highlightIndex = selIdx; }}
                >
                  {item.name}
                  {#if item.name === currentFont}
                    <svg class="check" width="14" height="14" viewBox="0 0 14 14">
                      <path d="M2 7l3.5 3.5L12 4" stroke="currentColor" stroke-width="2" fill="none" stroke-linecap="round" stroke-linejoin="round"/>
                    </svg>
                  {/if}
                </button>
              {/if}
            {/each}
          </div>
        </div>
        {#if filteredFonts.length === 0}
          <div class="no-results">No fonts found</div>
        {/if}
      </div>
    </div>
  {/if}
</div>

<style>
  .font-picker-wrapper {
    position: relative;
  }

  .font-trigger {
    display: flex;
    align-items: center;
    gap: 4px;
    height: 28px;
    border: 1px solid #ddd;
    border-radius: 4px;
    padding: 0 8px;
    font-size: 12px;
    background: white;
    cursor: pointer;
    min-width: 140px;
    max-width: 180px;
  }

  .font-trigger:hover {
    background: #f5f5f5;
    border-color: #ccc;
  }

  .font-trigger:focus {
    outline: none;
    border-color: #1a73e8;
  }

  .font-name {
    flex: 1;
    text-align: left;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .chevron {
    flex-shrink: 0;
    color: #666;
    transition: transform 0.15s ease;
  }

  .chevron.open {
    transform: rotate(180deg);
  }

  .font-dropdown {
    position: absolute;
    top: calc(100% + 4px);
    left: 0;
    width: 260px;
    background: white;
    border: 1px solid #ddd;
    border-radius: 8px;
    box-shadow: 0 4px 16px rgba(0, 0, 0, 0.12);
    z-index: 1000;
    overflow: hidden;
  }

  .search-container {
    padding: 8px;
    border-bottom: 1px solid #eee;
  }

  .search-input {
    width: 100%;
    height: 30px;
    border: 1px solid #ddd;
    border-radius: 4px;
    padding: 0 8px;
    font-size: 12px;
    outline: none;
    box-sizing: border-box;
  }

  .search-input:focus {
    border-color: #1a73e8;
  }

  .font-list {
    max-height: 320px;
    overflow-y: auto;
  }

  .separator {
    display: flex;
    align-items: center;
    padding: 0 12px;
    border-top: 1px solid #eee;
    box-sizing: border-box;
  }

  .separator-label {
    font-size: 10px;
    font-weight: 600;
    color: #999;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .font-item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    width: 100%;
    padding: 0 12px;
    border: none;
    background: none;
    cursor: pointer;
    font-size: 13px;
    text-align: left;
    color: #333;
    box-sizing: border-box;
  }

  .font-item:hover,
  .font-item.highlighted {
    background: #f0f4ff;
  }

  .font-item.active {
    color: #1a73e8;
    font-weight: 500;
  }

  .check {
    flex-shrink: 0;
    color: #1a73e8;
  }

  .no-results {
    padding: 16px;
    text-align: center;
    color: #999;
    font-size: 12px;
  }
</style>
