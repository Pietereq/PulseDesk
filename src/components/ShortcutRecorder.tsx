import React, { useEffect, useState } from 'react';
import { Keyboard, RotateCcw, X } from 'lucide-react';
import { api } from '../lib/api';

interface Props {
  value: string;
  defaultValue?: string;
  onChange: (shortcut: string) => Promise<void>;
}

const MODIFIER_CODES = new Set([
  'ControlLeft',
  'ControlRight',
  'ShiftLeft',
  'ShiftRight',
  'AltLeft',
  'AltRight',
  'MetaLeft',
  'MetaRight',
]);

function mapCodeToTauriKey(code: string): string | null {
  if (/^Key[A-Z]$/.test(code)) return code.slice(3);
  if (/^Digit[0-9]$/.test(code)) return code.slice(5);
  if (/^F([1-9]|1[0-9]|2[0-4])$/.test(code)) return code;
  if (/^Numpad[0-9]$/.test(code)) return code;

  const map: Record<string, string> = {
    Space: 'Space',
    Enter: 'Enter',
    Tab: 'Tab',
    Backspace: 'Backspace',
    Delete: 'Delete',
    Insert: 'Insert',
    Home: 'Home',
    End: 'End',
    PageUp: 'PageUp',
    PageDown: 'PageDown',
    ArrowUp: 'Up',
    ArrowDown: 'Down',
    ArrowLeft: 'Left',
    ArrowRight: 'Right',
    Backquote: 'Backquote',
    Minus: 'Minus',
    Equal: 'Equal',
    BracketLeft: 'BracketLeft',
    BracketRight: 'BracketRight',
    Backslash: 'Backslash',
    Semicolon: 'Semicolon',
    Quote: 'Quote',
    Comma: 'Comma',
    Period: 'Period',
    Slash: 'Slash',
    NumpadAdd: 'NumpadAdd',
    NumpadSubtract: 'NumpadSubtract',
    NumpadMultiply: 'NumpadMultiply',
    NumpadDivide: 'NumpadDivide',
    NumpadDecimal: 'NumpadDecimal',
    NumpadEnter: 'NumpadEnter',
  };
  return map[code] ?? null;
}

function prettyKeyLabel(part: string): string {
  const labels: Record<string, string> = {
    Space: 'Spacja',
    Backquote: '`',
    Minus: '-',
    Equal: '=',
    BracketLeft: '[',
    BracketRight: ']',
    Backslash: '\\',
    Semicolon: ';',
    Quote: "'",
    Comma: ',',
    Period: '.',
    Slash: '/',
    Up: '↑',
    Down: '↓',
    Left: '←',
    Right: '→',
    Super: 'Win',
  };
  return labels[part] ?? part;
}

export const ShortcutRecorder: React.FC<Props> = ({
  value,
  defaultValue = 'Ctrl+Shift+Space',
  onChange,
}) => {
  const [recording, setRecording] = useState(false);
  const [heldMods, setHeldMods] = useState<string[]>([]);
  const [hint, setHint] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);

  const stopRecording = (shouldResume: boolean) => {
    setRecording(false);
    setHeldMods([]);
    if (shouldResume) {
      api.resumeGlobalShortcut().catch(() => {});
    }
  };

  const startRecording = async () => {
    if (saving) return;
    setHint(null);
    setHeldMods([]);
    setRecording(true);
    // Temporarily unregister current global shortcut so pressing it doesn't hide the window
    await api.suspendGlobalShortcut().catch(() => {});
  };

  useEffect(() => {
    if (!recording) return;

    const onKeyDown = (e: KeyboardEvent) => {
      e.preventDefault();
      e.stopPropagation();
      e.stopImmediatePropagation();

      // Escape alone cancels recording
      if (e.code === 'Escape' && !e.ctrlKey && !e.altKey && !e.shiftKey && !e.metaKey) {
        setHint(null);
        stopRecording(true);
        return;
      }

      const mods: string[] = [];
      if (e.ctrlKey) mods.push('Ctrl');
      if (e.altKey) mods.push('Alt');
      if (e.shiftKey) mods.push('Shift');
      if (e.metaKey) mods.push('Super');

      // Only modifier pressed so far — show live preview and wait for main key
      if (MODIFIER_CODES.has(e.code)) {
        setHeldMods(mods);
        setHint(null);
        return;
      }

      const key = mapCodeToTauriKey(e.code);
      if (!key) {
        setHint('Ten klawisz nie jest obsługiwany jako globalny skrót.');
        return;
      }

      const isFunctionKey = /^F([1-9]|1[0-9]|2[0-4])$/.test(key);
      if (mods.length === 0 && !isFunctionKey) {
        setHint('Dodaj modyfikator (Ctrl / Alt / Shift) albo użyj klawisza F1–F12.');
        return;
      }

      const combo = [...mods, key].join('+');
      setRecording(false);
      setHeldMods([]);
      setHint(null);
      if (combo === value) {
        api.resumeGlobalShortcut().catch(() => {});
        return;
      }
      setSaving(true);
      onChange(combo)
        .catch(() => {
          api.resumeGlobalShortcut().catch(() => {});
        })
        .finally(() => setSaving(false));
    };

    const onKeyUp = (e: KeyboardEvent) => {
      const mods: string[] = [];
      if (e.ctrlKey) mods.push('Ctrl');
      if (e.altKey) mods.push('Alt');
      if (e.shiftKey) mods.push('Shift');
      if (e.metaKey) mods.push('Super');
      setHeldMods(mods);
    };

    const onWindowBlur = () => {
      stopRecording(true);
    };

    window.addEventListener('keydown', onKeyDown, true);
    window.addEventListener('keyup', onKeyUp, true);
    window.addEventListener('blur', onWindowBlur);
    return () => {
      window.removeEventListener('keydown', onKeyDown, true);
      window.removeEventListener('keyup', onKeyUp, true);
      window.removeEventListener('blur', onWindowBlur);
    };
  }, [recording, onChange]);

  const parts = value.trim() ? value.split('+').filter(Boolean) : [];

  return (
    <div className="flex flex-col gap-1.5">
      <div className="flex flex-wrap items-center gap-1.5">
        <button
          type="button"
          onClick={() => (recording ? stopRecording(true) : startRecording())}
          disabled={saving}
          className={`min-w-[205px] px-3 py-1.5 rounded-lg border text-xs flex items-center justify-between gap-2 transition cursor-pointer ${
            recording
              ? 'bg-[var(--accent-soft)] border-[var(--c1)] text-[var(--text)] ring-2 ring-[var(--c1)]/30'
              : 'bg-[var(--surface-subtle)] hover:bg-[var(--surface-hover)] border-[var(--border)] hover:border-[var(--border-strong)] text-[var(--text)]'
          }`}
          title={
            recording
              ? 'Naciśnij wybraną kombinację klawiszy (Esc anuluje)'
              : 'Kliknij i naciśnij skrót klawiszowy'
          }
        >
          {recording ? (
            <span className="inline-flex items-center gap-1.5 font-medium">
              <span
                className="w-2 h-2 rounded-full animate-pulse shrink-0"
                style={{ background: 'var(--c1)' }}
              />
              {heldMods.length > 0 ? (
                <span className="flex items-center gap-1">
                  {heldMods.map((m) => (
                    <kbd
                      key={m}
                      className="px-1.5 py-0.5 rounded bg-[var(--surface)] border border-[var(--border)] font-mono text-[10.5px]"
                    >
                      {prettyKeyLabel(m)}
                    </kbd>
                  ))}
                  <span className="text-[var(--text-muted)]">+ ...</span>
                </span>
              ) : (
                <span>Naciśnij skrót...</span>
              )}
            </span>
          ) : parts.length > 0 ? (
            <span className="flex items-center gap-1 flex-wrap">
              {parts.map((p, i) => (
                <React.Fragment key={`${p}-${i}`}>
                  {i > 0 && <span className="text-[var(--text-muted)] text-[10px]">+</span>}
                  <kbd className="px-1.5 py-0.5 rounded bg-[var(--surface)] border border-[var(--border-strong)] font-mono text-[11px] font-semibold text-[var(--text)]">
                    {prettyKeyLabel(p)}
                  </kbd>
                </React.Fragment>
              ))}
            </span>
          ) : (
            <span className="text-[var(--text-muted)] italic">Wyłączony — kliknij aby ustawić</span>
          )}

          <Keyboard className="w-3.5 h-3.5 text-[var(--text-muted)] shrink-0" />
        </button>

        {value !== defaultValue && (
          <button
            type="button"
            onClick={() => onChange(defaultValue)}
            title={`Przywróć domyślny (${defaultValue})`}
            className="pd-btn p-1.5 rounded-lg text-[var(--text-muted)] hover:text-[var(--text)] cursor-pointer"
          >
            <RotateCcw className="w-3.5 h-3.5" />
          </button>
        )}

        {value.trim() !== '' && (
          <button
            type="button"
            onClick={() => {
              if (recording) stopRecording(false);
              onChange('');
            }}
            title="Wyłącz globalny skrót"
            className="pd-btn p-1.5 rounded-lg text-[var(--text-muted)] hover:text-rose-500 cursor-pointer"
          >
            <X className="w-3.5 h-3.5" />
          </button>
        )}
      </div>

      {recording && (
        <div className="text-[11px] text-[var(--text-muted)]">
          Naciśnij kombinację (np. <code className="font-mono">Ctrl+Shift+P</code> lub{' '}
          <code className="font-mono">F9</code>). <code className="font-mono">Esc</code> anuluje.
        </div>
      )}

      {hint && <div className="text-[11px] text-amber-500 font-medium">{hint}</div>}
    </div>
  );
};
