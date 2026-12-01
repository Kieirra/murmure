import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { useState, useEffect } from 'react';
import { logWarn } from '@/components/lib/log';

interface HistoryEntry {
    id: number;
    timestamp: number;
    text: string;
}

export const useHistoryState = () => {
    const [history, setHistory] = useState<HistoryEntry[]>([]);

    useEffect(() => {
        const loadHistory = async () => {
            try {
                const entries = await invoke<HistoryEntry[]>('get_recent_transcriptions');
                setHistory(entries);
            } catch (e) {
                logWarn('Failed to load history', e);
            }
        };

        void loadHistory();

        const unlistenPromise = listen('history-updated', () => {
            void loadHistory();
        });

        return () => {
            unlistenPromise.then((unlisten) => unlisten());
        };
    }, []);

    return {
        history,
    };
};
