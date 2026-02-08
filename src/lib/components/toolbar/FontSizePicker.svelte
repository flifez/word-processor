<script lang="ts">
  import { documentStore } from '$lib/stores/document.svelte';

  const sizes = ['8px', '10px', '12px', '14px', '16px', '18px', '20px', '24px', '28px', '32px', '36px', '48px', '72px'];

  let currentSize = $derived.by(() => {
    const editor = documentStore.editor;
    if (!editor) return '16px';
    documentStore.transactionVersion;
    const attrs = editor.getAttributes('textStyle');
    return attrs.fontSize || '16px';
  });

  function setSize(event: Event) {
    const select = event.target as HTMLSelectElement;
    documentStore.editor?.chain().focus().setFontSize(select.value).run();
  }
</script>

<select class="font-size-picker" value={currentSize} onchange={setSize} title="Font size">
  {#each sizes as size}
    <option value={size}>{parseInt(size)}</option>
  {/each}
</select>

<style>
  .font-size-picker {
    height: 28px;
    border: 1px solid #ddd;
    border-radius: 4px;
    padding: 0 4px;
    font-size: 12px;
    background: white;
    cursor: pointer;
    min-width: 55px;
  }

  .font-size-picker:focus {
    outline: none;
    border-color: #1a73e8;
  }
</style>
