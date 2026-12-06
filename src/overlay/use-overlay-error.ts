import { listen } from '@tauri-apps/api/event';
import { useEffect, useState } from 'react';
import { i18n } from '@/i18n';

const DISMISS_MS = 4000;

export const useOverlayError = () => {
    const [error, setError] = useState<string | null>(null);

    useEffect(() => {
        const unlistenLlmError = listen<string>('llm-error', (event) => {
            setError(event.payload);
        });
        const unlistenRecordingError = listen<string>('recording-error', () => {
            setError(i18n.t('Mic error'));
        });
        const unlistenChunkError = listen<string>('transcription-chunk-error', () => {
            setError(i18n.t('Transcription partial'));
        });
        const unlistenLimitReached = listen<string>('recording-limit-reached', () => {
            setError(i18n.t('Recording limited to 20 min'));
        });
        const unlistenCommandNotConfigured = listen('command-not-configured', () => {
            setError(i18n.t('Command has no model'));
        });
        const unlistenCommandDisabled = listen('command-disabled', () => {
            setError(i18n.t('Command Mode is off'));
        });
        const unlistenLlmConnectDisabled = listen('llm-connect-disabled', () => {
            setError(i18n.t('Prompt Mode is off'));
        });
        const unlistenMicSilent = listen('mic-silent', () => {
            setError(i18n.t('Mic muted or blocked'));
        });
        const unlistenPasteBlockedElevated = listen('paste-blocked-elevated', () => {
            setError(i18n.t('Admin app, press Ctrl+V'));
        });
        return () => {
            unlistenLlmError.then((u) => u());
            unlistenRecordingError.then((u) => u());
            unlistenChunkError.then((u) => u());
            unlistenLimitReached.then((u) => u());
            unlistenCommandNotConfigured.then((u) => u());
            unlistenCommandDisabled.then((u) => u());
            unlistenLlmConnectDisabled.then((u) => u());
            unlistenMicSilent.then((u) => u());
            unlistenPasteBlockedElevated.then((u) => u());
        };
    }, []);

    useEffect(() => {
        if (error == null) return;
        const timer = setTimeout(() => setError(null), DISMISS_MS);
        return () => clearTimeout(timer);
    }, [error]);

    return error;
};
