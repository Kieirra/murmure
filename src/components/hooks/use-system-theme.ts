import { useEffect, useState } from 'react';
import { getSystemTheme, ResolvedTheme, SYSTEM_LIGHT_QUERY } from '@/components/lib/theme';

export const useSystemTheme = () => {
    const [systemTheme, setSystemTheme] = useState<ResolvedTheme>(getSystemTheme);

    useEffect(() => {
        const media = window.matchMedia(SYSTEM_LIGHT_QUERY);
        const handleChange = () => setSystemTheme(getSystemTheme());
        media.addEventListener('change', handleChange);
        return () => media.removeEventListener('change', handleChange);
    }, []);

    return systemTheme;
};
