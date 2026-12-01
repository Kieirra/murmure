import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { useEffect, useState } from 'react';
import { logWarn } from '@/components/lib/log';

interface Statistic {
    writing_speed_wpm: number;
    words_current_month: number;
    local_audio_mb: number;
    time_saved_seconds: number;
    next_reset_timestamp: number;
}

export const useGetStatistic = () => {
    const [statistic, setStatistic] = useState<Statistic | null>(null);

    useEffect(() => {
        const fetchStatistic = async () => {
            const stats = await invoke<Statistic>('get_usage_stats');
            setStatistic(stats);
        };

        fetchStatistic().catch((e) => logWarn('Failed to load usage stats', e));

        const unlisten = listen('stats_updated', () => {
            fetchStatistic().catch((e) => logWarn('Failed to load usage stats', e));
        });

        return () => {
            unlisten.then((fn) => fn());
        };
    }, []);

    if (statistic == null) {
        return {
            wpm: 0,
            words: 0,
            localAudioMb: 0,
            timeSavedSeconds: 0,
            nextResetTimestamp: null,
        };
    }

    return {
        wpm: statistic.writing_speed_wpm,
        words: statistic.words_current_month,
        localAudioMb: statistic.local_audio_mb,
        timeSavedSeconds: statistic.time_saved_seconds,
        nextResetTimestamp: statistic.next_reset_timestamp,
    };
};
