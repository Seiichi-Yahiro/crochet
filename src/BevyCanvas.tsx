import { run_bevy } from 'crochet-rs';
import { useEffect, useRef } from 'react';

const canvasId = 'bevy-canvas';

type BevyCanvasProps = {
    className?: string;
};

export const BevyCanvas = ({ className }: BevyCanvasProps) => {
    const isBevyRunning = useRef(false);

    useEffect(() => {
        if (isBevyRunning.current) {
            return;
        }

        run_bevy(`#${canvasId}`);
        isBevyRunning.current = true;
    }, []);

    return (
        <div className={className}>
            <canvas id={canvasId} className="outline-0"></canvas>
        </div>
    );
};
