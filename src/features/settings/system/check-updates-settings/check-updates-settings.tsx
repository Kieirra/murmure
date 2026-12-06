import { SettingsUI } from '@/components/settings-ui';
import { Typography } from '@/components/typography';
import { RefreshCcw } from 'lucide-react';
import { Switch } from '@/components/switch';
import { useCheckUpdatesState } from './hooks/use-check-updates-state';
import { useTranslation } from '@/i18n';

export const CheckUpdatesSettings = () => {
    const { checkUpdatesOnLaunch, setCheckUpdatesOnLaunch } = useCheckUpdatesState();
    const { t } = useTranslation();

    return (
        <SettingsUI.Item>
            <SettingsUI.Description>
                <Typography.Title className="flex items-center gap-2">
                    <RefreshCcw className="w-4 h-4 text-muted-foreground" />
                    {t('Check for updates on launch')}
                </Typography.Title>
                <Typography.Paragraph>
                    {t(
                        'When it launches, Murmure checks GitHub for a new version. You can still check manually from the sidebar.'
                    )}
                </Typography.Paragraph>
            </SettingsUI.Description>
            <Switch checked={checkUpdatesOnLaunch} onCheckedChange={setCheckUpdatesOnLaunch} />
        </SettingsUI.Item>
    );
};
