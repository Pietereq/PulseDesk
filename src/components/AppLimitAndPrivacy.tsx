import React, { useEffect, useState } from 'react';
import { api } from '../lib/api';
import { formatDuration } from '../lib/format';
import type { AppStatsRow, GoalItem } from '../types';

interface Props {
  app: AppStatsRow;
  goals: GoalItem[];
  onChanged: () => Promise<void>;
}

export const AppLimitAndPrivacy: React.FC<Props> = ({ app, goals, onChanged }) => {
  const limit = goals.find(
    (g) => g.targetType === 'app' && g.targetKey === app.appKey && g.goalKind === 'max_daily'
  );
  const [minutes, setMinutes] = useState(String(limit?.minutesPerDay ?? 60));
  const [confirmHide, setConfirmHide] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (limit) setMinutes(String(limit.minutesPerDay));
  }, [limit?.minutesPerDay]);

  const run = async (action: () => Promise<unknown>) => {
    setError(null);
    try {
      await action();
      await onChanged();
    } catch (e) {
      setError(String(e));
    }
  };

  const saveLimit = () =>
    run(() =>
      api.upsertGoal({
        id: limit?.id,
        targetType: 'app',
        targetKey: app.appKey,
        label: app.displayName,
        goalKind: 'max_daily',
        minutesPerDay: Math.min(1440, Math.max(5, Number(minutes) || 60)),
        enabled: true,
        notifyOnReach: true,
      })
    );

  return (
    <div className="grid grid-cols-1 sm:grid-cols-2 gap-3 text-xs">
      <div className="pd-card p-4 flex flex-col gap-2">
        <h4 className="text-sm font-semibold text-[var(--text)]">Dzienny limit</h4>
        <p className="text-[var(--text-muted)]">
          {limit
            ? `Dziś ${formatDuration(limit.todaySeconds)} z ${limit.minutesPerDay} min.`
            : 'Powiadomienie 10 min przed końcem i po przekroczeniu, także w pełnym ekranie.'}
        </p>
        <form
          className="flex items-center gap-2"
          onSubmit={(e) => {
            e.preventDefault();
            saveLimit();
          }}
        >
          <input
            type="number"
            min={5}
            max={1440}
            value={minutes}
            onChange={(e) => setMinutes(e.target.value)}
            aria-label="Limit w minutach na dzień"
            className="pd-input w-20 px-2 py-1.5 rounded-lg text-center tabular-nums"
          />
          <span className="text-[var(--text-muted)]">min dziennie</span>
          <button type="submit" className="ml-auto px-3 py-1.5 rounded-lg accent-pill font-semibold cursor-pointer">
            {limit ? 'Zmień' : 'Ustaw limit'}
          </button>
          {limit && (
            <button
              type="button"
              onClick={() => run(() => api.deleteGoal(limit.id))}
              className="pd-btn px-3 py-1.5 rounded-lg cursor-pointer"
            >
              Usuń
            </button>
          )}
        </form>
      </div>

      <div className="pd-card p-4 flex flex-col gap-2">
        <h4 className="text-sm font-semibold text-[var(--text)]">Prywatność</h4>
        <p className="text-[var(--text-muted)]">
          {app.hideTitles
            ? 'Tytuły okien tej aplikacji nie są zapisywane. Liczy się tylko czas.'
            : 'Tytuły okien tej aplikacji są zapisywane w historii.'}
        </p>
        {confirmHide ? (
          <div className="flex flex-wrap items-center gap-2">
            <span className="text-[var(--text)]">Skasować też zapisane tytuły? Nie da się tego cofnąć.</span>
            <button
              onClick={() => {
                setConfirmHide(false);
                run(() => api.setTitlesHidden(app.appId, true));
              }}
              className="px-3 py-1.5 rounded-lg bg-rose-600 hover:bg-rose-500 text-white font-semibold cursor-pointer"
            >
              Ukryj i skasuj
            </button>
            <button onClick={() => setConfirmHide(false)} className="pd-btn px-3 py-1.5 rounded-lg cursor-pointer">
              Anuluj
            </button>
          </div>
        ) : (
          <button
            onClick={() =>
              app.hideTitles ? run(() => api.setTitlesHidden(app.appId, false)) : setConfirmHide(true)
            }
            className="self-start pd-btn px-3 py-1.5 rounded-lg font-medium cursor-pointer"
          >
            {app.hideTitles ? 'Zapisuj tytuły ponownie' : 'Nie zapisuj tytułów'}
          </button>
        )}
      </div>
      {error && <p className="text-rose-500 sm:col-span-2">{error}</p>}
    </div>
  );
};
