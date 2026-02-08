<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { Editor } from '@tiptap/core';
  import StarterKit from '@tiptap/starter-kit';
  import Underline from '@tiptap/extension-underline';
  import TextAlign from '@tiptap/extension-text-align';
  import Image from '@tiptap/extension-image';
  import TextStyle from '@tiptap/extension-text-style';
  import Color from '@tiptap/extension-color';
  import FontFamily from '@tiptap/extension-font-family';
  import Highlight from '@tiptap/extension-highlight';
  import CharacterCount from '@tiptap/extension-character-count';
  import Subscript from '@tiptap/extension-subscript';
  import Superscript from '@tiptap/extension-superscript';
  import { FontSize } from '$lib/extensions/font-size';
  import { Indent } from '$lib/extensions/indent';
  import { LineSpacing } from '$lib/extensions/line-spacing';
  import { LetterSpacing } from '$lib/extensions/letter-spacing';
  import { TextTransform } from '$lib/extensions/text-transform';
  import { ParagraphSpacing } from '$lib/extensions/paragraph-spacing';
  import { documentStore } from '$lib/stores/document.svelte';

  let element: HTMLElement;
  let editor: Editor;

  onMount(() => {
    editor = new Editor({
      element,
      extensions: [
        StarterKit.configure({
          codeBlock: false,
          code: false,
        }),
        Underline,
        TextAlign.configure({ types: ['heading', 'paragraph'] }),
        Image.configure({ inline: false, allowBase64: true }),
        TextStyle,
        Color,
        FontFamily,
        Highlight.configure({ multicolor: true }),
        CharacterCount,
        FontSize,
        Indent,
        Subscript,
        Superscript,
        LineSpacing,
        LetterSpacing,
        TextTransform,
        ParagraphSpacing,
      ],
      content: { type: 'doc', content: [{ type: 'paragraph' }] },
      onTransaction: () => {
        // Force Svelte reactivity by re-assigning editor
        editor = editor;
        documentStore.transactionVersion++;
      },
      onUpdate: () => {
        documentStore.markDirty();
        documentStore.updateCounts();
      },
      onCreate: ({ editor: e }) => {
        documentStore.setEditor(e);
        documentStore.updateCounts();
      },
      editorProps: {
        handleDrop: (view, event, _slice, moved) => {
          if (!moved && event.dataTransfer?.files?.length) {
            const file = event.dataTransfer.files[0];
            if (file.type.startsWith('image/')) {
              event.preventDefault();
              const reader = new FileReader();
              reader.onload = () => {
                const src = reader.result as string;
                const pos = view.posAtCoords({ left: event.clientX, top: event.clientY });
                if (pos) {
                  const node = view.state.schema.nodes.image.create({ src });
                  const tr = view.state.tr.insert(pos.pos, node);
                  view.dispatch(tr);
                }
              };
              reader.readAsDataURL(file);
              return true;
            }
          }
          return false;
        },
        handlePaste: (view, event) => {
          const items = event.clipboardData?.items;
          if (!items) return false;

          for (const item of items) {
            if (item.type.startsWith('image/')) {
              event.preventDefault();
              const file = item.getAsFile();
              if (!file) continue;
              const reader = new FileReader();
              reader.onload = () => {
                const src = reader.result as string;
                const node = view.state.schema.nodes.image.create({ src });
                const tr = view.state.tr.replaceSelectionWith(node);
                view.dispatch(tr);
              };
              reader.readAsDataURL(file);
              return true;
            }
          }
          return false;
        },
      },
    });

    documentStore.setEditor(editor);
  });

  onDestroy(() => {
    editor?.destroy();
  });

  export function setContent(content: Record<string, unknown>) {
    editor?.commands.setContent(content);
    documentStore.markClean();
    documentStore.updateCounts();
  }

  export function getEditor(): Editor | null {
    return editor ?? null;
  }
</script>

<div class="editor-scroll">
  <div
    class="editor-page"
    style="transform: scale({documentStore.zoom / 100}); transform-origin: top center;"
  >
    <!-- Word-like margin corner indicators -->
    <div class="margin-corner top-left"></div>
    <div class="margin-corner top-right"></div>
    <div class="margin-corner bottom-left"></div>
    <div class="margin-corner bottom-right"></div>
    <div class="editor-content" bind:this={element}></div>
  </div>
</div>

<style>
  .editor-scroll {
    flex: 1;
    overflow-y: auto;
    background: #e8e8e8;
    padding: 24px 0;
  }

  .editor-page {
    position: relative;
    max-width: 816px;
    min-height: 1056px;
    margin: 0 auto;
    background: white;
    box-shadow: 0 2px 8px rgba(0, 0, 0, 0.15);
    padding: 96px;
    box-sizing: border-box;
  }

  .margin-corner {
    position: absolute;
    width: 10px;
    height: 10px;
    pointer-events: none;
  }

  .margin-corner.top-left {
    top: 86px;
    left: 86px;
    border-bottom: 1px solid #c0c0c0;
    border-right: 1px solid #c0c0c0;
  }

  .margin-corner.top-right {
    top: 86px;
    right: 86px;
    border-bottom: 1px solid #c0c0c0;
    border-left: 1px solid #c0c0c0;
  }

  .margin-corner.bottom-left {
    bottom: 86px;
    left: 86px;
    border-top: 1px solid #c0c0c0;
    border-right: 1px solid #c0c0c0;
  }

  .margin-corner.bottom-right {
    bottom: 86px;
    right: 86px;
    border-top: 1px solid #c0c0c0;
    border-left: 1px solid #c0c0c0;
  }

  .editor-content {
    outline: none;
    min-height: 100%;
  }

  .editor-content :global(.tiptap) {
    outline: none;
    min-height: 400px;
    font-family: 'Helvetica Neue', 'Helvetica', 'Arial', sans-serif;
  }

  .editor-content :global(.tiptap p) {
    margin: 0;
  }

  /* Cancel the upper half-leading so the first line sits flush with the margin corner.
     half-leading = (line-height - font-size) / 2  →  0.5lh - 0.5em  */
  .editor-content :global(.tiptap > :first-child) {
    margin-top: calc(-0.5lh + 0.5em);
  }

  .editor-content :global(.tiptap img) {
    max-width: 100%;
    height: auto;
    border-radius: 4px;
    margin: 8px 0;
  }

  .editor-content :global(.tiptap img.ProseMirror-selectednode) {
    outline: 2px solid #4a9eff;
    border-radius: 4px;
  }

  .editor-content :global(.tiptap h1) {
    font-size: 2em;
    margin: 0.67em 0;
  }

  .editor-content :global(.tiptap h2) {
    font-size: 1.5em;
    margin: 0.75em 0;
  }

  .editor-content :global(.tiptap h3) {
    font-size: 1.17em;
    margin: 0.83em 0;
  }

  .editor-content :global(.tiptap hr) {
    border: none;
    border-top: 2px solid #ddd;
    margin: 1em 0;
  }

  .editor-content :global(.tiptap ul),
  .editor-content :global(.tiptap ol) {
    padding-left: 24px;
    margin: 0.5em 0;
  }

  .editor-content :global(.tiptap li) {
    margin: 0.25em 0;
  }

  .editor-content :global(.tiptap blockquote) {
    border-left: 3px solid #c0c0c0;
    margin: 0.5em 0;
    padding-left: 16px;
    color: #555;
  }

  /* Format Painter cursor */
  .editor-content :global(.tiptap[data-format-painter]),
  .editor-content :global(.tiptap[data-format-painter] *) {
    cursor: copy !important;
  }

</style>
