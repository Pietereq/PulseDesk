import React, { useMemo, useState } from 'react';
import { Check, Edit2, Maximize2, Trash2, X } from 'lucide-react';
import type { Category, SessionItem } from '../types';
import { formatDuration, formatTimeClock, sourceBadgeMeta } from '../lib/format';
import { AppAvatar } from './AppAvatar';

interface Props {
  date: string;
  sessions: SessionItem[];
  categories: Category[];
  onChangeAppCategory: (appId: number, categoryId: number) => void;
  onDeleteSession?: (sessionId: number) => Promise<void>;
  onUpdateSessionDuration?: (sessionId: number, newDurationSec: number) => Promise<void>;
  onSelectApp?: (appId: number) => void;
}

export const DayTimeline: React.FC<Props> = ({
  date,
  sessions,
  categories,
  onChangeAppCategory,
  onDeleteSession,
  onUpdateSessionDuration,
  onSelectApp,
}) => {
  const [hovered, setHovered] = useState<SessionItem | null>(null);
  const [catFilter, setCatFilter] = useState<number | 'all'>('all');
  const [hideMicro, setHideMicro] = useState(true);
  const [showBackground, setShowBackground] = useState(true);
  const [editingDurId, setEditingDurId] = useState<number | null>(null);
  const [draftMins, setDraftMins] = useState<number>(1);

  const dayStartSec = useMemo(() => {
    const [y, m, d] = date.split('-').map(Number);
    return Math.floor(new Date(y, m - 1, d, 0, 0, 0).getTime() / 1000);
  }, [date]);

  const microCount = useMemo(
    () => sessions.filter((s) => !s.isBackground && s.durationSec < 15).length,
    [sessions]
  );

  const bgCount = useMemo(() => sessions.filter((s) => s.isBackground).length, [sessions]);

  const filtered = useMemo(
    () =>
      sessions.filter((s) => {
        if (catFilter !== 'all' && s.categoryId !== catFilter) return false;
        if (hideMicro && !s.isBackground && s.durationSec < 15) return false;
        if (!showBackground && s.isBackground) return false;
        return true;
      }),
    [sessions, catFilter, hideMicro, showBackground]
  );

  const foregroundSessions = useMemo(() => filtered.filter((s) => !s.isBackground), [filtered]);
  const backgroundSessions = useMemo(() => filtered.filter((s) => s.isBackground), [filtered]);

  const totalSec = useMemo(
    () => foregroundSessions.reduce((acc, s) => acc + s.durationSec, 0),
    [foregroundSessions]
  );

  const startEditDuration = (s: SessionItem) => {
    setEditingDurId(s.id);
    setDraftMins(Math.max(1, Math.round(s.durationSec / 60)));
  };

  const commitDuration = async (sessionId: number) => {
    if (!onUpdateSessionDuration) return;
    await onUpdateSessionDuration(sessionId, Math.max(1, draftMins) * 60);
    setEditingDurId(null);
  };

  return (
    <div className="flex flex-col gap-4">
      <div className="pd-card p-5 flex flex-col gap-3">
        <div className="flex items-center justify-between flex-wrap gap-2">
          <div>
            <h3 className="text-[14.5px] font-semibold text-[var(--text)]">
              Oś czasu dnia (00:00 – 24:00)
            </h3>
            <p className="text-[12px] text-[var(--text-muted)] tabular-nums">
              {hovered
                ? `${hovered.displayName}${hovered.isBackground ? ' [Przed startem]' : ''} • ${formatTimeClock(hovered.startTs)}–${formatTimeClock(hovered.endTs)} (${formatDuration(hovered.durationSec)})${hovered.windowTitle ? ` — ${hovered.windowTitle}` : ''}`
                : `Aktywne w widoku: ${formatDuration(totalSec)} (${foregroundSessions.length} sesji${backgroundSessions.length > 0 ? ` + ${backgroundSessions.length} sprzed startu` : ''})`}
            </p>
          </div>

          <div className="flex flex-wrap items-center gap-2">
            <label className="inline-flex items-center gap-1.5 text-[11.5px] text-[var(--text-secondary)] cursor-pointer select-none px-2.5 py-1 rounded-lg bg-[var(--surface-subtle)] border border-[var(--border-subtle)]">
              <input
                type="checkbox"
                checked={hideMicro}
                onChange={(e) => setHideMicro(e.target.checked)}
                className="accent-[var(--c1)]"
              />
              Ukryj mikro-sesje (&lt;15s){microCount > 0 ? ` (${microCount})` : ''}
            </label>

            {bgCount > 0 && (
              <label className="inline-flex items-center gap-1.5 text-[11.5px] text-[var(--text-secondary)] cursor-pointer select-none px-2.5 py-1 rounded-lg bg-[var(--surface-subtle)] border border-[var(--border-subtle)]">
                <input
                  type="checkbox"
                  checked={showBackground}
                  onChange={(e) => setShowBackground(e.target.checked)}
                  className="accent-[var(--c1)]"
                />
                Pokaż sprzed startu ({bgCount})
              </label>
            )}

            <select
              value={catFilter}
              onChange={(e) => setCatFilter(e.target.value === 'all' ? 'all' : Number(e.target.value))}
              className="pd-input px-3 py-1.5 rounded-lg text-[12px] cursor-pointer"
            >
              <option value="all">Wszystkie kategorie</option>
              {categories.map((c) => (
                <option key={c.id} value={c.id}>
                  {c.name}
                </option>
              ))}
            </select>
          </div>
        </div>

        {/* Primary Foreground Track */}
        <div className="flex flex-col gap-1">
          <div className="relative h-11 rounded-lg bg-[var(--surface-subtle)] border border-[var(--border)] overflow-hidden">
            {Array.from({ length: 24 }, (_, h) => (
              <div
                key={h}
                className="absolute top-0 bottom-0 border-l border-[var(--border-subtle)] pointer-events-none"
                style={{ left: `${(h / 24) * 100}%` }}
              />
            ))}

            {foregroundSessions.map((s) => {
              const leftPct = Math.max(0, Math.min(100, ((s.startTs - dayStartSec) / 86400) * 100));
              const widthPct = Math.max(0.25, Math.min(100 - leftPct, (s.durationSec / 86400) * 100));
              return (
                <div
                  key={s.id}
                  onMouseEnter={() => setHovered(s)}
                  onMouseLeave={() => setHovered(null)}
                  onClick={() => onSelectApp?.(s.appId)}
                  className="absolute top-1.5 bottom-1.5 rounded-[4px] cursor-pointer transition-opacity hover:brightness-110"
                  style={{
                    left: `${leftPct}%`,
                    width: `${widthPct}%`,
                    background: s.categoryColor,
                    opacity: hovered && hovered.id !== s.id ? 0.45 : 0.94,
                  }}
                />
              );
            })}
          </div>

          {/* Secondary subtle bottom track for Pre-Startup / Background sessions */}
          {showBackground && backgroundSessions.length > 0 && (
            <div className="flex flex-col gap-0.5">
              <div className="text-[10px] text-[var(--text-muted)] px-0.5">
                Tor w tle (aplikacje uruchomione przed startem PulseDesk)
              </div>
              <div className="relative h-4 rounded-md bg-[var(--surface-subtle)] border border-[var(--border-subtle)] overflow-hidden">
                {Array.from({ length: 24 }, (_, h) => (
                  <div
                    key={h}
                    className="absolute top-0 bottom-0 border-l border-[var(--border-subtle)] pointer-events-none opacity-60"
                    style={{ left: `${(h / 24) * 100}%` }}
                  />
                ))}
                {backgroundSessions.map((s) => {
                  const leftPct = Math.max(0, Math.min(100, ((s.startTs - dayStartSec) / 86400) * 100));
                  const widthPct = Math.max(0.25, Math.min(100 - leftPct, (s.durationSec / 86400) * 100));
                  return (
                    <div
                      key={s.id}
                      onMouseEnter={() => setHovered(s)}
                      onMouseLeave={() => setHovered(null)}
                      onClick={() => onSelectApp?.(s.appId)}
                      className="absolute top-0.5 bottom-0.5 rounded-[3px] cursor-pointer transition-opacity hover:opacity-90"
                      style={{
                        left: `${leftPct}%`,
                        width: `${widthPct}%`,
                        background: s.categoryColor,
                        opacity: hovered && hovered.id === s.id ? 0.95 : 0.42,
                      }}
                    />
                  );
                })}
              </div>
            </div>
          )}
        </div>

        <div className="flex justify-between text-[10px] text-[var(--text-muted)] px-0.5 select-none tabular-nums">
          {[0, 3, 6, 9, 12, 15, 18, 21, 24].map((h) => (
            <span key={h}>{String(h).padStart(2, '0')}:00</span>
          ))}
        </div>
      </div>

      <div className="pd-card p-5">
        <div className="flex items-center justify-between mb-3">
          <h4 className="text-[14px] font-semibold text-[var(--text)]">
            Szczegółowa historia sesji
          </h4>
          <span className="text-[11px] text-[var(--text-muted)]">
            Kliknij ołówek, aby przyciąć czas sesji, lub kosz, aby ją usunąć
          </span>
        </div>
        {filtered.length === 0 ? (
          <div className="py-10 text-center text-[var(--text-muted)] text-sm">
            Brak zarejestrowanych sesji w tym widoku.
          </div>
        ) : (
          <div className="flex flex-col divide-y divide-[var(--border-subtle)] max-h-[480px] overflow-y-auto pr-1">
            {[...filtered].reverse().map((s) => {
              const badge = sourceBadgeMeta(s.source);
              const isEditing = editingDurId === s.id;
              return (
                <div
                  key={s.id}
                  className="py-2.5 flex items-center justify-between gap-3 hover:bg-[var(--surface-hover)] px-2 rounded-lg transition group"
                >
                  <div
                    className="flex items-center gap-3 min-w-0 flex-1 cursor-pointer"
                    onClick={() => onSelectApp?.(s.appId)}
                  >
                    <AppAvatar
                      name={s.displayName}
                      iconFile={s.iconFile}
                      coverFile={s.coverFile}
                      color={s.categoryColor}
                      size="sm"
                    />
                    <div className="min-w-0 flex-1">
                      <div className="flex items-center gap-2">
                        <span className="text-[13px] font-semibold text-[var(--text)] truncate">
                          {s.displayName}
                        </span>
                        <span
                          className="text-[10px] font-semibold px-1.5 py-0.5 rounded shrink-0"
                          style={{ background: badge.bg, color: badge.text }}
                        >
                          {badge.label}
                        </span>
                        {s.isFullscreen && (
                          <span title="Pełny ekran" className="text-[var(--text-muted)] inline-flex">
                            <Maximize2 className="w-3 h-3" />
                          </span>
                        )}
                        {s.isBackground && (
                          <span
                            title="Aplikacja uruchomiona przed startem PulseDesk"
                            className="text-[9.5px] font-medium px-1.5 py-0.5 rounded bg-[var(--surface-subtle)] border border-[var(--border)] text-[var(--text-muted)] shrink-0"
                          >
                            Przed startem
                          </span>
                        )}
                        {s.subContext === 'manual' && (
                          <span className="text-[9.5px] font-medium px-1.5 py-0.5 rounded bg-[var(--accent-soft)] border border-[var(--accent-border)] text-[var(--c1)] shrink-0">
                            Ręczna
                          </span>
                        )}
                      </div>
                      <div className="text-[11.5px] text-[var(--text-muted)] truncate mt-0.5">
                        {s.windowTitle || s.exeName}
                      </div>
                    </div>
                  </div>

                  <div className="flex items-center gap-2.5 shrink-0">
                    <select
                      value={s.categoryId}
                      onChange={(e) => onChangeAppCategory(s.appId, Number(e.target.value))}
                      className="pd-input px-2 py-1 rounded-md text-[11px] cursor-pointer"
                      style={{ borderLeft: `3px solid ${s.categoryColor}` }}
                    >
                      {categories.map((c) => (
                        <option key={c.id} value={c.id}>
                          {c.name}
                        </option>
                      ))}
                    </select>

                    {isEditing ? (
                      <div className="flex items-center gap-1 tabular-nums">
                        <input
                          type="number"
                          min={1}
                          max={1440}
                          value={draftMins}
                          onChange={(e) => setDraftMins(Number(e.target.value) || 1)}
                          onKeyDown={(e) => {
                            if (e.key === 'Enter') commitDuration(s.id);
                            if (e.key === 'Escape') setEditingDurId(null);
                          }}
                          className="pd-input w-16 px-2 py-1 rounded text-xs"
                          autoFocus
                        />
                        <span className="text-[11px] text-[var(--text-muted)]">m</span>
                        <button
                          onClick={() => commitDuration(s.id)}
                          className="p-1 rounded text-emerald-500 hover:bg-[var(--surface-subtle)] cursor-pointer"
                          title="Zapisz"
                        >
                          <Check className="w-3.5 h-3.5" />
                        </button>
                        <button
                          onClick={() => setEditingDurId(null)}
                          className="p-1 rounded text-[var(--text-muted)] hover:text-[var(--text)] cursor-pointer"
                          title="Anuluj"
                        >
                          <X className="w-3.5 h-3.5" />
                        </button>
                      </div>
                    ) : (
                      <div className="text-right min-w-[92px] tabular-nums">
                        <div className="text-[13px] font-semibold text-[var(--text)]">
                          {formatDuration(s.durationSec)}
                        </div>
                        <div className="text-[11px] text-[var(--text-muted)] font-mono">
                          {formatTimeClock(s.startTs)}–{formatTimeClock(s.endTs)}
                        </div>
                      </div>
                    )}

                    {(onUpdateSessionDuration || onDeleteSession) && !isEditing && (
                      <div className="flex items-center gap-1 opacity-60 group-hover:opacity-100 transition">
                        {onUpdateSessionDuration && (
                          <button
                            onClick={() => startEditDuration(s)}
                            title="Przytnij / zmień czas trwania sesji"
                            className="p-1 rounded-md text-[var(--text-muted)] hover:text-[var(--text)] hover:bg-[var(--surface-subtle)] cursor-pointer"
                          >
                            <Edit2 className="w-3.5 h-3.5" />
                          </button>
                        )}
                        {onDeleteSession && (
                          <button
                            onClick={() => onDeleteSession(s.id)}
                            title="Usuń sesję"
                            className="p-1 rounded-md text-[var(--text-muted)] hover:text-rose-500 hover:bg-[var(--surface-subtle)] cursor-pointer"
                          >
                            <Trash2 className="w-3.5 h-3.5" />
                          </button>
                        )}
                      </div>
                    )}
                  </div>
                </div>
              );
            })}
          </div>
        )}
      </div>
    </div>
  );
};
