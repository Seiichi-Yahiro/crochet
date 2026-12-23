import { run_bevy } from 'crochet-rs';
import { useEffect, useRef } from 'react';

const canvasId = 'bevy-canvas';

type BevyCanvasProps = {
    className?: string;
};

export const BevyCanvas = ({ className }: BevyCanvasProps) => {
    const isBevyRunningRef = useRef(false);

    useEffect(() => {
        if (isBevyRunningRef.current) {
            return;
        }

        run_bevy(`#${canvasId}`);
        isBevyRunningRef.current = true;
    }, []);

    return (
        <div className={className}>
            <canvas id={canvasId} className="outline-0"></canvas>
        </div>
    );
};
