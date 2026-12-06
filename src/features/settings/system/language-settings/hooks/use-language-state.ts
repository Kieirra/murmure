import { invoke } from '@tauri-apps/api/core';
import { useEffect, useState } from 'react';
import { toast } from 'react-toastify';
import { useTranslation, i18n } from '@/i18n';
import { logError } from '@/components/lib/log';

export const SUPPORTED_LANGUAGES = [
    { code: 'en', label: 'English' },
    { code: 'fr', label: 'Français' },
    { code: 'de', label: 'Deutsch' },
    { code: 'es', label: 'Español' },
    { code: 'it', label: 'Italiano' },
    { code: 'pl', label: 'Polski' },
    { code: 'pt', label: 'Português' },
];

export const useLanguageState = () => {
    const [currentLang, setCurrentLang] = useState<string>('default');
    const { t } = useTranslation();

    const applyLanguage = (lang: string) => {
        if (lang === 'default') {
            try {
                window.localStorage.removeItem('i18nextLng');
            } catch {
                /* localStorage may be unavailable */
            }
            const normalize = (code: string) => code.split('-')[0];
            const browserLang = navigator?.language ?? navigator?.languages?.[0] ?? '';
            const detected = browserLang ? normalize(browserLang) : '';
            const target = SUPPORTED_LANGUAGES.some((lang) => lang.code === detected) ? detected : 'en';
            if (target !== i18n.language) {
                i18n.changeLanguage(target);
            }
            setCurrentLang('default');
        } else {
            i18n.changeLanguage(lang);
            setCurrentLang(lang);
        }
    };

    useEffect(() => {
        const loadLanguage = async () => {
            try {
                const savedLang = await invoke<string>('get_current_language');
                applyLanguage(savedLang || 'default');
            } catch (error) {
                logError('Failed to load language', error);
                toast.error(t('Failed to load language'));
            }
        };
        void loadLanguage();
    }, []);

    const setLanguage = async (lang: string) => {
        try {
            await invoke('set_current_language', { lang });
            applyLanguage(lang);
        } catch (error) {
            logError('Failed to save language', error);
            toast.error(t('Failed to save language'));
        }
    };

    return {
        currentLang,
        setLanguage,
    };
};
