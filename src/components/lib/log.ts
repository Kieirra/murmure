import { error, warn } from '@tauri-apps/plugin-log';

export const logError = (message: string, err: unknown) => {
    void error(`${message}: ${formatError(err)}`);
};

export const logWarn = (message: string, err: unknown) => {
    void warn(`${message}: ${formatError(err)}`);
};

const formatError = (err: unknown) => {
    if (err instanceof Error) {
        return err.message;
    }
    return String(err);
};
