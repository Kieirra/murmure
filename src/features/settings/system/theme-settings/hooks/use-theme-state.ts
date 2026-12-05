import { invoke } from '@tauri-apps/api/core';
import { toast } from 'react-toastify';
import { useTranslation } from '@/i18n';
import { logError } from '@/components/lib/log';
import { toThemePreference } from '@/components/lib/theme';
import { useSystemTheme } from '@/components/hooks/use-system-theme';
import { useThemePreference } from '@/components/hooks/use-theme-preference';

export const useThemeState = () => {
    const theme = useThemePreference() ?? 'system';
    const systemTheme = useSystemTheme();
    const { t } = useTranslation();

    const saveTheme = async (value: string) => {
        const preference = toThemePreference(value);
        try {
            await invoke('set_theme', { theme: preference });
        } catch (error) {
            logError('Failed to save theme', error);
            toast.error(t('Failed to save theme'));
        }
    };

    return { theme, systemTheme, saveTheme };
};
