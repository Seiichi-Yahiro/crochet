import { EditorView } from '@uiw/react-codemirror';

const thumbColor = '#4b5563';
const trackColor = '#282c34';

export const darkScrollbarTheme = EditorView.theme(
    {
        '.cm-scroller': {
            scrollbarWidth: 'thin',
            scrollbarColor: `${thumbColor} ${trackColor}`,
        },
    },
    { dark: true },
);
