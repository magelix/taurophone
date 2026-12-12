import { useState, useRef, useEffect } from 'react';

interface CustomSelectProps {
  id: string;
  value: string;
  options: { value: string; label: string }[];
  onChange: (value: string) => void;
}

function CustomSelect({ id, value, options, onChange }: CustomSelectProps) {
  const [isOpen, setIsOpen] = useState(false);
  const containerRef = useRef<HTMLDivElement>(null);

  const selectedOption = options.find((opt) => opt.value === value);
  const displayLabel = selectedOption?.label || value;

  useEffect(() => {
    function handleClickOutside(event: MouseEvent) {
      if (containerRef.current && !containerRef.current.contains(event.target as Node)) {
        setIsOpen(false);
      }
    }

    if (isOpen) {
      document.addEventListener('mousedown', handleClickOutside);
      return () => document.removeEventListener('mousedown', handleClickOutside);
    }
  }, [isOpen]);

  const handleSelect = (optionValue: string) => {
    onChange(optionValue);
    setIsOpen(false);
  };

  return (
    <div className="custom-select" ref={containerRef} id={id}>
      <div
        className={`custom-select-trigger ${isOpen ? 'open' : ''}`}
        onClick={() => setIsOpen(!isOpen)}
      >
        <span>{displayLabel}</span>
        <span className="custom-select-arrow">▼</span>
      </div>
      {isOpen && (
        <div className="custom-select-options">
          {options.map((option) => (
            <div
              key={option.value}
              className={`custom-select-option ${option.value === value ? 'selected' : ''}`}
              onClick={() => handleSelect(option.value)}
            >
              {option.label}
            </div>
          ))}
        </div>
      )}
    </div>
  );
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

interface SettingsProps {
  settings: AppSettings;
  microphones: string[];
  onSave: (settings: AppSettings) => void;
  onClose: () => void;
}

const LANGUAGES = [
  { code: 'de', name: 'Deutsch' },
  { code: 'de-CH', name: 'Deutsch (Schweiz)' },
  { code: 'en', name: 'English' },
  { code: 'fr', name: 'Français' },
  { code: 'it', name: 'Italiano' },
];

const HOTKEY_MODES = [
  { value: 'double_tap_super', label: 'Double-tap Super/Meta' },
  { value: 'double_tap_ctrl', label: 'Double-tap Ctrl' },
  { value: 'double_tap_shift', label: 'Double-tap Shift' },
  { value: 'key_combination', label: 'Key combination' },
];

const TRANSCRIPTION_MODES = [
  { value: 'file', label: 'File upload (gpt-transcribe)' },
  { value: 'realtime_turn', label: 'Realtime (gpt-transcribe)' },
  { value: 'realtime_live', label: 'Realtime live (gpt-live-transcribe)' },
];

const TRANSCRIPTION_PROVIDERS = [
  { value: 'openai', label: 'OpenAI' },
  { value: 'local_server', label: 'Local server (OpenAI-compatible)' },
];

const HOTKEY_OPTIONS = [
  'Ctrl+Shift+Space',
  'Ctrl+Alt+R',
  'Ctrl+Shift+R',
  'Alt+Space',
];

function Settings({ settings, microphones, onSave, onClose }: SettingsProps) {
  const [formData, setFormData] = useState<AppSettings>({ ...settings });
  const [keywordsText, setKeywordsText] = useState(settings.keywords.join('\n'));

  const keywords = keywordsText
    .split('\n')
    .map((keyword) => keyword.trim())
    .filter((keyword) => keyword !== '');
  const hasInvalidKeywords = keywords.some((keyword) => /[<>]/.test(keyword));

  const [replacementsText, setReplacementsText] = useState(
    settings.replacements.map(({ from, to }) => `${from} -> ${to}`).join('\n')
  );
  const replacementLines = replacementsText
    .split('\n')
    .map((line) => line.trim())
    .filter((line) => line !== '')
    .map((line) => line.split('->').map((part) => part.trim()));
  const hasInvalidReplacements = replacementLines.some(
    (parts) => parts.length !== 2 || parts[0] === '' || parts[1] === ''
  );

  const usesLocalServer = formData.transcription_provider === 'local_server';
  const localServerUrl = formData.local_server_url.trim();
  const hasInvalidLocalServerUrl =
    usesLocalServer && !/^https?:\/\/\S+$/.test(localServerUrl);

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    onSave({
      ...formData,
      local_server_url: localServerUrl,
      keywords,
      replacements: replacementLines.map(([from, to]) => ({ from, to })),
    });
  };

  const handleChange = (field: keyof AppSettings) => (
    e: React.ChangeEvent<HTMLInputElement | HTMLSelectElement>
  ) => {
    setFormData((prev) => ({ ...prev, [field]: e.target.value }));
  };

  const handleSelectChange = (field: keyof AppSettings) => (value: string) => {
    setFormData((prev) => ({ ...prev, [field]: value }));
  };

  return (
    <div className="modal-overlay" onClick={onClose}>
      <div className="modal" onClick={(e) => e.stopPropagation()}>
        <h2>Settings</h2>
        <form onSubmit={handleSubmit}>
          <div className="form-group">
            <label htmlFor="api_key">OpenAI API Key</label>
            <input
              type="password"
              id="api_key"
              value={formData.api_key}
              onChange={handleChange('api_key')}
              placeholder="sk-..."
            />
          </div>

          <div className="form-group">
            <label htmlFor="hotkey_mode">Trigger Mode</label>
            <CustomSelect
              id="hotkey_mode"
              value={formData.hotkey_mode}
              options={HOTKEY_MODES}
              onChange={handleSelectChange('hotkey_mode')}
            />
          </div>

          {formData.hotkey_mode === 'key_combination' && (
            <div className="form-group">
              <label htmlFor="hotkey">Key Combination</label>
              <CustomSelect
                id="hotkey"
                value={formData.hotkey}
                options={HOTKEY_OPTIONS.map((hk) => ({ value: hk, label: hk }))}
                onChange={handleSelectChange('hotkey')}
              />
            </div>
          )}

          <div className="form-group">
            <label htmlFor="language">Language</label>
            <CustomSelect
              id="language"
              value={formData.language}
              options={LANGUAGES.map((lang) => ({ value: lang.code, label: lang.name }))}
              onChange={handleSelectChange('language')}
            />
          </div>

          <div className="form-group">
            <label htmlFor="microphone">Microphone</label>
            <CustomSelect
              id="microphone"
              value={formData.microphone}
              options={[
                { value: 'default', label: 'Default' },
                ...microphones.map((mic) => ({ value: mic, label: mic })),
              ]}
              onChange={handleSelectChange('microphone')}
            />
          </div>

          <div className="form-group">
            <label htmlFor="transcription_provider">Speech Recognition</label>
            <CustomSelect
              id="transcription_provider"
              value={formData.transcription_provider}
              options={TRANSCRIPTION_PROVIDERS}
              onChange={handleSelectChange('transcription_provider')}
            />
          </div>

          {usesLocalServer ? (
            <div className="form-group">
              <label htmlFor="local_server_url">Server Address</label>
              <input
                type="text"
                id="local_server_url"
                value={formData.local_server_url}
                onChange={handleChange('local_server_url')}
                placeholder="http://localhost:8080"
              />
              {hasInvalidLocalServerUrl ? (
                <p className="form-error">Enter an address starting with http:// or https://.</p>
              ) : (
                <p className="form-hint">
                  The recording is sent to /v1/audio/transcriptions on this server and nowhere
                  else. Realtime modes need OpenAI, so the whole recording is uploaded after you
                  stop.
                </p>
              )}
            </div>
          ) : (
            <div className="form-group">
              <label htmlFor="transcription_mode">Transcription</label>
              <CustomSelect
                id="transcription_mode"
                value={formData.transcription_mode}
                options={TRANSCRIPTION_MODES}
                onChange={handleSelectChange('transcription_mode')}
              />
            </div>
          )}

          <div className="form-group">
            <label htmlFor="keywords">Custom Terms</label>
            <textarea
              id="keywords"
              rows={4}
              value={keywordsText}
              onChange={(e) => setKeywordsText(e.target.value)}
              placeholder={'Empty. One term per line, for example:\nTaurophone'}
            />
            {hasInvalidKeywords ? (
              <p className="form-error">Terms must not contain &lt; or &gt;.</p>
            ) : (
              <p className="form-hint">
                Names and terms that are often misheard. They are sent to OpenAI with each
                recording.
              </p>
            )}
          </div>

          <div className="form-group">
            <label htmlFor="replacements">Replacements</label>
            <textarea
              id="replacements"
              rows={3}
              value={replacementsText}
              onChange={(e) => setReplacementsText(e.target.value)}
              placeholder="Empty. Example: Taurophon -> Taurophone"
            />
            {hasInvalidReplacements ? (
              <p className="form-error">Use one "wrong -&gt; right" pair per line.</p>
            ) : (
              <p className="form-hint">
                Corrects whole words after the transcription, upper and lower case must match.
                Stays on this computer.
              </p>
            )}
          </div>

          <div className="form-group">
            <label className="checkbox-label">
              <input
                type="checkbox"
                checked={formData.restore_clipboard}
                onChange={(e) =>
                  setFormData((prev) => ({ ...prev, restore_clipboard: e.target.checked }))
                }
              />
              Restore clipboard after paste
            </label>
            <p className="form-hint">
              Puts your copied text, image or files back. When off, the transcription stays in
              the clipboard.
            </p>
          </div>

          <div className="modal-actions">
            <button type="button" className="btn btn-secondary" onClick={onClose}>
              Cancel
            </button>
            <button
              type="submit"
              className="btn btn-primary"
              disabled={hasInvalidKeywords || hasInvalidReplacements || hasInvalidLocalServerUrl}
            >
              Save
            </button>
          </div>
        </form>
      </div>
    </div>
  );
}

export default Settings;
