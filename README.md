# Taurophone 🎤

System-wide speech-to-text desktop app powered by the [OpenAI speech-to-text API](https://platform.openai.com/docs/guides/speech-to-text).  
Built with **Tauri 2.0** (Rust) + **React** + **TypeScript**.

![Taurophone Screenshot](docs/screenshot.png)


## Download

**[⬇️ Download latest release](https://github.com/magelix/taurophone/releases/latest)**

Available as AppImage for Linux x86_64 and as DMG for macOS 10.15 or later (Intel and Apple Silicon).

**Linux:** Install `xdotool`, make the file executable and run it:

```bash
sudo apt-get install xdotool
chmod +x Taurophone_*.AppImage
./Taurophone_*.AppImage
```

**macOS:** Move the app from the DMG to `/Applications`. The builds are only ad-hoc signed, so grant these permissions after installing and again after every update:

| Permission | Needed for |
|---|---|
| Microphone | Recording |
| Input Monitoring | Double-tap trigger |
| Accessibility | Pasting the text |

## Features

- 🎙️ **Global hotkey** — Start/stop recording with `Ctrl+Shift+Space` (configurable)
- ⌨️ **Double-tap trigger** — Double-tap `Ctrl`, `Shift`, or `Super/Meta` key to toggle recording
- 📋 **Text injection** — Transcribed text is automatically pasted into the active text field, also in terminals
- ♻️ **Clipboard restore** — Your copied text, image or files come back after pasting (optional)
- 📖 **Custom terms** — A list of names and terms that helps with words that are often misheard
- ✏️ **Replacements** — Corrects words that keep coming out wrong, e.g. `Taurophon -> Taurophone`
- 🪟 **Runs in the background** — Closing the window keeps the app running, Quit in the tray ends it. Starting it again shows the existing window
- ⚡ **Realtime modes** — Audio is sent while you speak, the file upload stays as a fallback
- 🏠 **Local server** — Optionally send the recording to your own server with an OpenAI-compatible `/v1/audio/transcriptions` endpoint instead of OpenAI
- 🔁 **Retry** — A recording that could not be transcribed is kept and can be sent again
- 📜 **History** — Browse and copy past transcriptions
- 🌍 **Multi-language** — German, Swiss German spelling, English, French, Italian
- 🎨 **Dark theme** — Easy on the eyes
- ⚙️ **Configurable** — Choose your microphone, language, hotkey, and trigger mode

## How it works

1. Press your configured hotkey or double-tap your trigger key
2. Speak — the app records from your microphone
3. Press again to stop — audio is sent to the OpenAI speech-to-text API
4. Transcribed text is automatically pasted into whatever text field has focus

On Linux the text goes to the clipboard and the primary selection and is pasted with `Shift+Insert`, because `Ctrl+V` does not paste in terminals.

### Double-tap mode

Instead of a key combination, you can configure Taurophone to listen for a quick double-tap of a single modifier key:

| Mode | Trigger |
|---|---|
| Double-tap Ctrl | Tap `Ctrl` twice within 400ms |
| Double-tap Shift | Tap `Shift` twice within 400ms |
| Double-tap Super | Tap `Super`/`Meta`/`⌘` twice within 400ms |

This works similar to macOS dictation (double-tap Fn).

A quick `Ctrl+C` followed by `Ctrl+V` also counts as a double-tap of `Ctrl`. If that happens to you, use Shift or Super as the trigger key.

## Setup

1. Get an [OpenAI API key](https://platform.openai.com/api-keys)
2. Launch Taurophone
3. Click **⚙️ Settings**
4. Enter your API key
5. Choose your preferred trigger mode, language, and microphone
6. Close settings — you're ready to go!

To use your own speech recognition, choose **Local server (OpenAI-compatible)** under Speech Recognition and enter the server address, e.g. `http://localhost:8080`. Taurophone posts the WAV recording to `/v1/audio/transcriptions` and expects `{"text": "..."}` back, like the OpenAI API. No API key is needed and nothing is sent to OpenAI; if the server cannot be reached, you get an error and the recording is kept for a retry. Realtime modes need OpenAI and are not used with a local server. Replacements apply as usual.

## Build from source

### Prerequisites

**Linux (Debian/Ubuntu):**

```bash
# System packages
sudo apt-get install -y \
  libgtk-3-dev \
  libwebkit2gtk-4.1-dev \
  libayatana-appindicator3-dev \
  librsvg2-dev \
  libasound2-dev \
  libssl-dev \
  libxdo-dev \
  xdotool

# Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Tauri CLI
cargo install tauri-cli

# Node.js (v18+)
# https://nodejs.org/
```

### Build

```bash
git clone https://github.com/magelix/taurophone.git
cd taurophone
npm install
cargo tauri build
```

The built AppImage/deb/rpm will be in `src-tauri/target/release/bundle/`.

### Development

```bash
cargo tauri dev
```

## Tech Stack

| Component | Technology |
|---|---|
| Framework | [Tauri 2.0](https://v2.tauri.app/) |
| Backend | Rust |
| Frontend | React + TypeScript + Vite |
| Audio | cpal (cross-platform) |
| Transcription | OpenAI speech-to-text API (gpt-transcribe) |
| Clipboard | arboard, GTK for restoring files on Linux |
| Global keys | rdev (Linux), CGEventTap (macOS), tauri-plugin-global-shortcut |

## Platform Support

| Platform | Status |
|---|---|
| Linux (X11) | ✅ Supported |
| Linux (Wayland) | ⚠️ Partial (global hotkeys may not work) |
| macOS | ✅ Supported |
| Windows | 🔜 Planned |

## License

MIT
