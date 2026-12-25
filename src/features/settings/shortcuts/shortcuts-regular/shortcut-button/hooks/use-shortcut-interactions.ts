import { useState, useRef, useEffect } from 'react';
import { isWindows } from '@/utils/os';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { sortBindingKeys, findConflict, ExistingShortcut } from './use-shortcut-interactions.helpers';

interface ShortcutCaptureUpdate {
    keys: string;
}

const KEY_MAP: Record<string, string> = {
    Meta: 'win',
    Control: 'ctrl',
    Alt: 'alt',
    Shift: 'shift',
    ' ': 'space',
    Enter: 'enter',
    Escape: 'escape',
    Tab: 'tab',
    Backspace: 'backspace',
    Delete: 'delete',
    Insert: 'insert',
    Home: 'home',
    End: 'end',
    PageUp: 'pageup',
    PageDown: 'pagedown',
    ArrowUp: 'arrowup',
    ArrowDown: 'arrowdown',
    ArrowLeft: 'arrowleft',
    ArrowRight: 'arrowright',
    Pause: 'pause',
    ScrollLock: 'scrolllock',
};

const WINDOWS_MODIFIER_CODES: Record<string, string> = {
    ControlLeft: 'lctrl',
    ControlRight: 'rctrl',
    AltLeft: 'lalt',
    AltRight: 'ralt',
    ShiftLeft: 'lshift',
    ShiftRight: 'rshift',
};

const NUMPAD_CODE_MAP: Record<string, string> = {
    Numpad0: 'kp0',
    Numpad1: 'kp1',
    Numpad2: 'kp2',
    Numpad3: 'kp3',
    Numpad4: 'kp4',
    Numpad5: 'kp5',
    Numpad6: 'kp6',
    Numpad7: 'kp7',
    Numpad8: 'kp8',
    Numpad9: 'kp9',
    NumpadAdd: 'kpplus',
    NumpadSubtract: 'kpminus',
    NumpadMultiply: 'kpmultiply',
    NumpadDivide: 'kpdivide',
};

const SPECIAL_KEY_CODE_MAP: Record<string, string> = {
    Backquote: 'backquote',
    IntlBackslash: 'intlbackslash',
    Minus: 'minus',
    Equal: 'equal',
    BracketLeft: 'bracketleft',
    BracketRight: 'bracketright',
    Semicolon: 'semicolon',
    Quote: 'quote',
    Comma: 'comma',
    Period: 'period',
    Slash: 'slash',
    Backslash: 'backslash',
};

const MOUSE_BUTTON_MAP: Record<number, string> = {
    // 0: 'mousebutton1', // Left click — disabled: blocks dialog interaction
    1: 'mousebutton3', // Middle click
    2: 'mousebutton2', // Right click
    3: 'mousebutton4', // Back (XButton1)
    4: 'mousebutton5', // Forward (XButton2)
};

export const useShortcutInteractions = (
    shortcut: string,
    saveShortcut: (shortcut: string) => void,
    resetShortcut: (existingShortcuts?: ExistingShortcut[]) => void,
    existingShortcuts: ExistingShortcut[] = []
) => {
    const [isRecording, setIsRecording] = useState(false);
    const [binding, setBinding] = useState(shortcut);
    const [conflict, setConflict] = useState<string | null>(null);
    const currentBindingRef = useRef('');
    const pressedKeysRef = useRef<Set<string>>(new Set());
    const nativeCaptureRef = useRef<boolean | null>(null);
    const existingShortcutsRef = useRef(existingShortcuts);
    existingShortcutsRef.current = existingShortcuts;

    const normalizeKey = (key: string, code: string): string => {
        if (isWindows && WINDOWS_MODIFIER_CODES[code] != null) return WINDOWS_MODIFIER_CODES[code];
        if (KEY_MAP[key]) return KEY_MAP[key];
        // Numpad: use e.code to distinguish from row digits
        const numpadKey = NUMPAD_CODE_MAP[code];
        if (numpadKey != null) return numpadKey;
        // Special keys: use e.code for physical position (layout-independent)
        const specialKey = SPECIAL_KEY_CODE_MAP[code];
        if (specialKey != null) return specialKey;
        // Digit row: use e.code for layout independence (AZERTY sends é, ", etc. instead of digits)
        if (code.startsWith('Digit')) return code.charAt(5);
        if (key.length === 1) return key.toLowerCase();
        if (key.startsWith('F') && key.length <= 3) return key.toLowerCase();
        return key.toLowerCase();
    };

    const updateBinding = () => {
        const sorted = sortBindingKeys(Array.from(pressedKeysRef.current));
        const newBinding = sorted.join('+');
        currentBindingRef.current = newBinding;
        setBinding(newBinding || '');
        setConflict(findConflict(newBinding, existingShortcutsRef.current));
    };

    const onKeyDown = (e: KeyboardEvent) => {
        e.preventDefault();
        e.stopPropagation();

        if (e.key === 'Enter') {
            if (findConflict(currentBindingRef.current, existingShortcutsRef.current)) {
                return;
            }
            if (currentBindingRef.current) {
                saveShortcut(currentBindingRef.current);
            }
            pressedKeysRef.current.clear();
            setIsRecording(false);
            return;
        }

        if (e.key === 'Escape') {
            pressedKeysRef.current.clear();
            currentBindingRef.current = '';
            setBinding(shortcut);
            setConflict(null);
            setIsRecording(false);
            return;
        }

        if (nativeCaptureRef.current !== false) return;

        const normalizedKey = normalizeKey(e.key, e.code);
        if (
            normalizedKey &&
            normalizedKey !== 'enter' &&
            normalizedKey !== 'escape' &&
            !pressedKeysRef.current.has(normalizedKey)
        ) {
            pressedKeysRef.current.add(normalizedKey);
            updateBinding();
        }
    };

    const onKeyUp = (e: KeyboardEvent) => {
        e.preventDefault();
        e.stopPropagation();
    };

    const onMouseDown = (e: MouseEvent) => {
        const buttonName = MOUSE_BUTTON_MAP[e.button];
        if (!buttonName) return;

        if (nativeCaptureRef.current !== false) {
            e.preventDefault();
            return;
        }

        e.preventDefault();
        e.stopPropagation();

        if (!pressedKeysRef.current.has(buttonName)) {
            pressedKeysRef.current.add(buttonName);
            updateBinding();
        }
    };

    const onMouseUp = (e: MouseEvent) => {
        if (MOUSE_BUTTON_MAP[e.button]) {
            if (nativeCaptureRef.current !== false) {
                e.preventDefault();
                return;
            }

            e.preventDefault();
            e.stopPropagation();
        }
    };

    const onContextMenu = (e: Event) => {
        e.preventDefault();
        e.stopPropagation();
    };

    useEffect(() => {
        if (!isRecording) return;

        let captureSessionActive = true;
        let unlistenCapture: Promise<() => void> | null = null;
        nativeCaptureRef.current = null;

        invoke('suspend_transcription').catch(() => {});
        void invoke<boolean>('start_shortcut_capture')
            .catch(() => false)
            .then((nativeCapture) => {
                if (!captureSessionActive) return;

                nativeCaptureRef.current = nativeCapture;
                if (!nativeCapture) return;

                unlistenCapture = listen<ShortcutCaptureUpdate>('shortcut-capture-update', (event) => {
                    const sorted = sortBindingKeys(event.payload.keys.split('+'));
                    const newBinding = sorted.join('+');
                    currentBindingRef.current = newBinding;
                    setBinding(newBinding);
                    setConflict(findConflict(newBinding, existingShortcutsRef.current));
                });
            });

        window.addEventListener('keydown', onKeyDown, { capture: true });
        window.addEventListener('keyup', onKeyUp, { capture: true });
        window.addEventListener('mousedown', onMouseDown, { capture: true });
        window.addEventListener('mouseup', onMouseUp, { capture: true });
        window.addEventListener('contextmenu', onContextMenu, {
            capture: true,
        });

        return () => {
            captureSessionActive = false;
            nativeCaptureRef.current = null;
            if (unlistenCapture != null) {
                unlistenCapture.then((unlisten) => unlisten()).catch(() => {});
            }
            window.removeEventListener('keydown', onKeyDown, { capture: true });
            window.removeEventListener('keyup', onKeyUp, { capture: true });
            window.removeEventListener('mousedown', onMouseDown, {
                capture: true,
            });
            window.removeEventListener('mouseup', onMouseUp, { capture: true });
            window.removeEventListener('contextmenu', onContextMenu, {
                capture: true,
            });
            invoke('stop_shortcut_capture').catch(() => {});
            invoke('resume_transcription').catch(() => {});
        };
    }, [isRecording]);

    return {
        binding,
        isRecording,
        conflict,
        resetRecording: () => {
            resetShortcut(existingShortcuts);
            setIsRecording(false);
        },
        startRecording: (open: boolean) => {
            setIsRecording(open);
            if (open) {
                setBinding('');
                currentBindingRef.current = '';
                pressedKeysRef.current.clear();
                setConflict(null);
            }
        },
    };
};
