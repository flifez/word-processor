<script lang="ts">
  import { documentStore } from '$lib/stores/document.svelte';
  import { onMount } from 'svelte';

  interface Props {
    visible: boolean;
    onclose: () => void;
  }

  let { visible, onclose }: Props = $props();

  let searchTerm = $state('');
  let replaceTerm = $state('');
  let caseSensitive = $state(false);
  let matchCount = $state(0);
  let currentMatch = $state(0);

  let searchInput = $state<HTMLInputElement>(null!);

  $effect(() => {
    if (visible && searchInput) {
      searchInput.focus();
      searchInput.select();
    }
  });

  function findMatches(): { from: number; to: number }[] {
    const editor = documentStore.editor;
    if (!editor || !searchTerm) return [];

    const doc = editor.state.doc;
    const matches: { from: number; to: number }[] = [];
    const search = caseSensitive ? searchTerm : searchTerm.toLowerCase();

    doc.descendants((node, pos) => {
      if (node.isText && node.text) {
        const text = caseSensitive ? node.text : node.text.toLowerCase();
        let index = 0;
        while ((index = text.indexOf(search, index)) !== -1) {
          matches.push({ from: pos + index, to: pos + index + search.length });
          index += search.length;
        }
      }
    });

    return matches;
  }

  function updateSearch() {
    const matches = findMatches();
    matchCount = matches.length;
    currentMatch = matches.length > 0 ? 1 : 0;
    if (matches.length > 0) {
      goToMatch(matches, 0);
    }
  }

  function goToMatch(matches: { from: number; to: number }[], index: number) {
    const editor = documentStore.editor;
    if (!editor || matches.length === 0) return;

    const match = matches[index];
    editor.chain().focus().setTextSelection(match).run();
    currentMatch = index + 1;
  }

  function findNext() {
    const matches = findMatches();
    if (matches.length === 0) return;

    const nextIndex = currentMatch >= matches.length ? 0 : currentMatch;
    goToMatch(matches, nextIndex);
  }

  function findPrev() {
    const matches = findMatches();
    if (matches.length === 0) return;

    const prevIndex = currentMatch <= 1 ? matches.length - 1 : currentMatch - 2;
    goToMatch(matches, prevIndex);
  }

  function replaceCurrent() {
    const editor = documentStore.editor;
    if (!editor || !searchTerm) return;

    const { from, to } = editor.state.selection;
    const selectedText = editor.state.doc.textBetween(from, to);
    const compare = caseSensitive ? selectedText : selectedText.toLowerCase();
    const search = caseSensitive ? searchTerm : searchTerm.toLowerCase();

    if (compare === search) {
      editor.chain().focus().deleteSelection().insertContent(replaceTerm).run();
      findNext();
    } else {
      findNext();
    }
  }

  function replaceAll() {
    const editor = documentStore.editor;
    if (!editor || !searchTerm) return;

    const matches = findMatches();
    if (matches.length === 0) return;

    // Replace from end to start to maintain positions
    const reversedMatches = [...matches].reverse();
    editor.chain().focus();

    let chain = editor.chain();
    for (const match of reversedMatches) {
      chain = chain.setTextSelection(match).deleteSelection().insertContent(replaceTerm);
    }
    chain.run();

    matchCount = 0;
    currentMatch = 0;
  }

  function handleKeydown(event: KeyboardEvent) {
    if (event.key === 'Enter') {
      if (event.shiftKey) {
        findPrev();
      } else {
        findNext();
      }
    } else if (event.key === 'Escape') {
      onclose();
    }
  }
</script>

{#if visible}
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="find-replace" onkeydown={handleKeydown}>
    <div class="find-row">
      <input
        bind:this={searchInput}
        bind:value={searchTerm}
        oninput={updateSearch}
        placeholder="Find..."
        class="find-input"
      />
      <span class="match-info">{currentMatch}/{matchCount}</span>
      <button class="find-btn" onclick={findPrev} title="Previous (Shift+Enter)">▲</button>
      <button class="find-btn" onclick={findNext} title="Next (Enter)">▼</button>
      <label class="case-toggle" title="Case sensitive">
        <input type="checkbox" bind:checked={caseSensitive} onchange={updateSearch} />
        Aa
      </label>
      <button class="find-btn close-btn" onclick={onclose}>✕</button>
    </div>
    <div class="replace-row">
      <input
        bind:value={replaceTerm}
        placeholder="Replace..."
        class="find-input"
      />
      <button class="find-btn" onclick={replaceCurrent} title="Replace">Replace</button>
      <button class="find-btn" onclick={replaceAll} title="Replace all">All</button>
    </div>
  </div>
{/if}

<style>
  .find-replace {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 8px 12px;
    background: #f8f9fa;
    border-bottom: 1px solid #ddd;
    box-shadow: 0 2px 4px rgba(0, 0, 0, 0.1);
  }

  .find-row,
  .replace-row {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .find-input {
    flex: 1;
    padding: 4px 8px;
    border: 1px solid #ddd;
    border-radius: 4px;
    font-size: 13px;
    outline: none;
  }

  .find-input:focus {
    border-color: #1a73e8;
  }

  .match-info {
    font-size: 12px;
    color: #666;
    min-width: 40px;
    text-align: center;
  }

  .find-btn {
    border: none;
    background: transparent;
    cursor: pointer;
    padding: 4px 8px;
    border-radius: 4px;
    font-size: 12px;
    color: #333;
    white-space: nowrap;
  }

  .find-btn:hover {
    background: #e0e0e0;
  }

  .close-btn {
    font-size: 14px;
    color: #666;
  }

  .case-toggle {
    display: flex;
    align-items: center;
    gap: 2px;
    font-size: 12px;
    cursor: pointer;
    padding: 2px 6px;
    border-radius: 4px;
    color: #666;
  }

  .case-toggle:hover {
    background: #e0e0e0;
  }

  .case-toggle input {
    display: none;
  }
</style>
