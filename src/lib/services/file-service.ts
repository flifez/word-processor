import { invoke } from '@tauri-apps/api/core';
import { save, open } from '@tauri-apps/plugin-dialog';
import type { DocumentResponse, SaveRequest } from '$lib/types/document';
import { documentStore } from '$lib/stores/document.svelte';

export async function newDocument(): Promise<DocumentResponse> {
  const response = await invoke<DocumentResponse>('new_document');
  documentStore.reset();
  return response;
}

export async function openDocument(): Promise<DocumentResponse | null> {
  const selected = await open({
    multiple: false,
    directory: false,
    filters: [{ name: 'WordProcessor Document', extensions: ['wpdoc'] }],
  });

  if (!selected) return null;

  const filePath = selected;
  const response = await invoke<DocumentResponse>('open_document', { filePath });

  documentStore.setFile(filePath as string);
  documentStore.metadata = response.metadata;
  documentStore.docDefaults = response.doc_defaults;
  documentStore.styles = response.styles;
  documentStore.markClean();

  return response;
}

export async function openDocumentAtPath(filePath: string): Promise<DocumentResponse> {
  const response = await invoke<DocumentResponse>('open_document', { filePath });

  documentStore.setFile(filePath);
  documentStore.metadata = response.metadata;
  documentStore.docDefaults = response.doc_defaults;
  documentStore.styles = response.styles;
  documentStore.markClean();

  return response;
}

export async function saveDocument(): Promise<DocumentResponse | null> {
  if (!documentStore.editor) return null;

  let filePath = documentStore.filePath;

  if (!filePath) {
    return saveDocumentAs();
  }

  return doSave(filePath);
}

export async function saveDocumentAs(): Promise<DocumentResponse | null> {
  if (!documentStore.editor) return null;

  const selected = await save({
    filters: [{ name: 'WordProcessor Document', extensions: ['wpdoc'] }],
  });

  if (!selected) return null;

  let filePath = selected;
  if (!filePath.endsWith('.wpdoc')) {
    filePath += '.wpdoc';
  }

  return doSave(filePath);
}

async function doSave(filePath: string): Promise<DocumentResponse> {
  const content = documentStore.editor!.getJSON();
  documentStore.updateCounts();

  const request: SaveRequest = {
    content,
    file_path: filePath,
    title: documentStore.fileName,
    authors: documentStore.metadata?.authors ?? [],
    word_count: documentStore.wordCount,
    character_count: documentStore.characterCount,
    doc_defaults: documentStore.docDefaults,
    styles: documentStore.styles,
  };

  const response = await invoke<DocumentResponse>('save_document', { request });

  documentStore.setFile(filePath);
  documentStore.metadata = response.metadata;
  documentStore.markClean();

  return response;
}
