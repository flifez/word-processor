import { Extension } from '@tiptap/core';

declare module '@tiptap/core' {
  interface Commands<ReturnType> {
    paragraphSpacing: {
      setSpaceBefore: (pt: number) => ReturnType;
      setSpaceAfter: (pt: number) => ReturnType;
      unsetParagraphSpacing: () => ReturnType;
    };
  }
}

const BLOCK_TYPES = ['paragraph', 'heading'];

export const ParagraphSpacing = Extension.create({
  name: 'paragraphSpacing',

  addGlobalAttributes() {
    return [
      {
        types: BLOCK_TYPES,
        attributes: {
          spaceBefore: {
            default: null,
            parseHTML: (element) => {
              const mt = element.style.marginTop;
              if (!mt) return null;
              const val = parseFloat(mt);
              return isNaN(val) ? null : val;
            },
            renderHTML: (attributes) => {
              if (attributes.spaceBefore == null) return {};
              return { style: `margin-top: ${attributes.spaceBefore}pt` };
            },
          },
          spaceAfter: {
            default: null,
            parseHTML: (element) => {
              const mb = element.style.marginBottom;
              if (!mb) return null;
              const val = parseFloat(mb);
              return isNaN(val) ? null : val;
            },
            renderHTML: (attributes) => {
              if (attributes.spaceAfter == null) return {};
              return { style: `margin-bottom: ${attributes.spaceAfter}pt` };
            },
          },
        },
      },
    ];
  },

  addCommands() {
    return {
      setSpaceBefore:
        (pt: number) =>
        ({ tr, state, dispatch }) => {
          const clamped = Math.max(0, Math.min(100, pt));
          const { from, to } = state.selection;
          let changed = false;

          state.doc.nodesBetween(from, to, (node, pos) => {
            if (node.isBlock && BLOCK_TYPES.includes(node.type.name)) {
              if (dispatch) {
                tr.setNodeMarkup(pos, undefined, {
                  ...node.attrs,
                  spaceBefore: clamped,
                });
              }
              changed = true;
            }
          });

          return changed;
        },

      setSpaceAfter:
        (pt: number) =>
        ({ tr, state, dispatch }) => {
          const clamped = Math.max(0, Math.min(100, pt));
          const { from, to } = state.selection;
          let changed = false;

          state.doc.nodesBetween(from, to, (node, pos) => {
            if (node.isBlock && BLOCK_TYPES.includes(node.type.name)) {
              if (dispatch) {
                tr.setNodeMarkup(pos, undefined, {
                  ...node.attrs,
                  spaceAfter: clamped,
                });
              }
              changed = true;
            }
          });

          return changed;
        },

      unsetParagraphSpacing:
        () =>
        ({ tr, state, dispatch }) => {
          const { from, to } = state.selection;
          let changed = false;

          state.doc.nodesBetween(from, to, (node, pos) => {
            if (node.isBlock && BLOCK_TYPES.includes(node.type.name)) {
              if (dispatch) {
                tr.setNodeMarkup(pos, undefined, {
                  ...node.attrs,
                  spaceBefore: null,
                  spaceAfter: null,
                });
              }
              changed = true;
            }
          });

          return changed;
        },
    };
  },
});
