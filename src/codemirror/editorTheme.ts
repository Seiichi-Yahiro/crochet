import { EditorView } from '@uiw/react-codemirror';

const thumbColor = '#4b5563';
const trackColor = '#282c34';

export const editorTheme = EditorView.theme(
    {
        '.cm-scroller': {
            scrollbarWidth: 'thin',
            scrollbarColor: `${thumbColor} ${trackColor}`,
        },
        '.cm-gutters.cm-gutters': {
            borderRight: `1px solid ${thumbColor}`,
        },
    },
    { dark: true },
);
