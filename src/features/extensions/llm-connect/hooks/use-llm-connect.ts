import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { useState, useEffect, useRef } from 'react';
import { logError, logWarn } from '@/components/lib/log';

export type LLMProvider = 'local' | 'remote';

export interface LLMMode {
    name: string;
    prompt: string;
    model: string;
    provider: LLMProvider;
    wake_word: string;
}

export interface LLMCommandSettings {
    provider: LLMProvider;
    model: string;
    enabled: boolean;
}

const DEFAULT_COMMAND_SETTINGS: LLMCommandSettings = { provider: 'local', model: '', enabled: false };

export interface LLMConnectSettings {
    url: string;
    model: string;
    prompt: string;
    modes: LLMMode[];
    active_mode_index: number;
    onboarding_completed: boolean;
    remote_url: string;
    remote_privacy_acknowledged: boolean;
    remote_reasoning_effort: string;
    enabled: boolean;
    command: LLMCommandSettings;
}

export interface OllamaModel {
    name: string;
}

export type ConnectionStatus = 'disconnected' | 'connected' | 'testing' | 'error';

export const useLLMConnect = () => {
    const [settings, setSettings] = useState<LLMConnectSettings>({
        url: 'http://localhost:11434/api',
        model: '',
        prompt: '',
        modes: [],
        active_mode_index: 0,
        onboarding_completed: false,
        remote_url: '',
        remote_privacy_acknowledged: false,
        remote_reasoning_effort: '',
        enabled: false,
        command: DEFAULT_COMMAND_SETTINGS,
    });
    const [models, setModels] = useState<OllamaModel[]>([]);
    const [connectionStatus, setConnectionStatus] = useState<ConnectionStatus>('disconnected');
    const [remoteModels, setRemoteModels] = useState<OllamaModel[]>([]);
    const [remoteConnectionStatus, setRemoteConnectionStatus] = useState<ConnectionStatus>('disconnected');
    const [isLoading, setIsLoading] = useState(false);
    const [isSettingsLoaded, setIsSettingsLoaded] = useState(false);

    useEffect(() => {
        void loadSettings();
    }, []);

    useEffect(() => {
        let unlistenSettings: (() => void) | null = null;

        listen<LLMConnectSettings>('llm-settings-updated', (event) => {
            setSettings(event.payload);
        }).then((fn) => {
            unlistenSettings = fn;
        });

        return () => {
            unlistenSettings?.();
        };
    }, []);

    const loadSettings = async () => {
        try {
            const loadedSettings = await invoke<LLMConnectSettings>('get_llm_connect_settings');
            setSettings(loadedSettings);
            setIsSettingsLoaded(true);

            const localPromise = loadedSettings.url
                ? (async () => {
                      const connected = await testConnection(loadedSettings.url);
                      if (connected) await fetchModels(loadedSettings.url);
                  })().catch(() => {})
                : Promise.resolve();

            const remotePromise = loadedSettings.remote_url
                ? (async () => {
                      await testRemoteConnection(loadedSettings.remote_url);
                      await fetchRemoteModels(loadedSettings.remote_url);
                  })().catch(() => {})
                : Promise.resolve();

            await Promise.all([localPromise, remotePromise]);
        } catch (error) {
            logWarn('Failed to load LLM Connect settings', error);
            setIsSettingsLoaded(true);
        }
    };

    const settingsRef = useRef(settings);
    settingsRef.current = settings;

    const saveSettings = async (newSettings: LLMConnectSettings) => {
        try {
            await invoke('set_llm_connect_settings', { settings: newSettings });
            settingsRef.current = newSettings;
            setSettings(newSettings);
        } catch (error) {
            logError('Failed to save LLM Connect settings', error);
            throw error;
        }
    };

    const testConnection = async (url?: string) => {
        const testUrl = url || settingsRef.current.url;
        setConnectionStatus('testing');

        try {
            const result = await invoke<boolean>('test_llm_connection', {
                url: testUrl,
            });
            setConnectionStatus(result ? 'connected' : 'error');
            return result;
        } catch (error) {
            logError('Connection test failed', error);
            setConnectionStatus('error');
            return false;
        }
    };

    const testRemoteConnection = async (url?: string): Promise<number> => {
        const testUrl = url || settingsRef.current.remote_url;
        setRemoteConnectionStatus('testing');

        try {
            const modelCount = await invoke<number>('test_remote_connection', { url: testUrl });
            setRemoteConnectionStatus('connected');
            return modelCount;
        } catch (error) {
            logError('Remote connection test failed', error);
            setRemoteConnectionStatus('error');
            setRemoteModels([]);
            throw error;
        }
    };

    const fetchRemoteModels = async (url?: string): Promise<OllamaModel[]> => {
        const fetchUrl = url || settingsRef.current.remote_url;
        setIsLoading(true);

        try {
            const fetchedModels = await invoke<OllamaModel[]>('fetch_remote_models', { url: fetchUrl });
            setRemoteModels(fetchedModels);
            setRemoteConnectionStatus('connected');
            return fetchedModels;
        } catch (error) {
            logError('Failed to fetch remote models', error);
            setRemoteConnectionStatus('error');
            setRemoteModels([]);
            throw error;
        } finally {
            setIsLoading(false);
        }
    };

    const storeRemoteApiKey = async (apiKey: string) => {
        try {
            await invoke('store_remote_api_key', { apiKey });
        } catch (error) {
            logError('Failed to store remote API key', error);
            throw error;
        }
    };

    const fetchModels = async (url?: string) => {
        const fetchUrl = url || settingsRef.current.url;
        setIsLoading(true);

        try {
            const fetchedModels = await invoke<OllamaModel[]>('fetch_ollama_models', { url: fetchUrl });
            setModels(fetchedModels);
            setConnectionStatus('connected');
            return fetchedModels;
        } catch (error) {
            logError('Failed to fetch models', error);
            setConnectionStatus('error');
            setModels([]);
            throw error;
        } finally {
            setIsLoading(false);
        }
    };

    const pullModel = async (model: string) => {
        try {
            await invoke('pull_ollama_model', {
                url: settingsRef.current.url,
                model,
            });
        } catch (error) {
            logError('Failed to pull model', error);
            throw error;
        }
    };

    const updateSettings = async (updates: Partial<LLMConnectSettings>) => {
        const newSettings = { ...settingsRef.current, ...updates };
        await saveSettings(newSettings);
    };

    const getLatestSettings = () => settingsRef.current;

    const completeOnboarding = async () => {
        await updateSettings({ onboarding_completed: true });
    };

    return {
        settings,
        models,
        connectionStatus,
        remoteModels,
        remoteConnectionStatus,
        isLoading,
        isSettingsLoaded,
        loadSettings,
        saveSettings,
        updateSettings,
        getLatestSettings,
        testConnection,
        testRemoteConnection,
        fetchModels,
        fetchRemoteModels,
        storeRemoteApiKey,
        pullModel,
        completeOnboarding,
    };
};
