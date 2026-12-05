import { invoke } from '@tauri-apps/api/core';
import { Typography } from '@/components/typography';
import { Button } from '@/components/button';
import { Page } from '@/components/page';
import {
    Dialog,
    DialogClose,
    DialogContent,
    DialogDescription,
    DialogFooter,
    DialogHeader,
    DialogTitle,
    DialogTrigger,
} from '@/components/dialog';
import { toast } from 'react-toastify';
import { formatTime } from './history.helpers';
import { useHistoryState } from './hooks/use-history-state';
import { InfoIcon, Trash2 } from 'lucide-react';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/tooltip';
import { useTranslation } from '@/i18n';
import { HistoryEmptyState } from './history-empty-state/history-empty-state';
import { logError } from '@/components/lib/log';

export const History = () => {
    const { history } = useHistoryState();
    const { t, i18n } = useTranslation();

    const handleClearHistory = async () => {
        try {
            await invoke('clear_history');
            toast.info(t('History cleared'));
        } catch (error) {
            toast.error(t('Failed to clear history'));
            logError('Failed to clear history', error);
        }
    };

    return (
        <div className="space-y-2 w-full">
            <div className="flex items-center justify-between">
                <Typography.Title className="flex items-center gap-2">
                    {t('Recent activity')}{' '}
                    <Tooltip>
                        <TooltipTrigger asChild>
                            <InfoIcon className="size-4 inline-block text-muted-foreground cursor-pointer" />
                        </TooltipTrigger>
                        <TooltipContent>
                            <Typography.Paragraph className="text-foreground text-xs">
                                {t(
                                    'All audio is deleted. No telemetry, no tracking. Even your last five transcriptions stay in memory (RAM), never written to disk.'
                                )}
                            </Typography.Paragraph>
                        </TooltipContent>
                    </Tooltip>
                </Typography.Title>
                <Dialog>
                    <DialogTrigger asChild>
                        <Button
                            variant="subtle"
                            size="icon-sm"
                            aria-label={t('Clear History')}
                            className="size-7 text-muted-foreground"
                        >
                            <Trash2 />
                        </Button>
                    </DialogTrigger>
                    <DialogContent>
                        <DialogHeader>
                            <DialogTitle>{t('Clear History')}</DialogTitle>
                            <DialogDescription>
                                {t(
                                    'Are you sure you want to clear all transcription history? This action cannot be undone.'
                                )}
                            </DialogDescription>
                        </DialogHeader>
                        <DialogFooter>
                            <DialogClose asChild>
                                <Page.SecondaryButton>{t('Cancel')}</Page.SecondaryButton>
                            </DialogClose>
                            <DialogClose asChild>
                                <Button variant="destructive" onClick={handleClearHistory}>
                                    {t('Clear')}
                                </Button>
                            </DialogClose>
                        </DialogFooter>
                    </DialogContent>
                </Dialog>
            </div>
            {history.length === 0 ? (
                <HistoryEmptyState />
            ) : (
                <div className="space-y-2">
                    {history.map((entry) => (
                        <button
                            key={entry.id}
                            className="w-full text-left rounded-md border border-surface-border bg-surface p-3 hover:bg-card cursor-pointer"
                            onClick={async () => {
                                if (!entry.text) return;
                                try {
                                    await navigator.clipboard.writeText(entry.text);
                                    toast.info(t('Copied to clipboard'), {
                                        autoClose: 1500,
                                    });
                                } catch (error) {
                                    logError('Failed to copy a history entry', error);
                                    toast.error(t('Failed to copy'));
                                }
                            }}
                        >
                            <div className="flex items-start justify-between gap-3">
                                <Typography.Paragraph className="text-foreground!">
                                    {entry.text === '' ? (
                                        <span className="italic text-xs text-muted-foreground">
                                            {t('(Empty transcription)')}
                                        </span>
                                    ) : (
                                        entry.text
                                    )}
                                </Typography.Paragraph>
                                <Typography.Paragraph className="text-xs text-right whitespace-nowrap shrink-0 text-foreground!">
                                    {formatTime(entry.timestamp, i18n.language, t('Just now'))}
                                </Typography.Paragraph>
                            </div>
                        </button>
                    ))}
                </div>
            )}
        </div>
    );
};
