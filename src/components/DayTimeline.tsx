import React, { useMemo, useState } from 'react';
import { Maximize2 } from 'lucide-react';
import type { Category, SessionItem } from '../types';
import { formatDuration, formatTimeClock, sourceBadgeMeta } from '../lib/format';
import { AppAvatar } from './AppAvatar';

interface Props {
  date: string;
  sessions: SessionItem[];
  categories: Category[];
  onChangeAppCategory: (appId: number, categoryId: number) => void;
  onSelectApp?: (appId: number) => void;
}

export const DayTimeline: React.FC<Props> = ({
  date,
  sessions,
  categories,
  onChangeAppCategory,
  onSelectApp,
}) => {
  const [hovered, setHovered] = useState<SessionItem | null>(null);
  const [catFilter, setCatFilter] = useState<number | 'all'>('all');

  const dayStartSec = useMemo(() => {
    const [y, m, d] = date.split('-').map(Number);
    return Math.floor(new Date(y, m - 1, d, 0, 0, 0).getTime() / 1000);
  }, [date]);

  const filtered = useMemo(
    () => (catFilter === 'all' ? sessions : sessions.filter((s) => s.categoryId === catFilter)),
    [sessions, catFilter]
  );

  const totalSec = useMemo(() => filtered.reduce((acc, s) => acc + s.durationSec, 0), [filtered]);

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
                ? `${hovered.displayName} • ${formatTimeClock(hovered.startTs)}–${formatTimeClock(hovered.endTs)} (${formatDuration(hovered.durationSec)})${hovered.windowTitle ? ` — ${hovered.windowTitle}` : ''}`
                : `Łącznie w widoku: ${formatDuration(totalSec)} (${filtered.length} sesji)`}
            </p>
          </div>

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

        <div className="relative h-11 rounded-lg bg-[var(--surface-subtle)] border border-[var(--border)] overflow-hidden">
          {Array.from({ length: 24 }, (_, h) => (
            <div
              key={h}
              className="absolute top-0 bottom-0 border-l border-[var(--border-subtle)] pointer-events-none"
              style={{ left: `${(h / 24) * 100}%` }}
            />
          ))}

          {filtered.map((s) => {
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
                  opacity: hovered && hovered.id !== s.id ? 0.5 : 0.92,
                }}
              />
            );
          })}
        </div>

        <div className="flex justify-between text-[10px] text-[var(--text-muted)] px-0.5 select-none tabular-nums">
          {[0, 3, 6, 9, 12, 15, 18, 21, 24].map((h) => (
            <span key={h}>{String(h).padStart(2, '0')}:00</span>
          ))}
        </div>
      </div>

      <div className="pd-card p-5">
        <h4 className="text-[14px] font-semibold text-[var(--text)] mb-3">
          Szczegółowa historia sesji
        </h4>
        {filtered.length === 0 ? (
          <div className="py-10 text-center text-[var(--text-muted)] text-sm">
            Brak zarejestrowanych sesji tego dnia.
          </div>
        ) : (
          <div className="flex flex-col divide-y divide-[var(--border-subtle)] max-h-[460px] overflow-y-auto pr-1">
            {[...filtered].reverse().map((s) => {
              const badge = sourceBadgeMeta(s.source);
              return (
                <div
                  key={s.id}
                  className="py-2.5 flex items-center justify-between gap-3 hover:bg-[var(--surface-hover)] px-2 rounded-lg transition"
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
                      </div>
                      <div className="text-[11.5px] text-[var(--text-muted)] truncate mt-0.5">
                        {s.windowTitle || s.exeName}
                      </div>
                    </div>
                  </div>

                  <div className="flex items-center gap-3 shrink-0">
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

                    <div className="text-right min-w-[96px] tabular-nums">
                      <div className="text-[13px] font-semibold text-[var(--text)]">
                        {formatDuration(s.durationSec)}
                      </div>
                      <div className="text-[11px] text-[var(--text-muted)] font-mono">
                        {formatTimeClock(s.startTs)}–{formatTimeClock(s.endTs)}
                      </div>
                    </div>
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
