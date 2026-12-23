export const isMac = globalThis.window !== undefined && /Mac|iPhone|iPod|iPad/.test(navigator.userAgent);
export const isWindows = globalThis.window !== undefined && /Windows/.test(navigator.userAgent);
