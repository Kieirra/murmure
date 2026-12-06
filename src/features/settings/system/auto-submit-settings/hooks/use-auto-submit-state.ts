import { invoke } from '@tauri-apps/api/core';
import { useEffect, useState } from 'react';
import { toast } from 'react-toastify';
import { useTranslation } from '@/i18n';
import { AppSettings } from '@/features/settings/settings.types';
import { logError, logWarn } from '@/components/lib/log';

export type AutoSubmitKey = AppSettings['auto_submit_key'];

export const useAutoSubmitState = () => {
    const [autoSubmitKey, setAutoSubmitKey] = useState<AutoSubmitKey>('off');
    const { t } = useTranslation();

    useEffect(() => {
        invoke<AppSettings>('get_all_settings')
            .then((settings) => setAutoSubmitKey(settings.auto_submit_key))
            .catch((error: unknown) => logWarn('Failed to load auto-send setting', error));
    }, []);

    return {
        autoSubmitKey,
        setAutoSubmitKey: (key: AutoSubmitKey) => {
            setAutoSubmitKey(key);
            invoke('set_auto_submit_key', { key }).catch((error: unknown) => {
                logError('Failed to save auto-send setting', error);
                toast.error(t('Failed to save auto-send setting'));
            });
        },
    };
};
