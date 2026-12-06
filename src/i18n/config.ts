import i18n from 'i18next';
import { initReactI18next } from 'react-i18next';
import LanguageDetector from 'i18next-browser-languagedetector';

import fr from './locales/fr.json';
import de from './locales/de.json';
import es from './locales/es.json';
import it from './locales/it.json';
import pt from './locales/pt.json';
import pl from './locales/pl.json';

i18n.use(LanguageDetector)
    .use(initReactI18next)
    .init({
        resources: {
            fr: { translation: fr },
            de: { translation: de },
            es: { translation: es },
            it: { translation: it },
            pt: { translation: pt },
            pl: { translation: pl },
        },
        ns: ['translation'],
        defaultNS: 'translation',
        keySeparator: false,
        nsSeparator: false,
        fallbackLng: false,
        interpolation: {
            escapeValue: false,
        },
        detection: {
            order: ['localStorage', 'navigator'],
            caches: ['localStorage'],
        },
    });

// Initialize language from Tauri settings on startup
if (typeof window !== 'undefined') {
    import('@tauri-apps/api/core')
        .then(({ invoke }) => invoke<string>('get_current_language'))
        .then((lang) => {
            const normalize = (code: string) => code.split('-')[0];
            if (lang === 'default' || lang == null || lang.length === 0) {
                try {
                    window.localStorage.removeItem('i18nextLng');
                } catch {
                    // ignore
                }
                const browserLang = navigator?.language ?? navigator?.languages?.[0] ?? '';
                const detected = browserLang ? normalize(browserLang) : '';
                const target = detected || 'en';
                if (target !== i18n.language) {
                    i18n.changeLanguage(target);
                }
            } else if (lang !== i18n.language) {
                i18n.changeLanguage(lang);
            }
        })
        .catch(() => {
            // If command fails, use default detection
        });
}

export default i18n;
