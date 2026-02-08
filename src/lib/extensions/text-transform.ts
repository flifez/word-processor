import { Extension } from '@tiptap/core';

declare module '@tiptap/core' {
  interface Commands<ReturnType> {
    textTransform: {
      setTextTransform: (value: string) => ReturnType;
      unsetTextTransform: () => ReturnType;
    };
  }
}

const BLOCK_TYPES = ['paragraph', 'heading'];

export const TextTransform = Extension.create({
  name: 'textTransform',

  addGlobalAttributes() {
    return [
      {
        types: BLOCK_TYPES,
        attributes: {
          textTransform: {
            default: null,
            parseHTML: (element) => element.style.textTransform || null,
            renderHTML: (attributes) => {
              if (!attributes.textTransform) return {};
              return { style: `text-transform: ${attributes.textTransform}` };
            },
          },
        },
      },
    ];
  },

  addCommands() {
    return {
      setTextTransform:
        (value: string) =>
        ({ tr, state, dispatch }) => {
          const { from, to } = state.selection;
          let changed = false;

          state.doc.nodesBetween(from, to, (node, pos) => {
            if (node.isBlock && BLOCK_TYPES.includes(node.type.name)) {
              if (dispatch) {
                tr.setNodeMarkup(pos, undefined, {
                  ...node.attrs,
                  textTransform: value,
                });
              }
              changed = true;
            }
          });

          return changed;
        },

      unsetTextTransform:
        () =>
        ({ tr, state, dispatch }) => {
          const { from, to } = state.selection;
          let changed = false;

          state.doc.nodesBetween(from, to, (node, pos) => {
            if (node.isBlock && BLOCK_TYPES.includes(node.type.name)) {
              if (dispatch) {
                tr.setNodeMarkup(pos, undefined, {
                  ...node.attrs,
                  textTransform: null,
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
