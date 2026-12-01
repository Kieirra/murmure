import { SettingsUI } from '@/components/settings-ui';
import { Typography } from '@/components/typography';
import { Button } from '@/components/button';
import { Terminal, TriangleAlert, FolderOpen } from 'lucide-react';
import { Select, SelectContent, SelectItem, SelectSeparator, SelectTrigger, SelectValue } from '@/components/select';
import { useTranslation } from '@/i18n';
import { useLogLevelState } from './hooks/use-log-level-state';
import { appLogDir } from '@tauri-apps/api/path';
import { revealItemInDir } from '@tauri-apps/plugin-opener';
import { toast } from 'react-toastify';
import { logError } from '@/components/lib/log';

const LOG_LEVELS = [
    { value: 'off', label: 'Off' },
    { value: 'error', label: 'Error' },
    { value: 'warn', label: 'Warning' },
    { value: 'info', label: 'Info' },
    { value: 'debug', label: 'Debug' },
    { value: 'trace', label: 'Trace' },
];

const [OFF_LEVEL, ...VERBOSITY_LEVELS] = LOG_LEVELS;

export const LogLevelSettings = () => {
    const { t } = useTranslation();
    const { logLevel, setLogLevel } = useLogLevelState();

    const isSensitiveLevel = logLevel === 'trace';
    const isLoggingDisabled = logLevel === OFF_LEVEL.value;

    const handleOpenLogFolder = async () => {
        try {
            const logDir = await appLogDir();
            await revealItemInDir(logDir);
        } catch (error) {
            logError('Failed to open log folder', error);
            toast.error(t('Failed to open log folder'));
        }
    };

    return (
        <SettingsUI.Item>
            <SettingsUI.Description>
                <Typography.Title className="flex items-center gap-2">
                    <Terminal className="w-4 h-4 text-muted-foreground" />
                    {t('Log Level')}
                </Typography.Title>
                <Typography.Paragraph>{t('Set the verbosity of application logs.')}</Typography.Paragraph>
                {isSensitiveLevel && (
                    <div className="flex items-center gap-2 mt-2">
                        <TriangleAlert className="h-3.5 w-3.5 shrink-0 text-yellow-400" />
                        <span className="text-xs text-yellow-400">
                            {t(
                                'Warning: the Trace level writes your transcriptions, the clipboard and your dictionary in the logs.'
                            )}
                        </span>
                    </div>
                )}
                {isLoggingDisabled && (
                    <p className="text-xs text-muted-foreground mt-2">
                        {t('No logs are written. Set a level again before reporting a bug.')}
                    </p>
                )}
            </SettingsUI.Description>
            <div className="flex items-center gap-2">
                <Select value={logLevel} onValueChange={setLogLevel}>
                    <SelectTrigger className="w-[180px]" data-testid="log-level-select">
                        <SelectValue />
                    </SelectTrigger>
                    <SelectContent>
                        <SelectItem value={OFF_LEVEL.value}>{t(OFF_LEVEL.label)}</SelectItem>
                        <SelectSeparator />
                        {VERBOSITY_LEVELS.map((level) => (
                            <SelectItem key={level.value} value={level.value}>
                                {t(level.label)}
                            </SelectItem>
                        ))}
                    </SelectContent>
                </Select>
                <Button
                    variant="subtle"
                    size="icon"
                    onClick={handleOpenLogFolder}
                    title={t('View logs')}
                    data-testid="open-log-folder-button"
                >
                    <FolderOpen className="w-4 h-4" />
                </Button>
            </div>
        </SettingsUI.Item>
    );
};
