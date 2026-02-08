<script lang="ts">
  import { tick } from 'svelte';

  interface Props {
    title: string;
    visible: boolean;
    onclose: () => void;
    anchorEl?: HTMLElement;
    width?: number;
    children: import('svelte').Snippet;
  }

  let { title, visible, onclose, anchorEl, width = 380, children }: Props = $props();

  let dialogEl = $state<HTMLDivElement>(null!);
  let posX = $state(0);
  let posY = $state(0);

  function updatePosition() {
    if (!anchorEl) return;
    const rect = anchorEl.getBoundingClientRect();
    let x = rect.left;
    let y = rect.bottom + 4;

    // Clamp to viewport
    const vw = window.innerWidth;
    const vh = window.innerHeight;
    if (x + width > vw - 8) x = vw - width - 8;
    if (x < 8) x = 8;
    // Estimate max dialog height
    const maxH = 500;
    if (y + maxH > vh - 8) y = Math.max(8, rect.top - maxH - 4);

    posX = x;
    posY = y;
  }

  $effect(() => {
    if (visible && anchorEl) {
      tick().then(updatePosition);
    }
  });

  function handleWindowClick(e: MouseEvent) {
    if (!visible || !dialogEl) return;
    if (!dialogEl.contains(e.target as Node)) {
      onclose();
    }
  }

  function handleKeydown(e: KeyboardEvent) {
    if (visible && e.key === 'Escape') {
      e.stopPropagation();
      onclose();
    }
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<svelte:window onclick={handleWindowClick} onkeydown={handleKeydown} />

{#if visible}
  <!-- svelte-ignore a11y_no_static_element_interactions a11y_click_events_have_key_events -->
  <div
    class="dialog-wrapper"
    bind:this={dialogEl}
    style="left: {posX}px; top: {posY}px; width: {width}px;"
    onclick={(e) => e.stopPropagation()}
    onkeydown={() => {}}
    onmousedown={(e) => e.stopPropagation()}
  >
    <div class="dialog-titlebar">
      <span class="dialog-title">{title}</span>
      <button
        class="dialog-close"
        onclick={onclose}
        title="Close"
      >
        <i class="fa-solid fa-xmark"></i>
      </button>
    </div>
    <div class="dialog-content">
      {@render children()}
    </div>
  </div>
{/if}

<style>
  .dialog-wrapper {
    position: fixed;
    z-index: 1100;
    background: white;
    border: 1px solid #d4d4d4;
    border-radius: 8px;
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.18);
    display: flex;
    flex-direction: column;
    max-height: 480px;
  }

  .dialog-titlebar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 10px 12px 8px;
    border-bottom: 1px solid #e8e8e8;
    flex-shrink: 0;
  }

  .dialog-title {
    font-size: 13px;
    font-weight: 600;
    color: #333;
  }

  .dialog-close {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 24px;
    height: 24px;
    border: none;
    border-radius: 4px;
    background: transparent;
    color: #666;
    cursor: pointer;
    font-size: 13px;
    transition: background 0.15s, color 0.15s;
  }

  .dialog-close:hover {
    background: #e8e8e8;
    color: #333;
  }

  .dialog-content {
    padding: 12px;
    overflow-y: auto;
    flex: 1;
  }
</style>
