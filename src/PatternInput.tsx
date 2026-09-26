import { send_to_bevy } from 'crochet-rs';
import { useState } from 'react';
import { Button } from './components/Button.tsx';
import { Textarea } from './components/Textarea.tsx';

type PatternInputProps = {
    className?: string;
};

export const PatternInput = ({ className }: PatternInputProps) => {
    const [text, setText] = useState('');

    return (
        <div className={className}>
            <Textarea
                className="w-full"
                value={text}
                onChange={(event) => {
                    setText(event.target.value);
                }}
            />
            <Button
                variant="outline"
                onClick={() => {
                    send_to_bevy('SetPattern', text);
                }}
            >
                Update
            </Button>
        </div>
    );
};
