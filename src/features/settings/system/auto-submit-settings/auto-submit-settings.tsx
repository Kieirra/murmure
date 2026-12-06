import { SettingsUI } from '@/components/settings-ui';
import { Typography } from '@/components/typography';
import { CornerDownLeft } from 'lucide-react';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/select';
import { useTranslation } from '@/i18n';
import { isMac } from '@/utils/os';
import { AutoSubmitKey, useAutoSubmitState } from './hooks/use-auto-submit-state';

interface AutoSubmitOption {
    key: AutoSubmitKey;
    label: string;
}

export const AutoSubmitSettings = () => {
    const { t } = useTranslation();
    const { autoSubmitKey, setAutoSubmitKey } = useAutoSubmitState();

    const autoSubmitOptions: AutoSubmitOption[] = [
        { key: 'off', label: t('Off') },
        { key: 'enter', label: t('Enter') },
        { key: 'ctrl_enter', label: isMac ? t('Cmd+Enter') : t('Ctrl+Enter') },
    ];

    return (
        <SettingsUI.Item>
            <SettingsUI.Description>
                <Typography.Title className="flex items-center gap-2">
                    <CornerDownLeft className="w-4 h-4 text-muted-foreground" />
                    {t('Auto-send after dictation')}
                </Typography.Title>
                <Typography.Paragraph>
                    {t(
                        'Presses a key right after the text is inserted, to send the message in chat apps or search bars.'
                    )}
                </Typography.Paragraph>
            </SettingsUI.Description>
            <Select value={autoSubmitKey} onValueChange={setAutoSubmitKey}>
                <SelectTrigger className="w-[200px]">
                    <SelectValue />
                </SelectTrigger>
                <SelectContent>
                    {autoSubmitOptions.map((option) => (
                        <SelectItem key={option.key} value={option.key}>
                            {option.label}
                        </SelectItem>
                    ))}
                </SelectContent>
            </Select>
        </SettingsUI.Item>
    );
};
