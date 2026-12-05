import { SettingsUI } from '@/components/settings-ui';
import { Typography } from '@/components/typography';
import { SunMoon } from 'lucide-react';
import { Select, SelectContent, SelectItem, SelectSeparator, SelectTrigger, SelectValue } from '@/components/select';
import { useTranslation } from '@/i18n';
import { useThemeState } from './hooks/use-theme-state';

export const ThemeSettings = () => {
    const { t } = useTranslation();
    const { theme, systemTheme, saveTheme } = useThemeState();

    return (
        <SettingsUI.Item>
            <SettingsUI.Description>
                <Typography.Title className="flex items-center gap-2">
                    <SunMoon className="w-4 h-4 text-muted-foreground" />
                    {t('Theme')}
                </Typography.Title>
                <Typography.Paragraph>
                    {t('Choose how Murmure looks. The overlay always stays dark.')}
                </Typography.Paragraph>
            </SettingsUI.Description>
            <Select value={theme} onValueChange={saveTheme}>
                <SelectTrigger className="w-[180px]" data-testid="theme-select">
                    <SelectValue />
                </SelectTrigger>
                <SelectContent>
                    <SelectItem value="system">
                        {t('System')}
                        {theme === 'system' && (
                            <span className="text-muted-foreground">
                                {' '}
                                ({systemTheme === 'light' ? t('Light') : t('Dark')})
                            </span>
                        )}
                    </SelectItem>
                    <SelectSeparator />
                    <SelectItem value="dark">{t('Dark')}</SelectItem>
                    <SelectItem value="light">{t('Light')}</SelectItem>
                </SelectContent>
            </Select>
        </SettingsUI.Item>
    );
};
