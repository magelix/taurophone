import { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import Settings from './Settings';
import History from './History';

type AppStatus = 'idle' | 'recording' | 'transcribing';

interface Permissions {
  input_monitoring: boolean;
  accessibility: boolean;
}

interface AppSettings {
  api_key: string;
  hotkey: string;
  hotkey_mode: 'double_tap_super' | 'double_tap_ctrl' | 'double_tap_shift' | 'key_combination';
  language: string;
  microphone: string;
  restore_clipboard: boolean;
  keywords: string[];
  replacements: { from: string; to: string }[];
  transcription_mode: 'file' | 'realtime_turn' | 'realtime_live';
  transcription_provider: 'openai' | 'local_server';
  local_server_url: string;
}

interface HistoryEntry {
  id: number;
  text: string;
  timestamp: string;
}

function App() {
  const [status, setStatus] = useState<AppStatus>('idle');
  const [showSettings, setShowSettings] = useState(false);
  const [showHistory, setShowHistory] = useState(false);
  const [settings, setSettings] = useState<AppSettings>({
    api_key: '',
    hotkey: 'Ctrl+Shift+Space',
    hotkey_mode: 'key_combination',
    language: 'de',
    microphone: 'default',
    restore_clipboard: true,
    keywords: [],
    replacements: [],
    transcription_mode: 'file',
    transcription_provider: 'openai',
    local_server_url: '',
  });
  const [microphones, setMicrophones] = useState<string[]>([]);
  const [history, setHistory] = useState<HistoryEntry[]>([]);
  const [toast, setToast] = useState<string | null>(null);
  const [hasFailedRecording, setHasFailedRecording] = useState(false);
  const [isRetrying, setIsRetrying] = useState(false);
  const [permissions, setPermissions] = useState<Permissions>({
    input_monitoring: true,
    accessibility: true,
  });

  const loadHistory = async () => {
    try {
      const entries = await invoke<HistoryEntry[]>('get_history');
      setHistory(entries);
    } catch (e) {
      console.error('Failed to load history:', e);
    }
  };

  const checkFailedRecording = async () => {
    try {
      setHasFailedRecording(await invoke<boolean>('has_failed_recording'));
    } catch (e) {
      console.error('Failed to check for failed recording:', e);
    }
  };

  const checkPermissions = async () => {
    try {
      setPermissions(await invoke<Permissions>('check_permissions'));
    } catch (e) {
      console.error('Failed to check permissions:', e);
    }
  };

  useEffect(() => {
    // Load settings on mount
    invoke<AppSettings>('get_settings')
      .then(setSettings)
      .catch(console.error);

    // Get available microphones
    invoke<string[]>('list_microphones')
      .then(setMicrophones)
      .catch(console.error);

    // Load history
    loadHistory();

    // A recording may be left over from an earlier failure
    checkFailedRecording();

    // Permissions are granted outside the app, so check again on return
    checkPermissions();
    window.addEventListener('focus', checkPermissions);

    // Listen for status changes from backend
    const unlistenStatus = listen<string>('status-changed', (event) => {
      setStatus(event.payload as AppStatus);
    });

    // Listen for transcription results
    const unlistenTranscription = listen<string>('transcription-result', (event) => {
      showToast(`Inserted: "${event.payload.substring(0, 50)}${event.payload.length > 50 ? '...' : ''}"`);
      // Reload history when new transcription arrives
      loadHistory();
    });

    // Listen for errors
    const unlistenError = listen<string>('transcription-error', (event) => {
      showToast(`Error: ${event.payload}`);
      checkFailedRecording();
    });

    return () => {
      window.removeEventListener('focus', checkPermissions);
      unlistenStatus.then((fn) => fn());
      unlistenTranscription.then((fn) => fn());
      unlistenError.then((fn) => fn());
    };
  }, []);

  const showToast = (message: string) => {
    setToast(message);
    setTimeout(() => setToast(null), 3000);
  };

  const handleSaveSettings = async (newSettings: AppSettings) => {
    try {
      await invoke('save_settings', { settings: newSettings });
      setSettings(newSettings);
      setShowSettings(false);
      showToast('Settings saved');
    } catch (error) {
      console.error('Failed to save settings:', error);
      showToast('Failed to save settings');
    }
  };

  const handleRetry = async () => {
    setIsRetrying(true);
    try {
      await invoke<string>('retry_failed_recording');
      setHasFailedRecording(false);
      showToast('Transcribed and copied to clipboard');
      loadHistory();
    } catch (error) {
      showToast(`Error: ${error}`);
    } finally {
      setIsRetrying(false);
    }
  };

  const handleCopyHistory = async (text: string) => {
    try {
      await invoke('copy_to_clipboard', { text });
      showToast('Copied to clipboard');
    } catch (error) {
      console.error('Failed to copy:', error);
      showToast('Failed to copy');
    }
  };

  const handleClearHistory = async () => {
    try {
      await invoke('clear_history');
      setHistory([]);
      showToast('History cleared');
    } catch (error) {
      console.error('Failed to clear history:', error);
      showToast('Failed to clear history');
    }
  };

  const getStatusIcon = () => {
    switch (status) {
      case 'recording':
        return '🎤';
      case 'transcribing':
        return '⏳';
      default:
        return '🎙️';
    }
  };

  const getHotkeyHint = () => {
    switch (settings.hotkey_mode) {
      case 'double_tap_super':
        return 'Double-tap Super/Meta key';
      case 'double_tap_ctrl':
        return 'Double-tap Ctrl key';
      case 'double_tap_shift':
        return 'Double-tap Shift key';
      default:
        return settings.hotkey;
    }
  };

  const missingPermissions = [
    !permissions.accessibility && 'Accessibility',
    !permissions.input_monitoring &&
      settings.hotkey_mode !== 'key_combination' &&
      'Input Monitoring',
  ].filter(Boolean);

  return (
    <div className="app">
      <header className="header">
        <h1>Taurophone</h1>
        <div className="header-actions">
          <button
            className="icon-btn"
            onClick={() => setShowHistory(true)}
            title="History"
          >
            📜
          </button>
          <button className="settings-btn" onClick={() => setShowSettings(true)}>
            ⚙️ Settings
          </button>
        </div>
      </header>

      <main className="status-container">
        <div
          className={`status-indicator ${status}`}
          onClick={async () => {
            try {
              await invoke('toggle_recording');
            } catch (e) {
              console.error('Toggle recording failed:', e);
            }
          }}
          style={{ cursor: 'pointer' }}
        >
          {getStatusIcon()}
        </div>
        <p className="status-text">{status}</p>
        <div className="hotkey-hint">
          Press <kbd>{getHotkeyHint()}</kbd> to start/stop recording
        </div>
        {missingPermissions.length > 0 && (
          <p className="permission-warning">
            Missing macOS permission: {missingPermissions.join(', ')}. Remove Taurophone in
            Privacy &amp; Security, add it again and restart the app.
          </p>
        )}
        {hasFailedRecording && (
          <button className="btn btn-secondary" onClick={handleRetry} disabled={isRetrying}>
            {isRetrying ? 'Transcribing...' : 'Retry failed recording'}
          </button>
        )}
      </main>

      {showSettings && (
        <Settings
          settings={settings}
          microphones={microphones}
          onSave={handleSaveSettings}
          onClose={() => setShowSettings(false)}
        />
      )}

      {showHistory && (
        <History
          entries={history}
          onCopy={handleCopyHistory}
          onClear={handleClearHistory}
          onClose={() => setShowHistory(false)}
        />
      )}

      {toast && <div className="toast">{toast}</div>}
    </div>
  );
}

export default App;
