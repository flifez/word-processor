<script lang="ts">
  import DialogWrapper from './DialogWrapper.svelte';
  import { documentStore } from '$lib/stores/document.svelte';

  interface Props {
    visible: boolean;
    anchorEl?: HTMLElement;
    onclose: () => void;
  }

  let { visible, anchorEl, onclose }: Props = $props();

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
        apply: () => { editor?.chain().focus().setParagraph().run(); onclose(); },
        isActive: editor?.isActive('paragraph') && !editor?.isActive('heading') && !editor?.isActive('blockquote'),
      },
      {
        name: 'Heading 1',
        fontSize: '16px',
        fontWeight: '700',
        color: '#1a1a2e',
        apply: () => { editor?.chain().focus().toggleHeading({ level: 1 }).run(); onclose(); },
        isActive: editor?.isActive('heading', { level: 1 }) ?? false,
      },
      {
        name: 'Heading 2',
        fontSize: '14px',
        fontWeight: '700',
        color: '#1a1a2e',
        apply: () => { editor?.chain().focus().toggleHeading({ level: 2 }).run(); onclose(); },
        isActive: editor?.isActive('heading', { level: 2 }) ?? false,
      },
      {
        name: 'Heading 3',
        fontSize: '12px',
        fontWeight: '700',
        color: '#333',
        apply: () => { editor?.chain().focus().toggleHeading({ level: 3 }).run(); onclose(); },
        isActive: editor?.isActive('heading', { level: 3 }) ?? false,
      },
      {
        name: 'Title',
        fontSize: '20px',
        fontWeight: '300',
        color: '#1a1a2e',
        apply: () => { editor?.chain().focus().toggleHeading({ level: 1 }).run(); onclose(); },
        isActive: false,
      },
      {
        name: 'Subtitle',
        fontSize: '13px',
        fontStyle: 'italic',
        color: '#666',
        apply: () => { editor?.chain().focus().toggleHeading({ level: 2 }).run(); onclose(); },
        isActive: false,
      },
      {
        name: 'Quote',
        fontSize: '12px',
        fontStyle: 'italic',
        color: '#555',
        apply: () => { editor?.chain().focus().toggleBlockquote().run(); onclose(); },
        isActive: editor?.isActive('blockquote') ?? false,
      },
    ];
  });
</script>

<DialogWrapper title="Styles" {visible} {onclose} {anchorEl} width={400}>
  <div class="styles-grid">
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
</DialogWrapper>

<style>
  .styles-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(100px, 1fr));
    gap: 8px;
  }

  .style-card {
    display: flex;
    align-items: center;
    justify-content: center;
    height: 70px;
    padding: 8px;
    border: 1px solid #d4d4d4;
    border-radius: 6px;
    background: white;
    cursor: pointer;
    transition: border-color 0.15s, background 0.15s;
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
