<script lang="ts">
  interface Props {
    label: string;
    children: import('svelte').Snippet;
    onLaunch?: () => void;
    groupEl?: HTMLElement;
  }

  let { label, children, onLaunch, groupEl = $bindable() }: Props = $props();
</script>

<div class="ribbon-group" bind:this={groupEl}>
  <div class="ribbon-group-content">
    {@render children()}
  </div>
  <div class="ribbon-group-label">
    <span class="ribbon-group-label-text">{label}</span>
    {#if onLaunch}
      <button
        class="ribbon-group-launcher"
        onmousedown={(e) => e.preventDefault()}
        onclick={(e) => { e.stopPropagation(); onLaunch(); }}
        title="{label} options"
      >
        <i class="fa-solid fa-arrow-up-right-from-square"></i>
      </button>
    {/if}
  </div>
</div>

<style>
  .ribbon-group {
    display: flex;
    flex-direction: column;
    border-right: 1px solid #d4d4d4;
    padding: 0 6px;
    height: 82px;
  }

  .ribbon-group:last-child {
    border-right: none;
  }

  .ribbon-group-content {
    flex: 1;
    display: flex;
    align-items: flex-start;
    padding-top: 4px;
    gap: 2px;
    min-width: 0;
  }

  .ribbon-group-label {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 10px;
    color: #666;
    padding: 2px 0;
    line-height: 1;
    white-space: nowrap;
    user-select: none;
  }

  .ribbon-group-label-text {
    text-align: center;
    flex: 1;
  }

  .ribbon-group-launcher {
    position: absolute;
    right: -2px;
    display: flex;
    align-items: center;
    justify-content: center;
    width: 14px;
    height: 14px;
    padding: 0;
    border: none;
    border-radius: 2px;
    background: transparent;
    color: #888;
    cursor: pointer;
    font-size: 8px;
    transition: color 0.15s, background 0.15s;
  }

  .ribbon-group-launcher:hover {
    color: #1a73e8;
    background: #e8f0fe;
  }
</style>
