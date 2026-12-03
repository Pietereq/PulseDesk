import React, { useEffect, useState } from 'react';
import { Clock, Edit3, Flame, History, X } from 'lucide-react';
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
      <div className="fixed inset-0 z-50 bg-black/70 backdrop-blur-sm flex items-center justify-center p-4">
        <div className="glass-card p-8 text-[#8b95b0]">Ładowanie szczegółów aplikacji...</div>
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
      className="fixed inset-0 z-50 bg-black/75 backdrop-blur-md flex items-center justify-center p-5"
      onClick={onClose}
    >
      <div
        className="w-full max-w-4xl max-h-[88vh] overflow-y-auto glass-card p-6 flex flex-col gap-5 border border-white/15"
        style={{ background: 'rgba(13, 17, 26, 0.96)' }}
        onClick={(e) => e.stopPropagation()}
      >
        {/* Header */}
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
                    className="px-2.5 py-1 rounded-lg bg-white/10 border border-white/20 text-white font-bold text-lg outline-none"
                    autoFocus
                  />
                  <button
                    onClick={handleRename}
                    className="px-3 py-1 rounded-lg accent-bg text-white text-xs font-semibold cursor-pointer"
                  >
                    Zapisz
                  </button>
                </div>
              ) : (
                <div className="flex items-center gap-2">
                  <h2 className="text-xl font-bold text-white truncate">{app.displayName}</h2>
                  <button
                    onClick={() => setEditingName(true)}
                    className="p-1 text-[#8b95b0] hover:text-white cursor-pointer"
                    title="Zmień nazwę wyświetlaną"
                  >
                    <Edit3 className="w-3.5 h-3.5" />
                  </button>
                </div>
              )}

              <div className="flex flex-wrap items-center gap-2 mt-1 text-xs text-[#8b95b0]">
                <span
                  className="px-2 py-0.5 rounded-md font-semibold"
                  style={{ background: badge.bg, color: badge.text }}
                >
                  {badge.label}
                </span>
                <span className="font-mono">{app.exeName}</span>
                <select
                  value={app.categoryId}
                  onChange={(e) => handleCatChange(Number(e.target.value))}
                  className="px-2 py-0.5 rounded-md bg-white/[0.06] border border-white/15 text-white outline-none cursor-pointer"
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

          <button
            onClick={onClose}
            className="p-2 rounded-xl bg-white/[0.06] hover:bg-white/[0.12] text-[#cbd5e1] cursor-pointer"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        {/* KPIs: Range vs All-Time */}
        <div className="grid grid-cols-2 sm:grid-cols-4 gap-3">
          <div className="glass-card p-3.5">
            <div className="text-[11px] text-[#8b95b0] flex items-center gap-1.5">
              <Flame className="w-3.5 h-3.5" style={{ color: 'var(--c1)' }} />
              Łącznie (od początku)
            </div>
            <div className="text-xl font-bold text-white mt-1">
              {formatDuration(app.allTimeSeconds)}
            </div>
          </div>
          <div className="glass-card p-3.5">
            <div className="text-[11px] text-[#8b95b0] flex items-center gap-1.5">
              <Clock className="w-3.5 h-3.5 text-emerald-400" />
              W wybranym zakresie
            </div>
            <div className="text-xl font-bold text-white mt-1">
              {formatDuration(app.rangeSeconds)}
            </div>
          </div>
          <div className="glass-card p-3.5">
            <div className="text-[11px] text-[#8b95b0]">Sesje / Średnia</div>
            <div className="text-xl font-bold text-white mt-1">
              {app.sessionCount}{' '}
              <span className="text-xs font-normal text-[#8b95b0]">
                (śr. {formatDuration(app.avgSessionSeconds)})
              </span>
            </div>
          </div>
          <div className="glass-card p-3.5">
            <div className="text-[11px] text-[#8b95b0]">Najdłuższa sesja</div>
            <div className="text-xl font-bold text-white mt-1">
              {formatDuration(app.longestSessionSeconds)}
            </div>
          </div>
        </div>

        {/* Time of Day Pattern for this specific app */}
        <TimeOfDayChart data={detail.timeOfDay} compact />

        {/* Recent sessions */}
        <div className="glass-card p-4">
          <div className="flex items-center gap-2 mb-3">
            <History className="w-4 h-4 text-[#8b95b0]" />
            <h4 className="text-sm font-bold text-white">Ostatnie sesje</h4>
          </div>
          <div className="max-h-56 overflow-y-auto divide-y divide-white/[0.06]">
            {detail.recentSessions.map((s) => (
              <div key={s.id} className="py-2 flex items-center justify-between gap-3 text-xs">
                <div className="min-w-0 flex-1">
                  <div className="text-[#e2e8f0] truncate">{s.windowTitle || app.displayName}</div>
                  <div className="text-[#64748b] font-mono text-[11px]">
                    {new Date(s.startTs * 1000).toLocaleDateString('pl-PL')} •{' '}
                    {formatTimeClock(s.startTs)}–{formatTimeClock(s.endTs)}
                  </div>
                </div>
                <div className="font-bold text-white shrink-0">{formatDuration(s.durationSec)}</div>
              </div>
            ))}
          </div>
        </div>
      </div>
    </div>
  );
};
