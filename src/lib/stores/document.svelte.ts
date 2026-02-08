import type { Editor } from '@tiptap/core';
import type { DocDefaults, DocumentMetadata, StyleDef } from '$lib/types/document';

class DocumentStore {
  filePath = $state('');
  fileName = $state('Untitled');
  isDirty = $state(false);
  wordCount = $state(0);
  characterCount = $state(0);
  metadata = $state<DocumentMetadata | null>(null);
  docDefaults = $state<DocDefaults>({ fontFamily: 'Sans-Serif', fontSize: '16px', color: '#000000', lineHeight: 1.5 });
  styles = $state<StyleDef[]>([]);
  editor = $state<Editor | null>(null);
  zoom = $state(100);
  transactionVersion = $state(0);

  get windowTitle(): string {
    const dirty = this.isDirty ? '* ' : '';
    return `${dirty}${this.fileName} - WordProcessor`;
  }

  setEditor(editor: Editor) {
    this.editor = editor;
  }

  markDirty() {
    this.isDirty = true;
  }

  markClean() {
    this.isDirty = false;
  }

  updateCounts() {
    if (!this.editor) return;

    const text = this.editor.state.doc.textContent;
    this.characterCount = text.length;
    this.wordCount = text.trim() ? text.trim().split(/\s+/).length : 0;
  }

  setFile(filePath: string) {
    this.filePath = filePath;
    if (filePath) {
      const parts = filePath.split('/');
      this.fileName = parts[parts.length - 1].replace('.wpdoc', '');
    } else {
      this.fileName = 'Untitled';
    }
  }

  reset() {
    this.filePath = '';
    this.fileName = 'Untitled';
    this.isDirty = false;
    this.wordCount = 0;
    this.characterCount = 0;
    this.metadata = null;
    this.docDefaults = { fontFamily: 'Sans-Serif', fontSize: '16px', color: '#000000', lineHeight: 1.5 };
    this.styles = [];
  }

  zoomIn() {
    this.zoom = Math.min(200, this.zoom + 10);
  }

  zoomOut() {
    this.zoom = Math.max(50, this.zoom - 10);
  }

  zoomReset() {
    this.zoom = 100;
  }
}

export const documentStore = new DocumentStore();
