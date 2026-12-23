import {
    Decoration,
    type DecorationSet,
    EditorView,
    type PluginSpec,
    type PluginValue,
    type Range,
    ViewPlugin,
    type ViewUpdate,
} from '@uiw/react-codemirror';
import { code_mirror_tokenize, type CodeMirrorToken } from 'crochet-rs';

const crochetTheme = EditorView.theme({
    '.cm-stitch': { color: '#56a8f5' },
    '.cm-number': { color: '#e5ab2e' },
    '.cm-keyword': { color: '#e68250' },
    '.cm-error': { textDecoration: 'underline wavy #fa6675' },
});

class CrochetLangPluginValue implements PluginValue {
    public decorations: DecorationSet;

    constructor(view: EditorView) {
        this.decorations = this.computeDecorations(view);
    }

    update(update: ViewUpdate) {
        if (update.docChanged) {
            this.decorations = this.computeDecorations(update.view);
        }
    }

    computeDecorations(view: EditorView) {
        const widgets: Range<Decoration>[] = [];
        const fullText = view.state.doc.toString();

        if (fullText.length === 0) {
            return Decoration.set(widgets, false);
        }

        const tokens: CodeMirrorToken[] = code_mirror_tokenize(fullText);

        for (const token of tokens) {
            widgets.push(
                Decoration.mark({
                    class: `cm-${token.className}`,
                }).range(token.start, token.end),
            );
        }

        return Decoration.set(widgets, true);
    }
}

const crochetLangPluginSpec: PluginSpec<CrochetLangPluginValue> = {
    decorations: (value) => value.decorations,
};

const crochetLangPlugin = ViewPlugin.fromClass(
    CrochetLangPluginValue,
    crochetLangPluginSpec,
);

export const crochetLang = () => [crochetLangPlugin, crochetTheme];
