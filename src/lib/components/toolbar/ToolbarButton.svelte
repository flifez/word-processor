<script lang="ts">
  interface Props {
    onclick: () => void;
    ondblclick?: () => void;
    active?: boolean;
    disabled?: boolean;
    title?: string;
    children: import('svelte').Snippet;
  }

  let { onclick, ondblclick, active = false, disabled = false, title = '', children }: Props = $props();
</script>

<button
  class="toolbar-btn"
  class:active
  {disabled}
  {title}
  onmousedown={(e) => e.preventDefault()}
  {onclick}
  {ondblclick}
>
  {@render children()}
</button>

<style>
  .toolbar-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 28px;
    border: none;
    border-radius: 4px;
    background: transparent;
    color: #333;
    cursor: pointer;
    font-size: 13px;
    padding: 0;
    transition: background 0.15s;
  }

  .toolbar-btn:hover:not(:disabled) {
    background: #e0e0e0;
  }

  .toolbar-btn.active {
    background: #d0d0d0;
    color: #1a73e8;
  }

  .toolbar-btn:disabled {
    opacity: 0.4;
    cursor: default;
  }
</style>
