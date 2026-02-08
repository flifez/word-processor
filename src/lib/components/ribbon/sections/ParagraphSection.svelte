<script lang="ts">
  import { documentStore } from '$lib/stores/document.svelte';
  import ToolbarButton from '../../toolbar/ToolbarButton.svelte';

  let editor = $derived(documentStore.editor);
  let _v = $derived(documentStore.transactionVersion);

  let isBulletList = $derived((_v, editor?.isActive('bulletList') ?? false));
  let isOrderedList = $derived((_v, editor?.isActive('orderedList') ?? false));
  let isBlockquote = $derived((_v, editor?.isActive('blockquote') ?? false));
  let isAlignLeft = $derived((_v, editor?.isActive({ textAlign: 'left' }) ?? false));
  let isAlignCenter = $derived((_v, editor?.isActive({ textAlign: 'center' }) ?? false));
  let isAlignRight = $derived((_v, editor?.isActive({ textAlign: 'right' }) ?? false));

  let showSpacingDropdown = $state(false);
  let spacingButtonEl = $state<HTMLButtonElement>(null!);

  const spacingOptions = ['1.0', '1.15', '1.5', '2.0', '2.5', '3.0'];

  let currentSpacing = $derived.by(() => {
    if (!editor) return '1.5';
    _v;
    const attrs = editor.getAttributes('paragraph');
    return attrs.lineSpacing || '1.5';
  });

  function setSpacing(value: string) {
    editor?.chain().focus().setLineSpacing(value).run();
    showSpacingDropdown = false;
  }

  function handleClickOutside(e: MouseEvent) {
    if (showSpacingDropdown && spacingButtonEl && !spacingButtonEl.contains(e.target as Node)) {
      showSpacingDropdown = false;
    }
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<svelte:window onclick={handleClickOutside} />

<div class="paragraph-section">
  <div class="para-row">
    <ToolbarButton
      onclick={() => editor?.chain().focus().toggleBulletList().run()}
      active={isBulletList}
      title="Bullet List"
    ><i class="fa-solid fa-list-ul"></i></ToolbarButton>
    <ToolbarButton
      onclick={() => editor?.chain().focus().toggleOrderedList().run()}
      active={isOrderedList}
      title="Ordered List"
    ><i class="fa-solid fa-list-ol"></i></ToolbarButton>
    <ToolbarButton
      onclick={() => editor?.chain().focus().decreaseIndent().run()}
      title="Decrease Indent"
    ><i class="fa-solid fa-outdent"></i></ToolbarButton>
    <ToolbarButton
      onclick={() => editor?.chain().focus().increaseIndent().run()}
      title="Increase Indent"
    ><i class="fa-solid fa-indent"></i></ToolbarButton>
    <ToolbarButton
      onclick={() => editor?.chain().focus().toggleBlockquote().run()}
      active={isBlockquote}
      title="Block Quote"
    ><i class="fa-solid fa-quote-left"></i></ToolbarButton>
  </div>
  <div class="para-row">
    <ToolbarButton
      onclick={() => editor?.chain().focus().setTextAlign('left').run()}
      active={isAlignLeft}
      title="Align Left"
    ><i class="fa-solid fa-align-left"></i></ToolbarButton>
    <ToolbarButton
      onclick={() => editor?.chain().focus().setTextAlign('center').run()}
      active={isAlignCenter}
      title="Align Center"
    ><i class="fa-solid fa-align-center"></i></ToolbarButton>
    <ToolbarButton
      onclick={() => editor?.chain().focus().setTextAlign('right').run()}
      active={isAlignRight}
      title="Align Right"
    ><i class="fa-solid fa-align-right"></i></ToolbarButton>

    <div class="spacing-wrapper">
      <button
        class="spacing-button"
        class:active={showSpacingDropdown}
        bind:this={spacingButtonEl}
        onmousedown={(e) => e.preventDefault()}
        onclick={(e) => { e.stopPropagation(); showSpacingDropdown = !showSpacingDropdown; }}
        title="Line Spacing"
      >
        <i class="fa-solid fa-arrows-up-down" style="font-size: 11px;"></i>
        <svg class="chevron" width="8" height="5" viewBox="0 0 8 5">
          <path d="M1 1l3 3 3-3" stroke="currentColor" stroke-width="1.2" fill="none" stroke-linecap="round" stroke-linejoin="round"/>
        </svg>
      </button>

      {#if showSpacingDropdown}
        <div class="spacing-dropdown">
          {#each spacingOptions as opt}
            <button
              class="spacing-option"
              class:selected={currentSpacing === opt}
              onmousedown={(e) => e.preventDefault()}
              onclick={() => setSpacing(opt)}
            >
              {opt}
              {#if currentSpacing === opt}
                <i class="fa-solid fa-check" style="font-size: 10px; color: #1a73e8;"></i>
              {/if}
            </button>
          {/each}
        </div>
      {/if}
    </div>
  </div>
</div>

<style>
  .paragraph-section {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .para-row {
    display: flex;
    align-items: center;
    gap: 1px;
    height: 28px;
  }

  .spacing-wrapper {
    position: relative;
  }

  .spacing-button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 2px;
    height: 28px;
    padding: 0 6px;
    border: none;
    border-radius: 4px;
    background: transparent;
    color: #333;
    cursor: pointer;
    font-size: 13px;
    transition: background 0.15s;
  }

  .spacing-button:hover {
    background: #e0e0e0;
  }

  .spacing-button.active {
    background: #d0d0d0;
  }

  .chevron {
    color: #666;
  }

  .spacing-dropdown {
    position: absolute;
    top: calc(100% + 4px);
    left: 0;
    background: white;
    border: 1px solid #ddd;
    border-radius: 6px;
    box-shadow: 0 4px 12px rgba(0, 0, 0, 0.12);
    z-index: 1000;
    overflow: hidden;
    min-width: 80px;
  }

  .spacing-option {
    display: flex;
    align-items: center;
    justify-content: space-between;
    width: 100%;
    padding: 6px 12px;
    border: none;
    background: none;
    cursor: pointer;
    font-size: 12px;
    color: #333;
    gap: 8px;
  }

  .spacing-option:hover {
    background: #f0f4ff;
  }

  .spacing-option.selected {
    color: #1a73e8;
    font-weight: 500;
  }
</style>
