import { Extension } from '@tiptap/core';

declare module '@tiptap/core' {
  interface Commands<ReturnType> {
    indent: {
      increaseIndent: () => ReturnType;
      decreaseIndent: () => ReturnType;
      setIndent: (px: number) => ReturnType;
      setHangingIndent: (px: number) => ReturnType;
    };
  }
}

// 1cm at 96dpi ≈ 37.795px
const CM_PX = 96 / 2.54;
// Content area width (816px page - 96px×2 margins)
const MAX_INDENT_PX = 624 - CM_PX; // leave at least 1cm of content

const BLOCK_TYPES = ['paragraph', 'heading'];

export const Indent = Extension.create({
  name: 'indent',

  addGlobalAttributes() {
    return [
      {
        types: BLOCK_TYPES,
        attributes: {
          indent: {
            default: 0,
            parseHTML: (element) => {
              const marginLeft = element.style.marginLeft;
              if (!marginLeft) return 0;
              const px = parseFloat(marginLeft);
              return isNaN(px) ? 0 : px;
            },
            renderHTML: (attributes) => {
              if (!attributes.indent) return {};
              return {
                style: `margin-left: ${attributes.indent}px`,
              };
            },
          },
          hangingIndent: {
            default: 0,
            parseHTML: (element) => {
              const textIndent = element.style.textIndent;
              if (!textIndent) return 0;
              const px = parseFloat(textIndent);
              return isNaN(px) ? 0 : px;
            },
            renderHTML: (attributes) => {
              if (!attributes.hangingIndent) return {};
              return {
                style: `text-indent: ${attributes.hangingIndent}px`,
              };
            },
          },
        },
      },
    ];
  },

  addCommands() {
    return {
      increaseIndent:
        () =>
        ({ tr, state, dispatch }) => {
          const { from, to } = state.selection;
          let changed = false;

          state.doc.nodesBetween(from, to, (node, pos) => {
            if (node.isBlock && BLOCK_TYPES.includes(node.type.name)) {
              const current = node.attrs.indent ?? 0;
              const next = Math.min(MAX_INDENT_PX, current + CM_PX);
              if (next !== current) {
                if (dispatch) {
                  tr.setNodeMarkup(pos, undefined, {
                    ...node.attrs,
                    indent: Math.round(next),
                  });
                }
                changed = true;
              }
            }
          });

          return changed;
        },

      decreaseIndent:
        () =>
        ({ tr, state, dispatch }) => {
          const { from, to } = state.selection;
          let changed = false;

          state.doc.nodesBetween(from, to, (node, pos) => {
            if (node.isBlock && BLOCK_TYPES.includes(node.type.name)) {
              const current = node.attrs.indent ?? 0;
              const next = Math.max(0, current - CM_PX);
              if (next !== current) {
                if (dispatch) {
                  tr.setNodeMarkup(pos, undefined, {
                    ...node.attrs,
                    indent: Math.round(next),
                  });
                }
                changed = true;
              }
            }
          });

          return changed;
        },

      setIndent:
        (px: number) =>
        ({ tr, state, dispatch }) => {
          const clamped = Math.max(0, Math.min(MAX_INDENT_PX, px));
          const { from, to } = state.selection;
          let changed = false;

          state.doc.nodesBetween(from, to, (node, pos) => {
            if (node.isBlock && BLOCK_TYPES.includes(node.type.name)) {
              if (dispatch) {
                tr.setNodeMarkup(pos, undefined, {
                  ...node.attrs,
                  indent: Math.round(clamped),
                });
              }
              changed = true;
            }
          });

          return changed;
        },

      setHangingIndent:
        (px: number) =>
        ({ tr, state, dispatch }) => {
          const { from, to } = state.selection;
          let changed = false;

          state.doc.nodesBetween(from, to, (node, pos) => {
            if (node.isBlock && BLOCK_TYPES.includes(node.type.name)) {
              if (dispatch) {
                tr.setNodeMarkup(pos, undefined, {
                  ...node.attrs,
                  hangingIndent: px,
                });
              }
              changed = true;
            }
          });

          return changed;
        },
    };
  },

  addKeyboardShortcuts() {
    return {
      Tab: ({ editor }) => {
        return editor.commands.increaseIndent();
      },
      'Shift-Tab': ({ editor }) => {
        return editor.commands.decreaseIndent();
      },
    };
  },
});
