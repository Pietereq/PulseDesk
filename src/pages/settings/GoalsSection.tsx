import React, { useState } from 'react';
import { Flame, Plus, Target, Trash2 } from 'lucide-react';
import { api } from '../../lib/api';
import type { TabProps } from './shared';

export const GoalsSection: React.FC<TabProps> = ({
  goals,
  apps,
  showToast,
  onCategoriesChanged,
}) => {
  const [goalLabel, setGoalLabel] = useState('');
  const [goalTargetKey, setGoalTargetKey] = useState('group|productivity');
  const [goalKind, setGoalKind] = useState<'min_daily' | 'max_daily'>('min_daily');
  const [goalMinutes, setGoalMinutes] = useState(120);
  const [goalNotify, setGoalNotify] = useState(false);

  // Gry na górze, bo to im najczęściej ustawia się limit
  const targets = [...apps].sort(
    (a, b) =>
      Number(b.groupType === 'gaming') - Number(a.groupType === 'gaming') ||
      b.allTimeSeconds - a.allTimeSeconds
  );

  const handleAddGoal = async () => {
    // Wartość listy ma postać „rodzaj|klucz”; klucze aplikacji same zawierają dwukropki
    const cut = goalTargetKey.indexOf('|');
    const targetType = goalTargetKey.slice(0, cut);
    const targetKey = goalTargetKey.slice(cut + 1);
    const appName = apps.find((a) => targetType === 'app' && a.appKey === targetKey)?.displayName;
    const lbl =
      goalLabel.trim() || appName || (goalKind === 'min_daily' ? 'Nowy cel dzienny' : 'Nowy limit dzienny');
    await api.upsertGoal({
      targetType,
      targetKey,
      label: lbl,
      goalKind,
      minutesPerDay: goalMinutes,
      enabled: true,
      notifyOnReach: goalNotify,
    });
    setGoalLabel('');
    await onCategoriesChanged();
    showToast('Dodano cel dzienny.');
  };
  return (
    <section className="pd-card p-5 flex flex-col gap-4">
      <div className="flex items-center gap-2.5">
        <Target className="w-5 h-5" style={{ color: 'var(--c1)' }} />
        <div>
          <h3 className="text-[15px] font-semibold text-[var(--text)]">
            Dzienne cele, limity czasu i passy (Streaks)
          </h3>
          <p className="text-xs text-[var(--text-muted)]">
            Limit uprzedza 10 min przed końcem. Limit konkretnej gry działa też w pełnym ekranie.
          </p>
        </div>
      </div>

      <div className="flex flex-col gap-2">
        {goals.map((g) => (
          <div
            key={g.id}
            className="p-3 rounded-lg bg-[var(--surface-subtle)] border border-[var(--border-subtle)] flex flex-wrap items-center justify-between gap-3 text-xs"
          >
            <div className="flex items-center gap-3 min-w-0 flex-1">
              <input
                type="checkbox"
                checked={g.enabled}
                onChange={async (e) => {
                  await api.upsertGoal({
                    id: g.id,
                    targetType: g.targetType,
                    targetKey: g.targetKey,
                    label: g.label,
                    goalKind: g.goalKind,
                    minutesPerDay: g.minutesPerDay,
                    enabled: e.target.checked,
                    notifyOnReach: g.notifyOnReach,
                  });
                  await onCategoriesChanged();
                }}
                className="accent-[var(--c1)] w-4 h-4"
              />
              <div className="min-w-0">
                <div className="font-semibold text-[var(--text)] flex items-center gap-2">
                  <span>{g.label}</span>
                  <span className="text-[10px] px-1.5 py-0.5 rounded bg-[var(--surface)] border border-[var(--border-subtle)] text-[var(--text-muted)]">
                    {g.goalKind === 'max_daily' ? 'Limit Max' : 'Cel Min'} • {g.targetType === 'app' ? 'aplikacja' : g.targetKey}
                  </span>
                  {g.streakDays > 0 && (
                    <span className="inline-flex items-center gap-0.5 text-amber-500 text-[10.5px]">
                      <Flame className="w-3 h-3" /> {g.streakDays}d
                    </span>
                  )}
                </div>
              </div>
            </div>

            <div className="flex items-center gap-2.5">
              {g.goalKind === 'max_daily' && (
                <label className="inline-flex items-center gap-1.5 text-[11px] text-[var(--text-muted)] cursor-pointer">
                  <input
                    type="checkbox"
                    checked={g.notifyOnReach}
                    onChange={async (e) => {
                      await api.upsertGoal({
                        id: g.id,
                        targetType: g.targetType,
                        targetKey: g.targetKey,
                        label: g.label,
                        goalKind: g.goalKind,
                        minutesPerDay: g.minutesPerDay,
                        enabled: g.enabled,
                        notifyOnReach: e.target.checked,
                      });
                      await onCategoriesChanged();
                    }}
                    className="accent-[var(--c1)]"
                  />
                  Powiadom
                </label>
              )}

              <input
                type="number"
                min={5}
                max={720}
                defaultValue={g.minutesPerDay}
                onBlur={async (e) => {
                  const mins = Math.max(5, Number(e.target.value) || 60);
                  await api.upsertGoal({
                    id: g.id,
                    targetType: g.targetType,
                    targetKey: g.targetKey,
                    label: g.label,
                    goalKind: g.goalKind,
                    minutesPerDay: mins,
                    enabled: g.enabled,
                    notifyOnReach: g.notifyOnReach,
                  });
                  await onCategoriesChanged();
                }}
                className="pd-input w-16 px-2 py-1 rounded text-center tabular-nums"
              />
              <span className="text-[11px] text-[var(--text-muted)]">min/d</span>
              <button
                onClick={async () => {
                  await api.deleteGoal(g.id);
                  await onCategoriesChanged();
                  showToast('Usunięto cel.');
                }}
                className="p-1 text-[var(--text-muted)] hover:text-rose-500 cursor-pointer"
              >
                <Trash2 className="w-3.5 h-3.5" />
              </button>
            </div>
          </div>
        ))}

        <div className="grid grid-cols-1 sm:grid-cols-12 gap-2 pt-2">
          <input
            value={goalLabel}
            onChange={(e) => setGoalLabel(e.target.value)}
            placeholder="Nazwa celu (np. Min. 2h pracy, Limit gier)"
            className="pd-input sm:col-span-4 px-3 py-2 rounded-lg text-xs"
          />
          <select
            value={goalTargetKey}
            onChange={(e) => setGoalTargetKey(e.target.value)}
            className="pd-input sm:col-span-2 px-2 py-2 rounded-lg text-xs"
          >
            <optgroup label="Grupy">
              <option value="group|productivity">Produktywność</option>
              <option value="group|gaming">Gry</option>
              <option value="group|entertainment">Rozrywka</option>
              <option value="group|apps">Aplikacje</option>
            </optgroup>
            <optgroup label="Konkretna gra lub aplikacja">
              {targets.map((a) => (
                <option key={a.appId} value={`app|${a.appKey}`}>
                  {a.displayName}
                </option>
              ))}
            </optgroup>
          </select>
          <select
            value={goalKind}
            onChange={(e) => {
              const next = e.target.value as 'min_daily' | 'max_daily';
              setGoalKind(next);
              setGoalNotify(next === 'max_daily');
            }}
            className="pd-input sm:col-span-2 px-2 py-2 rounded-lg text-xs"
          >
            <option value="min_daily">Cel Min</option>
            <option value="max_daily">Limit Max</option>
          </select>
          <input
            type="number"
            min={5}
            max={720}
            value={goalMinutes}
            onChange={(e) => setGoalMinutes(Number(e.target.value) || 60)}
            className="pd-input sm:col-span-2 px-2 py-2 rounded-lg text-xs text-center tabular-nums"
          />
          <button
            onClick={handleAddGoal}
            className="sm:col-span-2 px-3 py-2 rounded-lg accent-pill text-xs font-semibold flex items-center justify-center gap-1 cursor-pointer"
          >
            <Plus className="w-3.5 h-3.5" /> Dodaj cel
          </button>
        </div>
      </div>
    </section>
  );
};
