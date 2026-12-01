import { disable, enable, isEnabled } from '@tauri-apps/plugin-autostart';
import { useEffect, useState } from 'react';
import { toast } from 'react-toastify';
import { useTranslation } from '@/i18n';
import { logError, logWarn } from '@/components/lib/log';

export const useStartOnBootState = () => {
    const [isAutostartEnabled, setIsAutostartEnabled] = useState(false);
    const { t } = useTranslation();

    const loadAutostartStatus = async () => {
        try {
            const enabled = await isEnabled();
            setIsAutostartEnabled(enabled);
        } catch (error) {
            logWarn('Failed to load autostart status', error);
        }
    };

    useEffect(() => {
        void loadAutostartStatus();
    }, []);

    const setStartOnBoot = async (checked: boolean) => {
        try {
            if (checked) {
                await enable();
            } else {
                await disable();
            }
            setIsAutostartEnabled(checked);
        } catch (error) {
            toast.error(t('Failed to set "Start on boot"'));
            logError('Failed to set start on boot', error);
        }
    };

    return {
        startOnBoot: isAutostartEnabled,
        setStartOnBoot: setStartOnBoot,
    };
};
