import { useEffect } from 'react';
import { useSystemTheme } from '@/components/hooks/use-system-theme';
import { useThemePreference } from '@/components/hooks/use-theme-preference';
import { applyTheme, getAppliedTheme } from '@/components/lib/theme';

export const useTheme = () => {
    const systemTheme = useSystemTheme();
    const preference = useThemePreference();

    const resolved = preference === 'system' ? systemTheme : preference;

    useEffect(() => {
        if (resolved != null) {
            applyTheme(resolved);
        }
    }, [resolved]);

    return resolved ?? getAppliedTheme();
};
