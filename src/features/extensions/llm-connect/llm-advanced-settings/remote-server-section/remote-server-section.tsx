import { useTranslation } from '@/i18n';
import { Typography } from '@/components/typography';
import { SettingsUI } from '@/components/settings-ui';
import { Input } from '@/components/input';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/select';
import { Cloud, Eye, EyeOff, AlertTriangle, AlertCircle, Info } from 'lucide-react';
import { ConnectionStatus } from '../../hooks/use-llm-connect';
import { DEFAULT_REMOTE_URL_PLACEHOLDER, SERVER_DEFAULT_EFFORT } from '../../llm-connect.constants';
import { isInsecureRemoteUrl, isLocalOrPrivateUrl } from '../../llm-connect.helpers';
import { ConnectionButton } from '../connection-button/connection-button';

interface RemoteServerSectionProps {
    localRemoteUrl: string;
    onRemoteUrlChange: (value: string) => void;
    onRemoteUrlBlur: () => void;
    isTesting: boolean;
    remoteConnectionStatus: ConnectionStatus;
    onTestRemote: () => void;
    remoteModelCount: number | null;
    remoteError: string | null;
    apiKeyValue: string;
    isSavedApiKey: boolean;
    onApiKeyChange: (value: string) => void;
    onApiKeyBlur: () => void;
    showApiKey: boolean;
    onToggleShowApiKey: () => void;
    reasoningEffort: string;
    onReasoningEffortChange: (effort: string) => void;
}

export const RemoteServerSection = ({
    localRemoteUrl,
    onRemoteUrlChange,
    onRemoteUrlBlur,
    isTesting,
    remoteConnectionStatus,
    onTestRemote,
    remoteModelCount,
    remoteError,
    apiKeyValue,
    isSavedApiKey,
    onApiKeyChange,
    onApiKeyBlur,
    showApiKey,
    onToggleShowApiKey,
    reasoningEffort,
    onReasoningEffortChange,
}: RemoteServerSectionProps) => {
    const { t } = useTranslation();

    const connectedLabel =
        remoteModelCount === null ? undefined : t('Connected, {{count}} models', { count: remoteModelCount });
    const showPrivacyWarning = localRemoteUrl.length > 0 && !isLocalOrPrivateUrl(localRemoteUrl);

    return (
        <SettingsUI.Section title={t('OpenAI-compatible')} icon={Cloud}>
            <SettingsUI.Item className="flex-wrap gap-y-3">
                <SettingsUI.Description className="flex-1">
                    <Typography.Title>{t('Server URL')}</Typography.Title>
                </SettingsUI.Description>
                <div className="flex items-center gap-3">
                    <Input
                        value={localRemoteUrl}
                        onChange={(e) => onRemoteUrlChange(e.target.value)}
                        onBlur={onRemoteUrlBlur}
                        className="w-70"
                        placeholder={DEFAULT_REMOTE_URL_PLACEHOLDER}
                    />
                    <ConnectionButton
                        isTesting={isTesting}
                        status={remoteConnectionStatus}
                        onClick={onTestRemote}
                        disabled={localRemoteUrl.length === 0}
                        connectedLabel={connectedLabel}
                    />
                </div>
            </SettingsUI.Item>
            <SettingsUI.Separator />
            <SettingsUI.Item>
                <SettingsUI.Description>
                    <Typography.Title>{t('API Key')}</Typography.Title>
                    <Typography.Paragraph>
                        {t("Leave empty if your server doesn't require authentication.")}
                    </Typography.Paragraph>
                </SettingsUI.Description>
                <div className="w-70 flex flex-col gap-1">
                    <div className="relative w-full">
                        <Input
                            type={showApiKey ? 'text' : 'password'}
                            value={apiKeyValue}
                            onChange={(e) => onApiKeyChange(e.target.value)}
                            onBlur={onApiKeyBlur}
                            placeholder="sk-..."
                            className="w-full pr-10"
                        />
                        <button
                            type="button"
                            onClick={onToggleShowApiKey}
                            className="absolute right-3 top-1/2 -translate-y-1/2 text-muted-foreground hover:text-foreground transition-colors cursor-pointer"
                        >
                            {showApiKey ? <EyeOff className="w-4 h-4" /> : <Eye className="w-4 h-4" />}
                        </button>
                    </div>
                    {isSavedApiKey && (
                        <Typography.Paragraph className="text-xs text-muted-foreground">
                            {t('Saved key, hidden for security. Type a new one to replace it.')}
                        </Typography.Paragraph>
                    )}
                </div>
            </SettingsUI.Item>
            <SettingsUI.Separator />
            <SettingsUI.Item>
                <SettingsUI.Description>
                    <Typography.Title>{t('Reasoning')}</Typography.Title>
                    <Typography.Paragraph>
                        {t('How long the model thinks before it answers. None is the fastest.')}
                    </Typography.Paragraph>
                </SettingsUI.Description>
                <Select
                    value={reasoningEffort === '' ? SERVER_DEFAULT_EFFORT : reasoningEffort}
                    onValueChange={(value) => onReasoningEffortChange(value === SERVER_DEFAULT_EFFORT ? '' : value)}
                >
                    <SelectTrigger className="w-70">
                        <SelectValue />
                    </SelectTrigger>
                    <SelectContent>
                        <SelectItem value={SERVER_DEFAULT_EFFORT}>{t('Default')}</SelectItem>
                        <SelectItem value="none">{t('None')}</SelectItem>
                        <SelectItem value="minimal">{t('Minimal')}</SelectItem>
                        <SelectItem value="low">{t('Low')}</SelectItem>
                        <SelectItem value="medium">{t('Medium')}</SelectItem>
                        <SelectItem value="high">{t('High')}</SelectItem>
                    </SelectContent>
                </Select>
            </SettingsUI.Item>

            {(remoteError !== null || showPrivacyWarning) && (
                <div className="px-4 pb-3 flex flex-col gap-1">
                    {remoteError !== null && (
                        <>
                            <div className="flex items-center gap-1.5 text-xs text-destructive">
                                <AlertCircle className="w-3 h-3 shrink-0" />
                                {remoteError}
                            </div>
                            <div className="flex items-center gap-1.5 text-xs text-highlight-400">
                                <Info className="w-3 h-3 shrink-0" />
                                {t(
                                    'Some servers do not share their model list. Type the model name in the Model field above, your server can still be used.'
                                )}
                            </div>
                        </>
                    )}
                    {showPrivacyWarning && (
                        <div className="flex items-center gap-1.5 text-xs text-warning">
                            <AlertTriangle className="w-3 h-3 shrink-0" />
                            {t(
                                'Your transcriptions are sent to a third-party server and are not protected by local privacy.'
                            )}
                        </div>
                    )}
                    {isInsecureRemoteUrl(localRemoteUrl) && (
                        <div className="flex items-center gap-1.5 text-xs text-warning">
                            <AlertTriangle className="w-3 h-3 shrink-0" />
                            {t('This connection is not encrypted. Your data could be intercepted.')}
                        </div>
                    )}
                </div>
            )}
        </SettingsUI.Section>
    );
};
