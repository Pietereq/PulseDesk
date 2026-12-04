import React, { useEffect, useState } from 'react';
import { ChevronLeft, ChevronRight, Plus, X } from 'lucide-react';
import { api } from '../lib/api';
import type { AppStatsRow, Category, SessionItem } from '../types';
import { addDaysIso, formatDateFull, todayIso } from '../lib/format';
import { DayTimeline } from '../components/DayTimeline';

interface Props {
  date: string;
  onChangeDate: (date: string) => void;
  categories: Category[];
  apps: AppStatsRow[];
  onSelectApp: (appId: number) => void;
  onDataChanged: () => void;
}

export const TimelinePage: React.FC<Props> = ({
  date,
  onChangeDate,
  categories,
  apps,
  onSelectApp,
  onDataChanged,
}) => {
  const [sessions, setSessions] = useState<SessionItem[]>([]);
  const [manualOpen, setManualOpen] = useState(false);
  const [manualAppId, setManualAppId] = useState<number>(0);
  const [manualStartTime, setManualStartTime] = useState('12:00');
  const [manualDurationMin, setManualDurationMin] = useState(30);
  const [manualTitle, setManualTitle] = useState('');
  const [savingManual, setSavingManual] = useState(false);

  const today = todayIso();

  const load = async () => {
    const res = await api.getDayTimeline(date);
    setSessions(res);
  };

  useEffect(() => {
    load();
  }, [date]);

  useEffect(() => {
    if (apps.length > 0 && manualAppId === 0) {
      setManualAppId(apps[0].appId);
    }
  }, [apps, manualAppId]);

  const handleChangeCategory = async (appId: number, categoryId: number) => {
    await api.setAppCategory(appId, categoryId);
    await load();
    onDataChanged();
  };

  const handleDeleteSession = async (sessionId: number) => {
    await api.deleteSession(sessionId);
    await load();
    onDataChanged();
  };

  const handleUpdateSessionDuration = async (sessionId: number, newDurationSec: number) => {
    await api.updateSessionDuration(sessionId, newDurationSec);
    await load();
    onDataChanged();
  };

  const handleAddManual = async () => {
    if (!manualAppId || savingManual) return;
    setSavingManual(true);
    try {
      const [y, m, d] = date.split('-').map(Number);
      const [hh, mm] = manualStartTime.split(':').map(Number);
      const startTs = Math.floor(new Date(y, m - 1, d, hh || 12, mm || 0, 0).getTime() / 1000);
      await api.addManualSession({
        appId: manualAppId,
        windowTitle: manualTitle.trim() || 'Sesja dodana ręcznie',
        startTs,
        durationSec: Math.max(1, manualDurationMin) * 60,
      });
      setManualOpen(false);
      setManualTitle('');
      await load();
      onDataChanged();
    } finally {
      setSavingManual(false);
    }
  };

  return (
    <div className="flex flex-col gap-4">
      <div className="pd-card p-4 flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 className="text-[15px] font-semibold text-[var(--text)] capitalize">
            {formatDateFull(date)}
          </h2>
          <p className="text-xs text-[var(--text-muted)]">
            Przegląd wszystkich sesji godzina po godzinie • Skróty: ← / → zmienią dzień
          </p>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          <button
            onClick={() => setManualOpen(true)}
            className="px-3 py-1.5 rounded-lg accent-bg text-white text-xs font-semibold inline-flex items-center gap-1.5 cursor-pointer"
          >
            <Plus className="w-3.5 h-3.5" />
            Dodaj sesję ręcznie
          </button>

          <button
            onClick={() => onChangeDate(addDaysIso(date, -1))}
            className="pd-btn p-2 rounded-lg cursor-pointer"
            title="Poprzedni dzień (←)"
          >
            <ChevronLeft className="w-4 h-4" />
          </button>

          <input
            type="date"
            value={date}
            max={today}
            onChange={(e) => e.target.value && onChangeDate(e.target.value)}
            className="pd-input px-3 py-1.5 rounded-lg text-xs font-medium tabular-nums cursor-pointer"
          />

          <button
            onClick={() => date < today && onChangeDate(addDaysIso(date, 1))}
            disabled={date >= today}
            className="pd-btn p-2 rounded-lg disabled:opacity-40 cursor-pointer"
            title="Następny dzień (→)"
          >
            <ChevronRight className="w-4 h-4" />
          </button>

          {date !== today && (
            <button
              onClick={() => onChangeDate(today)}
              className="px-3 py-1.5 rounded-lg accent-pill text-xs font-semibold cursor-pointer"
            >
              Dzisiaj
            </button>
          )}
        </div>
      </div>

      <DayTimeline
        date={date}
        sessions={sessions}
        categories={categories}
        onChangeAppCategory={handleChangeCategory}
        onDeleteSession={handleDeleteSession}
        onUpdateSessionDuration={handleUpdateSessionDuration}
        onSelectApp={onSelectApp}
      />

      {manualOpen && (
        <div
          className="fixed inset-0 z-50 bg-black/65 backdrop-blur-sm flex items-center justify-center p-4"
          onClick={() => setManualOpen(false)}
        >
          <div
            className="w-full max-w-md pd-card p-5 flex flex-col gap-4 shadow-2xl"
            style={{ background: 'var(--modal-bg)', borderColor: 'var(--border-strong)' }}
            onClick={(e) => e.stopPropagation()}
          >
            <div className="flex items-center justify-between">
              <h3 className="text-[15px] font-bold text-[var(--text)]">
                Dodaj sesję ręcznie ({date})
              </h3>
              <button
                onClick={() => setManualOpen(false)}
                className="pd-btn p-1.5 rounded-lg cursor-pointer"
              >
                <X className="w-4 h-4" />
              </button>
            </div>

            <div className="flex flex-col gap-3 text-xs">
              <div>
                <label className="text-[11px] text-[var(--text-muted)] block mb-1">
                  Aplikacja / Gra / Aktywność
                </label>
                <select
                  value={manualAppId}
                  onChange={(e) => setManualAppId(Number(e.target.value))}
                  className="pd-input w-full px-3 py-2 rounded-lg"
                >
                  {apps.map((a) => (
                    <option key={a.appId} value={a.appId}>
                      {a.displayName} ({a.categoryName})
                    </option>
                  ))}
                </select>
              </div>

              <div className="grid grid-cols-2 gap-3">
                <div>
                  <label className="text-[11px] text-[var(--text-muted)] block mb-1">
                    Godzina startu
                  </label>
                  <input
                    type="time"
                    value={manualStartTime}
                    onChange={(e) => setManualStartTime(e.target.value)}
                    className="pd-input w-full px-3 py-2 rounded-lg tabular-nums"
                  />
                </div>
                <div>
                  <label className="text-[11px] text-[var(--text-muted)] block mb-1">
                    Czas trwania (min)
                  </label>
                  <input
                    type="number"
                    min={1}
                    max={720}
                    value={manualDurationMin}
                    onChange={(e) => setManualDurationMin(Number(e.target.value) || 1)}
                    className="pd-input w-full px-3 py-2 rounded-lg tabular-nums"
                  />
                </div>
              </div>

              <div>
                <label className="text-[11px] text-[var(--text-muted)] block mb-1">
                  Notatka / tytuł sesji (opcjonalnie)
                </label>
                <input
                  value={manualTitle}
                  onChange={(e) => setManualTitle(e.target.value)}
                  placeholder="np. Spotkanie z klientem, Czytanie dokumentacji..."
                  className="pd-input w-full px-3 py-2 rounded-lg"
                />
              </div>
            </div>

            <div className="flex items-center justify-end gap-2 pt-2 border-t border-[var(--border-subtle)]">
              <button
                onClick={() => setManualOpen(false)}
                className="pd-btn px-3 py-1.5 rounded-lg text-xs cursor-pointer"
              >
                Anuluj
              </button>
              <button
                onClick={handleAddManual}
                disabled={savingManual || !manualAppId}
                className="px-4 py-1.5 rounded-lg accent-bg text-white text-xs font-semibold cursor-pointer disabled:opacity-50"
              >
                {savingManual ? 'Zapisywanie...' : 'Dodaj sesję'}
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
};
