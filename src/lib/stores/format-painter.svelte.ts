import type { Editor } from '@tiptap/core';
import type { Mark } from '@tiptap/pm/model';

const PARAGRAPH_ATTRS = [
  'textAlign', 'lineSpacing', 'indent', 'hangingIndent', 'spaceBefore', 'spaceAfter'
] as const;

type ParagraphAttrs = Partial<Record<(typeof PARAGRAPH_ATTRS)[number], unknown>>;

class FormatPainterStore {
  isActive = $state(false);
  persistent = $state(false);
  storedMarks = $state<Mark[]>([]);
  storedAttrs = $state<ParagraphAttrs>({});
  hasCaptured = $state(false);

  capture(editor: Editor, persistent = false) {
    const { state } = editor;
    const { from, to } = state.selection;

    // Capture inline marks
    let marks: readonly Mark[];
    if (from === to) {
      marks = state.storedMarks || state.doc.resolve(from).marks();
    } else {
      const resolvedFrom = state.doc.resolve(from);
      marks = resolvedFrom.marks();
      if (marks.length === 0 && resolvedFrom.nodeAfter) {
        marks = resolvedFrom.nodeAfter.marks;
      }
    }

    // Capture paragraph attributes from the block at cursor
    const rpos = state.doc.resolve(from);
    const blockNode = rpos.parent;
    const attrs: ParagraphAttrs = {};
    if (blockNode.isTextblock) {
      for (const key of PARAGRAPH_ATTRS) {
        const val = blockNode.attrs[key];
        if (val != null) {
          attrs[key] = val;
        }
      }
    }

    this.storedMarks = [...marks];
    this.storedAttrs = attrs;
    this.hasCaptured = true;
    this.persistent = persistent;
    this.isActive = true;
  }

  apply(editor: Editor) {
    if (!this.isActive || !this.hasCaptured) {
      this.deactivate();
      return;
    }

    const { state } = editor;
    let { from, to } = state.selection;

    // If no selection (cursor click), expand to the word at cursor
    if (from === to) {
      const rpos = state.doc.resolve(from);
      const parent = rpos.parent;
      if (!parent.isTextblock) {
        if (!this.persistent) this.deactivate();
        return;
      }

      const text = parent.textContent;
      const offset = rpos.parentOffset;

      let start = offset;
      let end = offset;
      while (start > 0 && /\S/.test(text[start - 1])) start--;
      while (end < text.length && /\S/.test(text[end])) end++;

      if (start === end) {
        // Clicked on whitespace — apply paragraph formatting only
        this.applyParagraphAttrs(editor, from);
        if (!this.persistent) this.deactivate();
        return;
      }

      const nodeStart = rpos.start();
      from = nodeStart + start;
      to = nodeStart + end;
    }

    let tr = state.tr;
    const schema = state.schema;

    // Remove all marks from the range
    for (const markType of Object.values(schema.marks)) {
      tr = tr.removeMark(from, to, markType);
    }

    // Add stored marks
    for (const mark of this.storedMarks) {
      tr = tr.addMark(from, to, mark);
    }

    // Apply paragraph attributes to all textblocks in range
    state.doc.nodesBetween(from, to, (node, pos) => {
      if (node.isTextblock) {
        const newAttrs = { ...node.attrs };
        for (const key of PARAGRAPH_ATTRS) {
          if (key in this.storedAttrs) {
            newAttrs[key] = this.storedAttrs[key];
          } else {
            // Reset to schema default
            const spec = node.type.spec.attrs?.[key];
            if (spec) {
              newAttrs[key] = spec.default ?? null;
            }
          }
        }
        tr = tr.setNodeMarkup(pos, undefined, newAttrs);
      }
    });

    editor.view.dispatch(tr);

    if (!this.persistent) {
      this.deactivate();
    }
  }

  private applyParagraphAttrs(editor: Editor, pos: number) {
    const { state } = editor;
    let tr = state.tr;

    state.doc.nodesBetween(pos, pos, (node, nodePos) => {
      if (node.isTextblock) {
        const newAttrs = { ...node.attrs };
        for (const key of PARAGRAPH_ATTRS) {
          if (key in this.storedAttrs) {
            newAttrs[key] = this.storedAttrs[key];
          } else {
            const spec = node.type.spec.attrs?.[key];
            if (spec) {
              newAttrs[key] = spec.default ?? null;
            }
          }
        }
        tr = tr.setNodeMarkup(nodePos, undefined, newAttrs);
      }
    });

    editor.view.dispatch(tr);
  }

  deactivate() {
    this.isActive = false;
    this.persistent = false;
    this.storedMarks = [];
    this.storedAttrs = {};
    this.hasCaptured = false;
  }
}

export const formatPainterStore = new FormatPainterStore();
