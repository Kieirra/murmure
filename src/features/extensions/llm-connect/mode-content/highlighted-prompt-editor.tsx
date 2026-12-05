import Editor from 'react-simple-code-editor';

interface HighlightedPromptEditorProps {
    value: string;
    onChange: (value: string) => void;
    maxLength?: number;
    placeholder?: string;
    className?: string;
}

const escapeHTML = (text: string): string =>
    text.replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;');

const highlightSyntax = (text: string): string => {
    const regex = /(<\/?[a-zA-Z][a-zA-Z0-9_-]*(?:\s[^>]*)?>)|({{(?:TRANSCRIPT|DICTIONARY)}})/g;
    let html = '';
    let lastIndex = 0;
    let match: RegExpExecArray | null;

    while ((match = regex.exec(text)) !== null) {
        html += escapeHTML(text.slice(lastIndex, match.index));

        const [fullMatch, xmlTag, variable] = match;
        if (xmlTag) {
            html += `<span class="text-highlight-400">${escapeHTML(xmlTag)}</span>`;
        } else if (variable) {
            html += `<span class="text-mode-llm">${escapeHTML(variable)}</span>`;
        }

        lastIndex = match.index + fullMatch.length;
    }

    html += escapeHTML(text.slice(lastIndex));
    return html;
};

export const HighlightedPromptEditor = ({
    value,
    onChange,
    maxLength,
    placeholder,
    className = '',
}: HighlightedPromptEditorProps) => {
    const handleChange = (newValue: string) => {
        if (maxLength !== undefined && newValue.length > maxLength) return;
        onChange(newValue);
    };

    return (
        <div
            className={`${className} overflow-y-auto bg-field border border-input rounded-lg focus-within:border-highlight-500 focus-within:ring-[3px] focus-within:ring-highlight-500/25`}
        >
            <Editor
                value={value}
                onValueChange={handleChange}
                highlight={highlightSyntax}
                placeholder={placeholder}
                className="text-sm font-mono! text-foreground"
                padding={12}
                style={{ caretColor: 'var(--foreground)' }}
            />
        </div>
    );
};
