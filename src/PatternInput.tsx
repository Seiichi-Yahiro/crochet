import ReactCodeMirror, { basicSetup } from '@uiw/react-codemirror';
import { send_to_bevy } from 'crochet-rs';
import { useState } from 'react';
import { crochetLang } from './codemirror/crochetlang.ts';
import { Button } from './components/Button.tsx';
import { cn } from './utils/cn.ts';

const extensions = [basicSetup(), crochetLang()];

type PatternInputProps = {
    className?: string;
};

export const PatternInput = ({ className }: PatternInputProps) => {
    const [text, setText] = useState('');

    return (
        <div className={cn('flex flex-col gap-1', className)}>
            <div>
                <Button
                    variant="outline"
                    onClick={() => {
                        send_to_bevy('SetPattern', text);
                    }}
                >
                    Update
                </Button>
            </div>
            <ReactCodeMirror
                className="size-full"
                height="100%"
                theme="dark"
                value={text}
                onChange={setText}
                extensions={extensions}
            />
        </div>
    );
};
