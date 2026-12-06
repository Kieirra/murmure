import { SettingsUI } from '@/components/settings-ui';
import { Typography } from '@/components/typography';
import { Mic } from 'lucide-react';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/select';
import { useTranslation } from '@/i18n';
import { useIsWayland } from '@/components/hooks/use-linux-session-type';
import {
    RecordMode,
    useRecordModeState,
} from '@/features/settings/system/record-mode-settings/hooks/use-record-mode-state.ts';

const SUPPORTED_RECORD_MODE: { key: RecordMode; label: string }[] = [
    { key: 'hold_or_toggle', label: 'Hybrid (hold or press)' },
    { key: 'push_to_talk', label: 'Push to talk' },
    { key: 'toggle_to_talk', label: 'Toggle to talk' },
];

export const RecordModeSettings = () => {
    const { t } = useTranslation();
    const { recordMode, setRecordMode } = useRecordModeState();
    const isWayland = useIsWayland();

    return (
        <SettingsUI.Item>
            <SettingsUI.Description>
                <Typography.Title className="flex items-center gap-2">
                    <Mic className="w-4 h-4 text-muted-foreground" />
                    {t('Record mode')}
                </Typography.Title>
                <Typography.Paragraph>{t('Choose how recording is triggered.')}</Typography.Paragraph>
                <ul className="list-disc pl-6 text-xs text-muted-foreground -mt-2">
                    <li>
                        {t('Hybrid: hold for a quick dictation, or press briefly to keep recording hands-free.')}
                    </li>
                    <li>{t('Hold: hold the shortcut while you speak, release to stop.')}</li>
                    <li>{t('Toggle: press once to start, press again to stop.')}</li>
                </ul>
            </SettingsUI.Description>
            <Select value={recordMode} onValueChange={setRecordMode}>
                <SelectTrigger className="w-[260px]" data-testid="record-mode-select">
                    <SelectValue />
                </SelectTrigger>
                <SelectContent>
                    {SUPPORTED_RECORD_MODE.map((mode) => {
                        const isUnsupportedOnWayland =
                            isWayland && (mode.key === 'push_to_talk' || mode.key === 'hold_or_toggle');
                        return (
                            <SelectItem key={mode.key} value={mode.key} disabled={isUnsupportedOnWayland}>
                                {t(mode.label)}
                                {isUnsupportedOnWayland && (
                                    <span className="ml-2 text-xs text-muted-foreground">
                                        {t('Not supported on Wayland')}
                                    </span>
                                )}
                            </SelectItem>
                        );
                    })}
                </SelectContent>
            </Select>
        </SettingsUI.Item>
    );
};
