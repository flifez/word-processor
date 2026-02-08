<script lang="ts">
  import { documentStore } from '$lib/stores/document.svelte';
</script>

<div class="statusbar">
  <div class="status-left">
    <span class="status-item">Words: {documentStore.wordCount}</span>
    <span class="status-item">Characters: {documentStore.characterCount}</span>
  </div>
  <div class="status-right">
    <button class="zoom-btn" onclick={() => documentStore.zoomOut()} title="Zoom out">−</button>
    <span class="zoom-value">{documentStore.zoom}%</span>
    <button class="zoom-btn" onclick={() => documentStore.zoomIn()} title="Zoom in">+</button>
    <button class="zoom-btn reset" onclick={() => documentStore.zoomReset()} title="Reset zoom">Reset</button>
  </div>
</div>

<style>
  .statusbar {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 4px 12px;
    background: #f0f0f0;
    border-top: 1px solid #ddd;
    font-size: 12px;
    color: #666;
    height: 24px;
    user-select: none;
  }

  .status-left {
    display: flex;
    gap: 16px;
  }

  .status-right {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .zoom-btn {
    border: none;
    background: transparent;
    cursor: pointer;
    padding: 2px 6px;
    border-radius: 3px;
    font-size: 12px;
    color: #666;
  }

  .zoom-btn:hover {
    background: #ddd;
  }

  .zoom-btn.reset {
    font-size: 11px;
    margin-left: 4px;
  }

  .zoom-value {
    min-width: 36px;
    text-align: center;
  }
</style>
