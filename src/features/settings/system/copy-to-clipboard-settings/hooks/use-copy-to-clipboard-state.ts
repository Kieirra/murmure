import { invoke } from '@tauri-apps/api/core';
import { useState, useEffect } from 'react';
import { toast } from 'react-toastify';
import { useTranslation } from '@/i18n';
import { AppSettings } from '@/features/settings/settings.types';
import { logError, logWarn } from '@/components/lib/log';

export const useCopyToClipboardState = () => {
    const [copyToClipboard, setCopyToClipboard] = useState<boolean>(false);
    const { t } = useTranslation();

    const loadClipboardState = async () => {
        try {
            const settings = await invoke<AppSettings>('get_all_settings');
            setCopyToClipboard(settings.copy_to_clipboard);
        } catch (error) {
            logWarn('Failed to load copy to clipboard state', error);
        }
    };

    useEffect(() => {
        void loadClipboardState();
    }, []);

    const handleSetCopyToClipboard = async (enabled: boolean) => {
        try {
            setCopyToClipboard(enabled);
            await invoke('set_copy_to_clipboard', { enabled });
        } catch (error) {
            logError('Failed to set copy to clipboard', error);
            toast.error(t('Failed to save clipboard setting'));
            // Revert the state on error
            setCopyToClipboard(!enabled);
        }
    };

    return {
        copyToClipboard,
        setCopyToClipboard: handleSetCopyToClipboard,
    };
};
