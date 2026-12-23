import { BevyCanvas } from './BevyCanvas.tsx';
import { PatternInput } from './PatternInput.tsx';

export const App = () => {
    return (
        <div className="flex size-full flex-row gap-1 p-1">
            <PatternInput className="min-w-0 flex-1" />
            <BevyCanvas className="flex-1" />
        </div>
    );
};
