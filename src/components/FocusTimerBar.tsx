import React, { useEffect, useState } from 'react';
import { Check, Pause, Play, Timer, X } from 'lucide-react';
import type { KanbanCard } from '../types';

export type FocusMode = 'pomodoro25' | 'deep50' | 'stopwatch';

interface Props {
  card: KanbanCard;
  onFinishAndSave: (cardId: number, elapsedSeconds: number) => Promise<void>;
  onCancel: () => void;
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

export const FocusTimerBar: React.FC<Props> = ({ card, onFinishAndSave, onCancel }) => {
  const [mode, setMode] = useState<FocusMode>('pomodoro25');
  const [running, setRunning] = useState(true);
  const [elapsed, setElapsed] = useState(0);
  const [saving, setSaving] = useState(false);

  const targetSec = mode === 'pomodoro25' ? 25 * 60 : mode === 'deep50' ? 50 * 60 : 0;
  const remaining = targetSec > 0 ? Math.max(0, targetSec - elapsed) : 0;
  const doneTarget = targetSec > 0 && elapsed >= targetSec;

  useEffect(() => {
    if (!running) return;
    const id = setInterval(() => {
      setElapsed((prev) => prev + 1);
    }, 1000);
    return () => clearInterval(id);
  }, [running]);

  const handleSave = async () => {
    if (saving) return;
    setSaving(true);
    try {
      await onFinishAndSave(card.id, Math.max(elapsed, 1));
    } finally {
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
            {doneTarget ? 'Sesja ukończona!' : running ? 'Tryb skupienia' : 'Wstrzymano'}
          </div>
          <div className="text-[13px] font-semibold text-[var(--text)] truncate" title={card.title}>
            {card.title}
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
            onClick={() => setMode(m)}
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
          onClick={() => setRunning((r) => !r)}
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
          onClick={onCancel}
          className="p-1.5 rounded-lg text-[var(--text-muted)] hover:text-[var(--text)] hover:bg-[var(--surface-hover)] cursor-pointer"
          title="Anuluj bez zapisywania"
        >
          <X className="w-4 h-4" />
        </button>
      </div>
    </div>
  );
};
