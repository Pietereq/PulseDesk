import React, { useEffect, useState } from 'react';
import { Check, Pause, Play, Timer, X } from 'lucide-react';
import { api } from '../lib/api';
import type { FocusMode, FocusStatus } from '../types';

interface Props {
  focus: FocusStatus;
  onSaved: () => Promise<void>;
}

function fmtClock(sec: number): string {
  const s = Math.max(0, Math.floor(sec));
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  const r = s % 60;
  if (h > 0) {
    return `${h}:${String(m).padStart(2, '0')}:${String(r).padStart(2, '0')}`;
  }
  return `${String(m).padStart(2, '0')}:${String(r).padStart(2, '0')}`;
}

/** Czas liczy Rust; pasek tylko go pokazuje, więc zamknięcie okna niczego nie kasuje. */
export const FocusTimerBar: React.FC<Props> = ({ focus, onSaved }) => {
  const { mode, running, targetSec } = focus;
  const [elapsed, setElapsed] = useState(focus.elapsedSec);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    setElapsed(focus.elapsedSec);
    if (!focus.running) return;
    const startedAt = Date.now() - focus.elapsedSec * 1000;
    const id = setInterval(() => setElapsed(Math.floor((Date.now() - startedAt) / 1000)), 500);
    return () => clearInterval(id);
  }, [focus]);

  const remaining = Math.max(0, targetSec - elapsed);
  const doneTarget = targetSec > 0 && elapsed >= targetSec;

  const handleSave = async () => {
    if (saving) return;
    setSaving(true);
    setError(null);
    try {
      await api.finishFocus(true);
      await onSaved();
    } catch (e) {
      setError(String(e));
      setSaving(false);
    }
  };

  return (
    <div
      className="fixed bottom-5 right-6 z-50 pd-card px-4 py-3 shadow-2xl border flex flex-wrap items-center gap-3.5 max-w-[92vw]"
      style={{
        background: 'var(--modal-bg)',
        borderColor: doneTarget ? '#10b981' : 'var(--c1)',
      }}
    >
      <div className="flex items-center gap-2.5 min-w-0 max-w-[260px]">
        <div
          className="w-8 h-8 rounded-lg flex items-center justify-center shrink-0 text-white"
          style={{ background: doneTarget ? '#10b981' : 'var(--c1)' }}
        >
          <Timer className="w-4 h-4" />
        </div>
        <div className="min-w-0">
          <div className="text-[10.5px] font-semibold uppercase tracking-wider text-[var(--text-muted)]">
            {error ?? (doneTarget ? 'Sesja ukończona' : running ? 'Tryb skupienia' : 'Wstrzymano')}
          </div>
          <div className="text-[13px] font-semibold text-[var(--text)] truncate" title={focus.cardTitle}>
            {focus.cardTitle}
          </div>
        </div>
      </div>

      {/* Mode pills */}
      <div className="flex items-center gap-1 bg-[var(--surface-2)] p-0.5 rounded-lg border border-[var(--border-subtle)] text-[11px]">
        {(
          [
            ['pomodoro25', '25m'],
            ['deep50', '50m'],
            ['stopwatch', 'Stoper'],
          ] as [FocusMode, string][]
        ).map(([m, label]) => (
          <button
            key={m}
            onClick={() => api.setFocusMode(m)}
            className={`px-2 py-1 rounded-md font-medium cursor-pointer transition ${
              mode === m
                ? 'bg-[var(--surface-active)] text-[var(--text)]'
                : 'text-[var(--text-muted)] hover:text-[var(--text)]'
            }`}
          >
            {label}
          </button>
        ))}
      </div>

      {/* Live timer clock */}
      <div className="font-mono tabular-nums text-[20px] font-bold text-[var(--text)] min-w-[74px] text-center">
        {mode === 'stopwatch' ? fmtClock(elapsed) : fmtClock(remaining)}
      </div>

      {/* Controls */}
      <div className="flex items-center gap-1.5">
        <button
          onClick={() => api.toggleFocus()}
          className="pd-btn px-2.5 py-1.5 rounded-lg text-[12px] flex items-center gap-1 cursor-pointer"
          title={running ? 'Pauza' : 'Wznów'}
        >
          {running ? <Pause className="w-3.5 h-3.5" /> : <Play className="w-3.5 h-3.5" />}
        </button>

        <button
          onClick={handleSave}
          disabled={saving}
          className="px-3 py-1.5 rounded-lg accent-bg text-white text-[12px] font-semibold flex items-center gap-1.5 cursor-pointer disabled:opacity-50"
          title="Zakończ i dopisz czas do karty Kanban"
        >
          <Check className="w-3.5 h-3.5" />
          Zapisz ({fmtClock(elapsed)})
        </button>

        <button
          onClick={() => api.finishFocus(false)}
          className="p-1.5 rounded-lg text-[var(--text-muted)] hover:text-[var(--text)] hover:bg-[var(--surface-hover)] cursor-pointer"
          title="Anuluj bez zapisywania"
        >
          <X className="w-4 h-4" />
        </button>
      </div>
    </div>
  );
};
