import React, { useEffect, useState } from 'react';
import { Clock, Edit3, EyeOff, Flame, History, X } from 'lucide-react';
import { api } from '../lib/api';
import type { AppDetailResponse, Category } from '../types';
import { formatDuration, formatTimeClock, sourceBadgeMeta } from '../lib/format';
import { AppAvatar } from './AppAvatar';
import { TimeOfDayChart } from './TimeOfDayChart';

interface Props {
  appId: number;
  startDate: string;
  endDate: string;
  categories: Category[];
  onClose: () => void;
  onUpdated: () => void;
}

export const AppDetailModal: React.FC<Props> = ({
  appId,
  startDate,
  endDate,
  categories,
  onClose,
  onUpdated,
}) => {
  const [detail, setDetail] = useState<AppDetailResponse | null>(null);
  const [editingName, setEditingName] = useState(false);
  const [nameInput, setNameInput] = useState('');

  const load = async () => {
    const res = await api.getAppDetail(appId, startDate, endDate);
    setDetail(res);
    setNameInput(res.app.displayName);
  };

  useEffect(() => {
    load();
  }, [appId, startDate, endDate]);

  if (!detail) {
    return (
      <div className="fixed inset-0 z-50 bg-black/60 backdrop-blur-sm flex items-center justify-center p-4">
        <div className="pd-card p-8 text-[var(--text-muted)]">Ładowanie szczegółów aplikacji...</div>
      </div>
    );
  }

  const { app } = detail;
  const badge = sourceBadgeMeta(app.source);

  const handleRename = async () => {
    if (!nameInput.trim()) return;
    await api.renameApp(app.appId, nameInput.trim());
    setEditingName(false);
    await load();
    onUpdated();
  };

  const handleCatChange = async (catId: number) => {
    await api.setAppCategory(app.appId, catId);
    await load();
    onUpdated();
  };

  return (
    <div
      className="fixed inset-0 z-50 bg-black/65 backdrop-blur-sm flex items-center justify-center p-5"
      onClick={onClose}
    >
      <div
        className="w-full max-w-4xl max-h-[88vh] overflow-y-auto pd-card p-6 flex flex-col gap-5 shadow-2xl"
        style={{ background: 'var(--modal-bg)', borderColor: 'var(--border-strong)' }}
        onClick={(e) => e.stopPropagation()}
      >
        <div className="flex items-start justify-between gap-4">
          <div className="flex items-center gap-4 min-w-0">
            <AppAvatar
              name={app.displayName}
              iconFile={app.iconFile}
              coverFile={app.coverFile}
              color={app.categoryColor}
              size="lg"
              preferCover
            />
            <div className="min-w-0">
              {editingName ? (
                <div className="flex items-center gap-2">
                  <input
                    value={nameInput}
                    onChange={(e) => setNameInput(e.target.value)}
                    onKeyDown={(e) => e.key === 'Enter' && handleRename()}
                    className="pd-input px-2.5 py-1 rounded-lg font-bold text-base"
                    autoFocus
                  />
                  <button
                    onClick={handleRename}
                    className="px-3 py-1 rounded-lg accent-bg text-xs font-semibold cursor-pointer"
                  >
                    Zapisz
                  </button>
                </div>
              ) : (
                <div className="flex items-center gap-2">
                  <h2 className="text-lg font-bold text-[var(--text)] truncate">
                    {app.displayName}
                  </h2>
                  <button
                    onClick={() => setEditingName(true)}
                    className="p-1 text-[var(--text-muted)] hover:text-[var(--text)] cursor-pointer"
                    title="Zmień nazwę wyświetlaną"
                  >
                    <Edit3 className="w-3.5 h-3.5" />
                  </button>
                </div>
              )}

              <div className="flex flex-wrap items-center gap-2 mt-1 text-xs text-[var(--text-muted)]">
                <span
                  className="px-2 py-0.5 rounded font-semibold"
                  style={{ background: badge.bg, color: badge.text }}
                >
                  {badge.label}
                </span>
                <span className="font-mono">{app.exeName}</span>
                <select
                  value={app.categoryId}
                  onChange={(e) => handleCatChange(Number(e.target.value))}
                  className="pd-input px-2 py-0.5 rounded text-xs cursor-pointer"
                >
                  {categories.map((c) => (
                    <option key={c.id} value={c.id}>
                      {c.name}
                    </option>
                  ))}
                </select>
              </div>
            </div>
          </div>

          <div className="flex items-center gap-2 shrink-0">
            <button
              onClick={async () => {
                await api.setAppIgnored(app.appId, true);
                onUpdated();
                onClose();
              }}
              className="pd-btn px-2.5 py-1.5 rounded-lg text-xs font-medium inline-flex items-center gap-1.5 hover:text-rose-500 cursor-pointer"
              title="Wyłącz z liczenia i ukryj w statystykach"
            >
              <EyeOff className="w-3.5 h-3.5" />
              Wyłącz z liczenia
            </button>
            <button onClick={onClose} className="pd-btn p-2 rounded-lg cursor-pointer">
              <X className="w-4 h-4" />
            </button>
          </div>
        </div>

        <div className="grid grid-cols-2 sm:grid-cols-4 gap-3 tabular-nums">
          <div className="pd-card p-3.5">
            <div className="text-[11px] text-[var(--text-muted)] flex items-center gap-1.5">
              <Flame className="w-3.5 h-3.5" style={{ color: 'var(--c1)' }} />
              Łącznie (od początku)
            </div>
            <div className="text-xl font-bold text-[var(--text)] mt-1">
              {formatDuration(app.allTimeSeconds)}
            </div>
          </div>
          <div className="pd-card p-3.5">
            <div className="text-[11px] text-[var(--text-muted)] flex items-center gap-1.5">
              <Clock className="w-3.5 h-3.5 text-emerald-500" />
              W wybranym zakresie
            </div>
            <div className="text-xl font-bold text-[var(--text)] mt-1">
              {formatDuration(app.rangeSeconds)}
            </div>
          </div>
          <div className="pd-card p-3.5">
            <div className="text-[11px] text-[var(--text-muted)]">Sesje / Średnia</div>
            <div className="text-xl font-bold text-[var(--text)] mt-1">
              {app.sessionCount}{' '}
              <span className="text-xs font-normal text-[var(--text-muted)]">
                (śr. {formatDuration(app.avgSessionSeconds)})
              </span>
            </div>
          </div>
          <div className="pd-card p-3.5">
            <div className="text-[11px] text-[var(--text-muted)]">Najdłuższa sesja</div>
            <div className="text-xl font-bold text-[var(--text)] mt-1">
              {formatDuration(app.longestSessionSeconds)}
            </div>
          </div>
        </div>

        <TimeOfDayChart data={detail.timeOfDay} compact />

        <div className="pd-card p-4">
          <div className="flex items-center gap-2 mb-3">
            <History className="w-4 h-4 text-[var(--text-muted)]" />
            <h4 className="text-sm font-semibold text-[var(--text)]">Ostatnie sesje</h4>
          </div>
          <div className="max-h-56 overflow-y-auto divide-y divide-[var(--border-subtle)]">
            {detail.recentSessions.map((s) => (
              <div key={s.id} className="py-2 flex items-center justify-between gap-3 text-xs">
                <div className="min-w-0 flex-1">
                  <div className="text-[var(--text)] truncate">
                    {s.windowTitle || app.displayName}
                  </div>
                  <div className="text-[var(--text-muted)] font-mono text-[11px] tabular-nums">
                    {new Date(s.startTs * 1000).toLocaleDateString('pl-PL')} •{' '}
                    {formatTimeClock(s.startTs)}–{formatTimeClock(s.endTs)}
                  </div>
                </div>
                <div className="font-semibold text-[var(--text)] shrink-0 tabular-nums">
                  {formatDuration(s.durationSec)}
                </div>
              </div>
            ))}
          </div>
        </div>
      </div>
    </div>
  );
};
