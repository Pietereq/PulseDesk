import React, { useEffect, useMemo, useState } from 'react';
import { Clock, Edit3, EyeOff, FileText, Flame, GitMerge, History, Trash2, X } from 'lucide-react';
import { api } from '../lib/api';
import type { AppDetailResponse, AppStatsRow, Category, GoalItem } from '../types';
import { formatDuration, formatTimeClock, sourceBadgeMeta } from '../lib/format';
import { AppAvatar } from './AppAvatar';
import { AppLimitAndPrivacy } from './AppLimitAndPrivacy';
import { TimeOfDayChart } from './TimeOfDayChart';

interface Props {
  appId: number;
  allApps: AppStatsRow[];
  startDate: string;
  endDate: string;
  categories: Category[];
  goals: GoalItem[];
  onClose: () => void;
  onUpdated: () => void;
}

export const AppDetailModal: React.FC<Props> = ({
  appId,
  allApps,
  startDate,
  endDate,
  categories,
  goals,
  onClose,
  onUpdated,
}) => {
  const [detail, setDetail] = useState<AppDetailResponse | null>(null);
  const [editingName, setEditingName] = useState(false);
  const [nameInput, setNameInput] = useState('');
  const [mergeOpen, setMergeOpen] = useState(false);
  const [mergeTargetId, setMergeTargetId] = useState<number>(0);
  const [merging, setMerging] = useState(false);

  const load = async () => {
    const res = await api.getAppDetail(appId, startDate, endDate);
    setDetail(res);
    setNameInput(res.app.displayName);
  };

  useEffect(() => {
    load();
  }, [appId, startDate, endDate]);

  const mergeCandidates = useMemo(
    () =>
      allApps
        .filter((a) => a.appId !== appId)
        .sort((a, b) => b.allTimeSeconds - a.allTimeSeconds || a.displayName.localeCompare(b.displayName)),
    [allApps, appId]
  );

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

  const handleMerge = async () => {
    if (!mergeTargetId || merging) return;
    setMerging(true);
    try {
      await api.mergeApps(app.appId, mergeTargetId);
      onUpdated();
      onClose();
    } finally {
      setMerging(false);
    }
  };

  const handleDeleteSession = async (sessionId: number) => {
    await api.deleteSession(sessionId);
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
                    className="px-3 py-1 rounded-lg accent-bg text-white text-xs font-semibold cursor-pointer"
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
            {mergeCandidates.length > 0 && (
              <button
                onClick={() => {
                  setMergeOpen((o) => !o);
                  if (!mergeTargetId && mergeCandidates[0]) {
                    setMergeTargetId(mergeCandidates[0].appId);
                  }
                }}
                className="pd-btn px-2.5 py-1.5 rounded-lg text-xs font-medium inline-flex items-center gap-1.5 cursor-pointer"
                title="Scal wszystkie sesje tej aplikacji z inną (np. duplikat)"
              >
                <GitMerge className="w-3.5 h-3.5" />
                Scal duplikat
              </button>
            )}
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

        {/* Merge Duplicate Panel */}
        {mergeOpen && (
          <div className="p-3.5 rounded-lg bg-[var(--surface-subtle)] border border-[var(--border-strong)] flex flex-wrap items-center justify-between gap-3 text-xs">
            <div className="flex flex-col gap-0.5">
              <span className="font-semibold text-[var(--text)]">
                Przenieś wszystkie sesje z „{app.displayName}” do innej aplikacji:
              </span>
              <span className="text-[11px] text-[var(--text-muted)]">
                Po scaleniu ten wpis zostanie usunięty, a jego historia połączy się z wybraną aplikacją docelową.
              </span>
            </div>
            <div className="flex items-center gap-2">
              <select
                value={mergeTargetId}
                onChange={(e) => setMergeTargetId(Number(e.target.value))}
                className="pd-input px-2.5 py-1.5 rounded-lg max-w-[240px]"
              >
                {mergeCandidates.map((c) => (
                  <option key={c.appId} value={c.appId}>
                    {c.displayName} ({c.exeName})
                  </option>
                ))}
              </select>
              <button
                onClick={handleMerge}
                disabled={merging || !mergeTargetId}
                className="px-3 py-1.5 rounded-lg accent-bg text-white font-semibold cursor-pointer disabled:opacity-50"
              >
                {merging ? 'Scalanie...' : 'Scal teraz'}
              </button>
            </div>
          </div>
        )}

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

        <AppLimitAndPrivacy
          app={app}
          goals={goals}
          onChanged={async () => {
            await load();
            onUpdated();
          }}
        />

        {/* Top Window Titles / Projects Breakdown */}
        {detail.topTitles && detail.topTitles.length > 0 && (
          <div className="pd-card p-4 flex flex-col gap-2.5">
            <div className="flex items-center gap-2">
              <FileText className="w-4 h-4" style={{ color: 'var(--c1)' }} />
              <h4 className="text-sm font-semibold text-[var(--text)]">
                Top projekty / tytuły okien w zakresie
              </h4>
            </div>
            <div className="flex flex-col gap-2 tabular-nums">
              {detail.topTitles.map((t, idx) => (
                <div key={idx} className="flex flex-col gap-1">
                  <div className="flex items-center justify-between gap-3 text-xs">
                    <span className="text-[var(--text)] truncate" title={t.title}>
                      {t.title}
                    </span>
                    <span className="shrink-0 text-[var(--text-secondary)] font-semibold">
                      {formatDuration(t.seconds)}{' '}
                      <span className="text-[11px] font-normal text-[var(--text-muted)]">
                        ({t.percentage.toFixed(0)}% • {t.sessionCount} ses.)
                      </span>
                    </span>
                  </div>
                  <div className="h-1.5 w-full rounded-full bg-[var(--bar-track)] overflow-hidden">
                    <div
                      className="h-full rounded-full"
                      style={{
                        width: `${Math.max(2, t.percentage)}%`,
                        background: app.categoryColor,
                      }}
                    />
                  </div>
                </div>
              ))}
            </div>
          </div>
        )}

        <TimeOfDayChart data={detail.timeOfDay} compact />

        <div className="pd-card p-4">
          <div className="flex items-center gap-2 mb-3">
            <History className="w-4 h-4 text-[var(--text-muted)]" />
            <h4 className="text-sm font-semibold text-[var(--text)]">Ostatnie sesje</h4>
          </div>
          <div className="max-h-56 overflow-y-auto divide-y divide-[var(--border-subtle)]">
            {detail.recentSessions.map((s) => (
              <div
                key={s.id}
                className="py-2 flex items-center justify-between gap-3 text-xs group"
              >
                <div className="min-w-0 flex-1">
                  <div className="text-[var(--text)] truncate">
                    {s.windowTitle || app.displayName}
                  </div>
                  <div className="text-[var(--text-muted)] font-mono text-[11px] tabular-nums">
                    {new Date(s.startTs * 1000).toLocaleDateString('pl-PL')} •{' '}
                    {formatTimeClock(s.startTs)}–{formatTimeClock(s.endTs)}
                  </div>
                </div>
                <div className="flex items-center gap-2 shrink-0 tabular-nums">
                  <span className="font-semibold text-[var(--text)]">
                    {formatDuration(s.durationSec)}
                  </span>
                  <button
                    onClick={() => handleDeleteSession(s.id)}
                    title="Usuń tę sesję"
                    className="p-1 rounded text-[var(--text-muted)] hover:text-rose-500 opacity-50 group-hover:opacity-100 transition cursor-pointer"
                  >
                    <Trash2 className="w-3.5 h-3.5" />
                  </button>
                </div>
              </div>
            ))}
          </div>
        </div>
      </div>
    </div>
  );
};
