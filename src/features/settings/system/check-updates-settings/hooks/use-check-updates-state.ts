import { invoke } from '@tauri-apps/api/core';
import { useEffect, useState } from 'react';
import { toast } from 'react-toastify';
import { useTranslation } from '@/i18n';
import { AppSettings } from '@/features/settings/settings.types';
import { logError, logWarn } from '@/components/lib/log';

export const useCheckUpdatesState = () => {
    const [checkUpdatesOnLaunch, setCheckUpdatesOnLaunch] = useState(true);
    const { t } = useTranslation();

    const loadCheckUpdatesState = async () => {
        try {
            const settings = await invoke<AppSettings>('get_all_settings');
            setCheckUpdatesOnLaunch(settings.check_updates_on_launch);
        } catch (error) {
            logWarn('Failed to load update check setting', error);
        }
    };

    useEffect(() => {
        void loadCheckUpdatesState();
    }, []);

    const handleSetCheckUpdatesOnLaunch = async (enabled: boolean) => {
        try {
            setCheckUpdatesOnLaunch(enabled);
            await invoke('set_check_updates_on_launch', { enabled });
        } catch (error) {
            logError('Failed to save update check setting', error);
            toast.error(t('Failed to save update check setting'));
            setCheckUpdatesOnLaunch(!enabled);
        }
    };

    return {
        checkUpdatesOnLaunch,
        setCheckUpdatesOnLaunch: handleSetCheckUpdatesOnLaunch,
    };
};
