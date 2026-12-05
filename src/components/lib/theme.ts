import { logWarn } from '@/components/lib/log';

export type ThemePreference = 'system' | 'dark' | 'light';
export type ResolvedTheme = 'dark' | 'light';

const THEME_STORAGE_KEY = 'murmure-theme';
export const SYSTEM_LIGHT_QUERY = '(prefers-color-scheme: light)';

export const applyTheme = (theme: ResolvedTheme) => {
    const root = document.documentElement;
    root.classList.add('theme-switching');
    root.classList.remove('dark', 'light');
    root.classList.add(theme);
    saveResolvedTheme(theme);
    requestAnimationFrame(() => requestAnimationFrame(() => root.classList.remove('theme-switching')));
};

export const toThemePreference = (value: string) => {
    if (value === 'dark' || value === 'light') {
        return value;
    }
    return 'system';
};

export const getSystemTheme = () => (window.matchMedia(SYSTEM_LIGHT_QUERY).matches ? 'light' : 'dark');

export const getAppliedTheme = () => (document.documentElement.classList.contains('light') ? 'light' : 'dark');

const saveResolvedTheme = (theme: ResolvedTheme) => {
    try {
        window.localStorage.setItem(THEME_STORAGE_KEY, theme);
    } catch (error) {
        logWarn('Failed to cache theme', error);
    }
};
