# Murmure - Technical Guidelines

## Introduction

The goal of this document is to compile the development practices for the Murmure repository, aiming for more consistent, secure, and maintainable development.

During code reviews, developers must ensure adherence to these established rules. Where possible, these rules will also be enforced by linters (`ESLint` for the frontend, `Clippy` for the backend).

---

## Frontend Guidelines (React + TypeScript)

### 1. Naming Conventions

#### 1.1 Files and Folders

File and folder names must be in **kebab-case**.

- **Components**: `my-component.tsx`
- **Hooks**: `use-audio-recorder.ts`
- **Helpers**: `my-component.helpers.ts`

> **Rationale**: Enhances readability and avoids case-sensitivity issues across different operating systems (Windows, macOS, Linux).

#### 1.2 Component and Hook Naming

- **Components** must be named in **PascalCase**.
    - Example: `UpdateChecker`, `Settings`.
- **Custom Hooks** must be prefixed with `use` and written in **camelCase**.
    - Example: `useWakeup`, `useGlobalShortcut`.
- **Helpers** stored a list of public functions in **camelCase**.
    - Example: `formatTime` in `history.helpers.ts`.

> **Rationale**: These are standard conventions within the React ecosystem, enforced by linters to correctly identify hooks and components.

#### 1.3 Interfaces and Types

- **Interfaces** and **type aliases** must be in **PascalCase**.
- Do not prefix interfaces with `I`.
- Always prefer interfaces over type aliases when you can.
- Use interface for defining the shape of objects and for component props.
- Use type for defining union types, tuples, or complex types derived from others.

    ```typescript
    // Recommended
    interface TranscriptionResult {
        text: string;
        timestamp: number;
    }

    // Avoid
    type ITranscriptionResult = {
        // ...
    };
    ```

> **Rationale**: Follows TypeScript community standards and improves code clarity.

### 2. Folder and File Structure

#### 2.1 Feature-First Project Structure

Organize the code by feature to improve modularity and maintainability.

- **`/src/components/`**: For shared, reusable atomic UI components and shadcn components (e.g., `Button`, `Card`, `Tooltip`).
- **`/src/components/hooks/`**: For globally shared custom hooks or for atomic/shadcn components.
- **`/src/components/lib/`**: For global services, utilities, and external library configurations.
- **`/src/features/{page/feature}`**: For distinct application features or pages. Each feature folder contains all related components, hooks, and logic.
- **`/src/features/{page}/{page}.tsx`**: Feature/Page Entry Point. (e.g., `history.tsx`).
- **`/src/features/{page}/{page}.helpers.ts`**: Specific helpers functions for the page. (e.g., `history.helpers.ts`).
- **`/src/features/{page}/hooks/use-{hook}.ts`**: Specific hooks for the page. (e.g., `use-history-state.ts`).
- **`/src/features/{page}/{specific-component}/{specific-component}.tsx`**: Specific components for the page (e.g., `history.tsx`).
- **`/src/features/{page}/{specific-component}/hooks/use-{hook}.ts`**: Specific hooks for the specific component (e.g., `use-history-item-state.ts`).

src/
├── components/
│ ├── hooks/
│ │ └── use-mobile.ts # Règle: /src/components/hooks/
│ ├── lib/
│ │ └── utils.ts # Règle: /src/components/lib/
│ ├── button.tsx # Règle: /src/components/
│ └── card.tsx # Règle: /src/components/
│
└── features/
└── history/ # Règle: /src/features/{page/feature}
├── hooks/
│ └── use-history-state.ts # Règle: /src/features/{page}/hooks/use-{hook}.ts
│
├── history-item/
│ └── history-item.tsx # Règle: /src/features/{page}/{specific-component}/{specific-component}.tsx
│
├── history.helpers.ts # Règle: /src/features/{page}/{page}.helpers.ts
└── history.tsx # Règle: /src/features/{page}/{page}.tsx (Point d'entrée)

#### 2.2 Avoid Barrel Files (`index.ts`)

Do not use barrel files to re-export modules from a directory. Import directly from the source file.

> **Rationale**: Barrel files can negatively impact tree-shaking and lead to slower build times and larger bundle sizes. Direct imports ensure that only the necessary code is included.

### 3. React & Component Best Practices

#### 3.1 Component Definition

Define components as functions. Class components are not allowed.

```tsx
// Avoid using React.FC. Type props directly.

// Recommended
interface GreetingProps {
    name: string;
}

const Greeting = ({ name }: GreetingProps) => {
    return <h1>Hello, {name}!</h1>;
};
```

> **Rationale**: Function components with hooks are the modern standard. Avoiding React.FC provides better type safety and is less verbose.

#### 3.2 Styling (Tailwind CSS + shadcn/ui)

- **UI Components**: Use shadcn/ui as the base component library.
- **Styling**: Use Tailwind CSS utility classes for all styling. Avoid plain .css or .scss files for component-specific styles.
- **Icons**: Use icons from the lucide-react library.
- **Colors**: Use only the theme tokens defined in `src/tailwind.css` (`background`, `foreground`, `muted-foreground`, `highlight-*`, `success`, `warning`, `destructive`, `strong`, `fill-foreground`, `mode-*`…). Never use a raw Tailwind palette class (`text-sky-400`, `bg-zinc-800`, `text-white`) or a hardcoded color in a component, otherwise the light theme breaks. The only exceptions are the overlay (`src/overlay`), Smart Mic (`src/smartmic`), the About page, the overlay previews in the settings (`overlay-settings`, `overlay-preview`, `result-card-preview`, kept dark on purpose) and translucent black backdrops (`bg-black/N`, for example dialog and sheet overlays).

> **Rationale**: This stack ensures a consistent, maintainable, and highly customizable design system with excellent performance.

#### 3.3 State Management

- **Simple Local State**: Use useState and useReducer.
- **Complex Global State**: Use Zustand. It offers a simple, powerful, and unopinionated API with less boilerplate than Redux.

####3.4 Accessibility (a11y)

- **Semantic HTML**: Always prefer semantic HTML elements (<button>, <nav>, <main>) over generic ones (<div>, <span>) to ensure a meaningful structure.
- **ARIA Attributes**: Use ARIA attributes (aria-label, role, etc.) when native semantics are not sufficient, especially for custom components.

> **Rationale**: Building an accessible application from the start is easier than retrofitting it later and ensures a better experience for all users.

### 4. TypeScript Usage

#### 4.2 Avoid any; Prefer unknown

- The use of `any` is strictly forbidden. It disables type checking and compromises safety.
- Use guard type, type guards, or type assertions to ensure the type of the variable is correct.
- Use `unknown` only as a last resort, when the type of a variable cannot be determined.

```tsx
interface HistoryEntry {
    id: number;
    timestamp: number;
    text: string;
}

export const useHistoryState = () => {
    // ...
    const loadHistory = async () => {
        try {
            const entries = await invoke<HistoryEntry[]>('get_recent_transcriptions');
            setHistory(entries);
        } catch (e) {
            console.error('Failed to load history:', e);
        }
    };
    // ...
};
```

#### 4.3 Explicit Conditions

Avoid implicit truthiness checks. Be explicit about the condition you are checking.

```tsx
// Recommended
const items: string[] = [];
if (items != null) {
    if (items.length > 0) {
        // ...
    }
}

// Avoid
if (items) {
    // Implicitly checks if items is not null
    if (items.length) {
        // Implicitly checks if length is not 0
        // ...
    }
}
```

### 5. Logging

Follow the rules in [6. Logging](#6-logging). In the frontend:

- Never use `console.*`. Use `logError` or `logWarn` from `src/components/lib/log.ts`. They write to the Murmure log file.
- Call `logError` in the `catch` that shows an error toast or an inline error, or when a user action produced nothing.
- Call `logWarn` in the `catch` of a background load that keeps a default value.
- Do not log input validation (invalid shortcut, malformed import file, trigger word already used). Never log user data such as dictionary words or wake words.
- Do not log and then rethrow. The only exception is `use-llm-connect.ts`, as some of its functions are called without a `catch`.

## Backend Guidelines (Rust + Tauri)

### 1. Naming Conventions

- **Follow the official Rust API Guidelines.**
- **Modules, crates, functions, variables**: snake_case (e.g., transcription_engine, fn start_recording() {}).
- **Types (Structs, Enums, Traits)**: PascalCase (e.g., struct AppState, enum AppError {}).
- **Constants**: UPPER_SNAKE_CASE (e.g., const MAX_HISTORY: usize = 5;).

> **Rationale**: These are idiomatic Rust conventions enforced by the compiler and Clippy. Adhering to them makes the code readable for any Rust developer.

### 2. Code Organization & Structure

#### 2.1 Modular Architecture

Structure the backend code in `src-tauri/src/` into logical feature modules, each in its own directory.

**Top-level files:**

- **`lib.rs`**: The library entry point. Contains app setup, plugin initialization, and command registration.
- **`main.rs`**: The application entry point. Keep it minimal - just builds and runs the Tauri app.

**Feature modules** (each in its own directory):

- **`/audio/`**: Audio recording and transcription pipeline
- **`/clipboard/`**: Clipboard operations
- **`/commands/`**: Tauri `#[command]` functions exposed to the frontend (organized by feature)
- **`/dictionary/`**: Phonetic dictionary and transcription correction
- **`/engine/`**: Speech-to-text engine (Parakeet model)
- **`/history/`**: Transcription history management
- **`/http_api/`**: HTTP API server for external integrations
- **`/llm/`**: LLM integration (Ollama) for post-processing
- **`/model/`**: Model download and management
- **`/onboarding/`**: Onboarding state and UI flow
- **`/overlay/`**: Recording overlay window and system tray
- **`/settings/`**: Application settings persistence
- **`/shortcuts/`**: Global keyboard shortcuts (platform-specific)
- **`/stats/`**: Usage statistics tracking

**Project structure:**

```
src-tauri/src/
├── lib.rs              # App setup & initialization
├── main.rs             # Entry point
│
├── audio/              # Audio recording & transcription
│   ├── mod.rs
│   ├── audio.rs
│   ├── types.rs
│   ├── helpers.rs
│   ├── pipeline.rs
│   └── recorder.rs
│
├── commands/           # Tauri commands by feature
│   ├── mod.rs
│   ├── audio.rs
│   ├── dictionary.rs
│   ├── history.rs
│   └── ...
│
├── engine/             # Speech-to-text engine
│   ├── mod.rs
│   ├── engine.rs
│   ├── types.rs
│   ├── helpers.rs
│   └── transcription_engine.rs
│
├── llm/                # LLM integration
│   ├── mod.rs
│   ├── llm.rs
│   ├── types.rs
│   └── helpers.rs
│
└── ...                 # Other feature modules
```

> **Rationale**: Organizing code by feature (1 Feature = 1 Directory) makes the codebase modular, easier to navigate, and maintains clear separation of concerns. Each feature is self-contained with its types, logic, and utilities.

#### 2.2 Module Structure Standard: "1 Feature = 1 Directory"

Each feature must be organized in its own directory following this strict structure:

**Rules:**

1. **1 Feature = 1 Directory**: Each feature has its own dedicated directory (e.g., `audio/`, `llm/`, `stats/`)
2. **`mod.rs` as Barrel File Only**: The `mod.rs` file serves only to expose functions, objects, and types. No business logic allowed (similar to JavaScript barrel files)
3. **Feature Entry Point**: The main entry point must be a `.rs` file with the same name as the directory (e.g., `audio/audio.rs` for the `audio/` directory)
4. **Utility Functions**: Helper/utility functions must be in a `helpers.rs` file
5. **Type Definitions**: All structs and types must be in a `types.rs` file

**Example Structure:**

```
audio/
├── mod.rs           # ✅ Barrel file (exports only)
├── audio.rs         # ✅ Main entry point with core logic
├── types.rs         # ✅ AudioState, SendStream, etc.
├── helpers.rs       # ✅ Utility functions
├── pipeline.rs      # ✅ Additional submodule (if needed)
└── recorder.rs      # ✅ Additional submodule (if needed)
```

**`mod.rs` Example (Barrel File):**

```rust
pub mod audio;
pub mod helpers;
pub mod pipeline;
pub mod recorder;
pub mod types;

pub use audio::*;
pub use pipeline::*;
// No business logic here!
```

**`audio.rs` Example (Entry Point):**

```rust
use super::types::AudioState;
use super::helpers::*;

pub fn record_audio(app: &AppHandle) -> Result<()> {
    // Main feature logic here
}
```

**`types.rs` Example:**

```rust
pub struct AudioState {
    pub recorder: Mutex<Option<AudioRecorder>>,
    // ...
}

impl AudioState {
    pub fn new() -> Self {
        // ...
    }
}
```

**`helpers.rs` Example:**

```rust
pub fn cleanup_recordings() -> Result<()> {
    // Utility logic here
}
```

> **Rationale**: This standardized structure ensures consistency across the entire codebase, makes navigation intuitive, and clearly separates concerns (types, logic, utilities). It follows Rust best practices while maintaining a clear organization similar to modern JavaScript/TypeScript projects.

### 3. Error Handling

#### 3.1 Use Result<T, E> for All Fallible Operations

- Never use panic! for recoverable errors. panic! should only be used for unrecoverable states that indicate a bug in the program.
- Functions that can fail must return a Result<T, E>.

```rs
pub fn set_record_shortcut(app: AppHandle, binding: String) -> Result<String, String> {
    let keys = parse_binding_keys(&binding);
    if keys.is_empty() {
        return Err("Invalid shortcut".to_string());
    }
    // ...
    Ok(normalized)
}
```

### 4. Tooling and Code Quality

#### 4.1 Clippy and rustfmt

- **Clippy**: The Rust linter is mandatory. Always run cargo clippy and fix all warnings before committing code.
- **rustfmt**: All code must be formatted with cargo fmt. This is usually handled automatically by the IDE.

> **Rationale**: These tools enforce idiomatic Rust and a consistent code style across the entire project, significantly improving code quality and readability.

#### 4.2 Dependency Management

- Be mindful of adding new dependencies. Each dependency increases compile time and binary size.
- Regularly run cargo audit to check for security vulnerabilities in dependencies. This is crucial for a privacy-focused application like Murmure.

> **Rationale**: These tools ensure the security and maintainability of the project.

### 5. Control Flow

#### 5.1 Prefer `match` for Pattern Matching

For complex conditional logic, especially when dealing with enums or different states of a value, prefer using `match` expressions over `if let` / `else if` chains.

The Rust compiler enforces that `match` statements are **exhaustive**, meaning all possible cases must be handled. This is a powerful safety feature that prevents bugs from unhandled states.

```rust
// Consider this enum
enum AppEvent {
    StartRecording,
    StopRecording,
    SetModel(String),
}

let event = AppEvent::StartRecording;

// Avoid complex if/else if chains
if let AppEvent::StartRecording = event {
    println!("Starting recording...");
} else if let AppEvent::StopRecording = event {
    println!("Stopping recording...");
} // What if a new event is added? This chain might not be updated.


// Recommended: Use match for clarity and compile-time exhaustiveness checks
match event {
    AppEvent::StartRecording => {
        info!("Starting recording...");
    }
    AppEvent::StopRecording => {
        info!("Stopping recording...");
    }
    AppEvent::SetModel(model_name) => {
        info!("Setting model to: {}", model_name);
    }
    // The compiler will error if a new variant is added to AppEvent
    // and not handled here.
}
```

> **Rationale**: `match` is more idiomatic and expressive for pattern matching in Rust. Its main advantage is the compile-time guarantee of exhaustiveness, which eliminates a common source of bugs and makes code safer and easier to refactor.

### 6. Logging

Users paste their logs in public GitHub issues (the bug report template asks for Debug logs). Every level up to `debug` must be safe to publish.

#### 6.1 Choose the Level

Answer these questions in order:

1. Does the line contain user data? If yes, use `trace!`.
2. Is it an internal detail that is only useful to debug? If yes, use `debug!`.
3. Is the app in an unwanted state? If no, use `info!` only for an event listed in 6.3, otherwise `debug!`.
4. Unwanted state, but a result was still produced (fallback, retry that worked, secondary action that failed)? If yes, use `warn!`.
5. No result. Can the app continue? If yes, use `error!`. If no, it is fatal (see 6.5).

| Level   | Meaning in Murmure                                                      | Examples                                                                                                                       |
| ------- | ----------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------ |
| `trace` | User data                                                               | Transcribed text, LLM prompt and response, clipboard, selected text, dictionary words, wake words, device and microphone names |
| `debug` | Technical detail, safe to publish                                       | Pipeline steps, chunk timings, chosen paste path, text length                                                                  |
| `info`  | Only the events listed in 6.3                                           | Startup line, server started or stopped, one line per finished dictation                                                       |
| `warn`  | Unwanted state, a result was still produced                             | Fallback to the Tauri clipboard, history not saved after a paste, Smart Mic LLM failed so the raw text is used                 |
| `error` | The user action produced nothing, or an error toast or dialog was shown | Microphone not found, permission denied, LLM server unreachable, port already in use, paste failed                             |
| fatal   | The app cannot continue                                                 | Panic, blocking startup failure                                                                                                |

Input validation shown inline in a form (invalid shortcut, malformed import file) is not an error. Do not log it, or use `debug!`.

#### 6.2 User Data Only in `trace!`

Never put user data in a `debug!`, `info!`, `warn!` or `error!` line, not even as an argument. Log a length or a count instead (`text.chars().count()`).

#### 6.3 Keep `info!` Short

`info!` is only for:

- the startup line (version, OS, session type)
- a server or background listener that starts or stops (HTTP API, Smart Mic, voice mode listener)
- one line per finished dictation (mode, audio duration, processing time, status), the line of a cancelled dictation and the last line of an HTTP API request

Everything else is `debug!`.

#### 6.4 Log an Error Once

Log an error once, where it is handled last, which is where you decide what the user sees.

- Tauri command: the frontend `catch` that shows the toast logs it. The Rust command only returns `Err`.
- Background work (dictation pipeline, voice mode, Smart Mic, HTTP API): the Rust code that emits the event, shows the dialog or picks the fallback logs it.

Do not log an error and then return it. Return it and let the caller log it. The only exception is when the error is turned into a value that drops its message (an enum variant, `None`, a default value). Log it there, as the message is lost after this point.

#### 6.5 Fatal

The `log` crate has no fatal level. The panic hook in `src-tauri/src/utils/panic_hook.rs` writes an `error!` line that starts with `Fatal:` and gives the panic location. The panic message goes to `trace!`, as it can contain user data. A blocking startup failure uses the same prefix. Search `Fatal:` in the log file to find a crash.

Start every message with a fixed text and put the variable values after it, so the same event is easy to search.
