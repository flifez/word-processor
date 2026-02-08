<script lang="ts">
  import { documentStore } from '$lib/stores/document.svelte';

  let editor = $derived(documentStore.editor);
  let _v = $derived(documentStore.transactionVersion);

  interface StyleCard {
    name: string;
    fontFamily?: string;
    fontSize?: string;
    fontWeight?: string;
    fontStyle?: string;
    color?: string;
    apply: () => void;
    isActive: boolean;
  }

  let styles = $derived.by((): StyleCard[] => {
    if (!editor) return [];
    _v;
    return [
      {
        name: 'Normal',
        fontSize: '12px',
        apply: () => editor?.chain().focus().setParagraph().run(),
        isActive: editor?.isActive('paragraph') && !editor?.isActive('heading') && !editor?.isActive('blockquote'),
      },
      {
        name: 'Heading 1',
        fontSize: '16px',
        fontWeight: '700',
        color: '#1a1a2e',
        apply: () => editor?.chain().focus().toggleHeading({ level: 1 }).run(),
        isActive: editor?.isActive('heading', { level: 1 }) ?? false,
      },
      {
        name: 'Heading 2',
        fontSize: '14px',
        fontWeight: '700',
        color: '#1a1a2e',
        apply: () => editor?.chain().focus().toggleHeading({ level: 2 }).run(),
        isActive: editor?.isActive('heading', { level: 2 }) ?? false,
      },
      {
        name: 'Heading 3',
        fontSize: '12px',
        fontWeight: '700',
        color: '#333',
        apply: () => editor?.chain().focus().toggleHeading({ level: 3 }).run(),
        isActive: editor?.isActive('heading', { level: 3 }) ?? false,
      },
      {
        name: 'Title',
        fontSize: '20px',
        fontWeight: '300',
        color: '#1a1a2e',
        apply: () => editor?.chain().focus().toggleHeading({ level: 1 }).run(),
        isActive: false,
      },
      {
        name: 'Subtitle',
        fontSize: '13px',
        fontStyle: 'italic',
        color: '#666',
        apply: () => editor?.chain().focus().toggleHeading({ level: 2 }).run(),
        isActive: false,
      },
      {
        name: 'Quote',
        fontSize: '12px',
        fontStyle: 'italic',
        color: '#555',
        apply: () => editor?.chain().focus().toggleBlockquote().run(),
        isActive: editor?.isActive('blockquote') ?? false,
      },
    ];
  });

  let scrollEl = $state<HTMLDivElement>(null!);
</script>

<div class="styles-section">
  <div class="styles-scroll" bind:this={scrollEl}>
    {#each styles as style}
      <button
        class="style-card"
        class:active={style.isActive}
        onmousedown={(e) => e.preventDefault()}
        onclick={style.apply}
        title={style.name}
      >
        <span
          class="style-preview"
          style="
            font-size: {style.fontSize ?? '12px'};
            font-weight: {style.fontWeight ?? 'normal'};
            font-style: {style.fontStyle ?? 'normal'};
            color: {style.color ?? '#333'};
            {style.fontFamily ? `font-family: ${style.fontFamily};` : ''}
          "
        >{style.name}</span>
      </button>
    {/each}
  </div>
</div>

<style>
  .styles-section {
    display: flex;
    align-items: flex-start;
    height: 100%;
    padding-top: 0;
  }

  .styles-scroll {
    display: flex;
    gap: 4px;
    overflow-x: auto;
    overflow-y: hidden;
    padding: 2px 0;
    max-width: 340px;
    scrollbar-width: none;
  }

  .styles-scroll::-webkit-scrollbar {
    display: none;
  }

  .style-card {
    display: flex;
    align-items: center;
    justify-content: center;
    min-width: 64px;
    height: 52px;
    padding: 4px 8px;
    border: 1px solid #d4d4d4;
    border-radius: 4px;
    background: white;
    cursor: pointer;
    transition: border-color 0.15s, background 0.15s;
    flex-shrink: 0;
  }

  .style-card:hover {
    background: #f0f4ff;
    border-color: #aac4ff;
  }

  .style-card.active {
    border-color: #1a73e8;
    border-width: 2px;
    background: #e8f0fe;
  }

  .style-preview {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    line-height: 1.2;
    pointer-events: none;
  }
</style>
