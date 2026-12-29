import { type Diagnostic, linter, lintGutter } from '@codemirror/lint';
import {
    Decoration,
    type DecorationSet,
    EditorView,
    type PluginValue,
    type Range,
    StateField,
    ViewPlugin,
    type ViewUpdate,
} from '@uiw/react-codemirror';
import { type CodeMirrorParseResult, parse_crochet } from 'crochet-rs';

const crochetTheme = EditorView.theme({
    '.cm-stitch': { color: '#56a8f5' },
    '.cm-number': { color: '#e5ab2e' },
    '.cm-keyword': { color: '#c477db' },
    '.cm-unknown': { color: '#fa6675' },
});

const crochetParseState = StateField.define<CodeMirrorParseResult>({
    create(state) {
        const text = state.doc.toString();
        return text.length > 0
            ? parse_crochet(text)
            : { tokens: [], diagnostics: [] };
    },
    update(value, tr) {
        if (!tr.docChanged) {
            return value;
        }

        const text = tr.newDoc.toString();
        return text.length > 0
            ? parse_crochet(text)
            : { tokens: [], diagnostics: [] };
    },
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
        const { tokens } = view.state.field(crochetParseState);
        const widgets: Range<Decoration>[] = [];

        for (const token of tokens) {
            widgets.push(
                Decoration.mark({
                    class: `cm-${token.className}`,
                }).range(token.from, token.to),
            );
        }

        return Decoration.set(widgets, true);
    }
}

const crochetLangPlugin = ViewPlugin.fromClass(CrochetLangPluginValue, {
    decorations: (value) => value.decorations,
});

const crochetLinter = linter(
    (view): Diagnostic[] => {
        const { diagnostics } = view.state.field(crochetParseState);
        return diagnostics satisfies Diagnostic[];
    },
    { delay: 150 },
);

export const crochetLang = () => [
    crochetParseState,
    crochetLangPlugin,
    crochetLinter,
    lintGutter(),
    crochetTheme,
];
