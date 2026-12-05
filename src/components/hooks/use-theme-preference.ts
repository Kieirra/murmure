import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { AppSettings } from '@/features/settings/settings.types';
import { logWarn } from '@/components/lib/log';
import { ThemePreference, toThemePreference } from '@/components/lib/theme';

export const useThemePreference = () => {
    const [preference, setPreference] = useState<ThemePreference | null>(null);

    useEffect(() => {
        const loadTheme = async () => {
            try {
                const settings = await invoke<AppSettings>('get_all_settings');
                setPreference(toThemePreference(settings.theme));
            } catch (error) {
                logWarn('Failed to load theme', error);
            }
        };
        void loadTheme();
    }, []);

    useEffect(() => {
        const unlisten = listen<string>('theme-changed', (event) => {
            setPreference(toThemePreference(event.payload));
        });
        return () => {
            unlisten.then((fn) => fn());
        };
    }, []);

    return preference;
};
