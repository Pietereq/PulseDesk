import React, { useEffect, useState } from 'react';
import { Bell, Clock, Plus, Trash2, Volume2 } from 'lucide-react';
import { api } from '../../lib/api';
import type { ReminderRule, WellnessStatus } from '../../types';
import type { TabProps } from './shared';

export const WellnessTab: React.FC<TabProps> = ({
  form,
  autoSave,
  showToast,
}) => {
  const [reminders, setReminders] = useState<ReminderRule[]>([]);
  const [intervalDrafts, setIntervalDrafts] = useState<Record<number, string>>({});
  const [wellnessStatus, setWellnessStatus] = useState<WellnessStatus | null>(null);
  const [remTitle, setRemTitle] = useState('');
  const [remMessage, setRemMessage] = useState('');
  const [remInterval, setRemInterval] = useState(45);

  const load = async () => {
    const rems = await api.listReminders();
    setReminders(rems);
    setIntervalDrafts(Object.fromEntries(rems.map((r) => [r.id, String(r.intervalMin)])));
  };

  useEffect(() => {
    load();
  }, []);

  // Poll live wellness countdown every second
  useEffect(() => {
    let active = true;
    const poll = () => {
      api.getWellnessStatus().then((ws) => {
        if (active) setWellnessStatus(ws);
      });
    };
    poll();
    const id = setInterval(poll, 1000);
    return () => {
      active = false;
      clearInterval(id);
    };
  }, []);

  const commitReminderInterval = async (r: ReminderRule, rawStr: string) => {
    const parsed = parseInt(rawStr, 10);
    const val = Number.isFinite(parsed) ? Math.max(1, Math.min(480, parsed)) : r.intervalMin;
    setIntervalDrafts((prev) => ({ ...prev, [r.id]: String(val) }));
    if (val === r.intervalMin) return;
    await api.upsertReminder({
      id: r.id,
      title: r.title,
      message: r.message,
      icon: r.icon,
      intervalMin: val,
      enabled: r.enabled,
    });
    await load();
    showToast(`Zapisano: „${r.title}” co ${val} min.`);
  };

  const handleAddReminder = async () => {
    if (!remTitle.trim()) return;
    await api.upsertReminder({
      title: remTitle.trim(),
      message: remMessage.trim() || 'Krótka przerwa na regenerację!',
      icon: 'bell',
      intervalMin: remInterval,
      enabled: true,
    });
    setRemTitle('');
    setRemMessage('');
    await load();
    showToast('Dodano przypomnienie.');
  };
  return (
    <section className="pd-card p-5 flex flex-col gap-4">
      <div className="flex items-center justify-between flex-wrap gap-3">
        <div className="flex items-center gap-2.5">
          <Bell className="w-5 h-5" style={{ color: 'var(--c1)' }} />
          <div>
            <h3 className="text-[15px] font-semibold text-[var(--text)]">
              Dyskretne przypomnienia (Wellness Pill Overlay)
            </h3>
            <p className="text-xs text-[var(--text-muted)]">
              Opcjonalna pigułka na górze ekranu (woda, przerwa dla oczu, rozciąganie)
            </p>
          </div>
        </div>

        <div className="flex items-center gap-2">
          <button
            onClick={() => api.testWellnessPill()}
            className="pd-btn px-3 py-1.5 rounded-lg text-xs font-medium cursor-pointer"
          >
            Przetestuj pigułkę
          </button>
          <label className="pd-btn inline-flex items-center gap-2 cursor-pointer px-3 py-1.5 rounded-lg text-xs font-medium">
            <input
              type="checkbox"
              checked={form.wellnessEnabled}
              onChange={(e) =>
                autoSave(
                  { wellnessEnabled: e.target.checked },
                  e.target.checked ? 'Włączono przypomnienia Wellness.' : 'Wyłączono przypomnienia.'
                )
              }
              className="accent-[var(--c1)] w-4 h-4"
            />
            <span>{form.wellnessEnabled ? 'Włączone' : 'Wyłączone'}</span>
          </label>
        </div>
      </div>

      <label className="inline-flex items-center gap-2 text-xs text-[var(--text-secondary)] cursor-pointer">
        <input
          type="checkbox"
          checked={form.wellnessDndFullscreen}
          onChange={(e) =>
            autoSave(
              { wellnessDndFullscreen: e.target.checked },
              e.target.checked
                ? 'Włączono tryb ciszy w pełnym ekranie.'
                : 'Przypomnienia będą wyświetlane także w pełnym ekranie.'
            )
          }
          className="accent-[var(--c1)]"
        />
        Nie przeszkadzaj w grach i filmach pełnoekranowych (nie dotyczy zwykłych zmaksymalizowanych okien)
      </label>

      {/* Live Wellness Status Banner */}
      {wellnessStatus && (
        <div className="px-3.5 py-2.5 rounded-lg bg-[var(--surface-subtle)] border border-[var(--border)] flex flex-wrap items-center justify-between gap-2 text-xs">
          <div className="flex items-center gap-2">
            <span
              className={`w-2 h-2 rounded-full ${
                !wellnessStatus.enabled
                  ? 'bg-[var(--text-muted)]'
                  : wellnessStatus.mutedToday
                    ? 'bg-amber-500'
                    : wellnessStatus.blockedByFullscreen
                      ? 'bg-sky-500'
                      : 'bg-emerald-500'
              }`}
            />
            <span className="text-[var(--text-secondary)] font-medium">
              {!wellnessStatus.enabled
                ? 'Przypomnienia są obecnie wyłączone — przełącz na „Włączone”, aby uruchomić odliczanie.'
                : wellnessStatus.mutedToday
                  ? 'Przypomnienia zostały wyciszone na resztę dzisiejszego dnia.'
                  : wellnessStatus.blockedByFullscreen
                    ? 'Wstrzymane na czas aktywnego pełnego ekranu — wyświetlą się od razu po jego zamknięciu.'
                    : 'Aktywne — odliczanie w toku (liczony jest wyłącznie aktywny czas bez AFK).'}
            </span>
          </div>

          {wellnessStatus.mutedToday && (
            <button
              onClick={async () => {
                await api.unmuteWellnessToday();
                const ws = await api.getWellnessStatus();
                setWellnessStatus(ws);
                showToast('Odciszono przypomnienia na dzisiaj.');
              }}
              className="px-2.5 py-1 rounded-md accent-pill text-[11px] font-semibold inline-flex items-center gap-1 cursor-pointer"
            >
              <Volume2 className="w-3.5 h-3.5" />
              Odcisz teraz
            </button>
          )}
        </div>
      )}

      <div className="flex flex-col gap-2">
        {reminders.map((r) => {
          const cd = wellnessStatus?.countdowns.find((c) => c.reminderId === r.id);
          const fmtCd = (sec: number) => {
            const m = Math.floor(sec / 60);
            const s = sec % 60;
            return m > 0 ? `${m}m ${String(s).padStart(2, '0')}s` : `${s}s`;
          };
          return (
            <div
              key={r.id}
              className="p-3 rounded-lg bg-[var(--surface-subtle)] border border-[var(--border-subtle)] flex flex-wrap items-center justify-between gap-3"
            >
              <div className="flex items-center gap-3 min-w-0 flex-1">
                <input
                  type="checkbox"
                  checked={r.enabled}
                  onChange={async (e) => {
                    await api.upsertReminder({
                      id: r.id,
                      title: r.title,
                      message: r.message,
                      icon: r.icon,
                      intervalMin: r.intervalMin,
                      enabled: e.target.checked,
                    });
                    await load();
                    showToast(
                      e.target.checked
                        ? `Włączono przypomnienie: ${r.title}`
                        : `Wyłączono przypomnienie: ${r.title}`
                    );
                  }}
                  className="accent-[var(--c1)] w-4 h-4"
                />
                <div className="min-w-0">
                  <div className="text-xs font-semibold text-[var(--text)] flex items-center gap-2 flex-wrap">
                    <span>{r.title}</span>
                    {r.enabled && form.wellnessEnabled && cd && !wellnessStatus?.mutedToday && (
                      <span className="inline-flex items-center gap-1 text-[10.5px] font-mono tabular-nums px-1.5 py-0.5 rounded bg-[var(--surface)] border border-[var(--border-subtle)] text-[var(--text-secondary)]">
                        <Clock className="w-3 h-3" style={{ color: 'var(--c1)' }} />
                        {cd.snoozedSeconds > 0
                          ? `Drzemka: ${fmtCd(cd.snoozedSeconds)}`
                          : `Za ${fmtCd(cd.remainingSeconds)}`}
                      </span>
                    )}
                  </div>
                  <div className="text-[11px] text-[var(--text-muted)] truncate">{r.message}</div>
                </div>
              </div>

              <div className="flex items-center gap-2">
                <span className="text-[11px] text-[var(--text-muted)]">co</span>
                <input
                  type="number"
                  min={1}
                  max={480}
                  value={intervalDrafts[r.id] ?? String(r.intervalMin)}
                  onChange={(e) =>
                    setIntervalDrafts((prev) => ({ ...prev, [r.id]: e.target.value }))
                  }
                  onBlur={(e) => commitReminderInterval(r, e.target.value)}
                  onKeyDown={(e) => {
                    if (e.key === 'Enter') {
                      commitReminderInterval(r, (e.target as HTMLInputElement).value);
                    }
                  }}
                  className="pd-input w-16 px-2 py-1 rounded-md text-xs text-center tabular-nums"
                />
                <span className="text-[11px] text-[var(--text-muted)]">min</span>
                <button
                  onClick={async () => {
                    await api.deleteReminder(r.id);
                    await load();
                    showToast(`Usunięto przypomnienie: ${r.title}`);
                  }}
                  className="p-1.5 text-[var(--text-muted)] hover:text-rose-500 cursor-pointer"
                >
                  <Trash2 className="w-3.5 h-3.5" />
                </button>
              </div>
            </div>
          );
        })}

        <div className="grid grid-cols-1 sm:grid-cols-12 gap-2 pt-1">
          <input
            value={remTitle}
            onChange={(e) => setRemTitle(e.target.value)}
            placeholder="Nowe przypomnienie (np. Postawa)"
            className="pd-input sm:col-span-4 px-3 py-2 rounded-lg text-xs"
          />
          <input
            value={remMessage}
            onChange={(e) => setRemMessage(e.target.value)}
            placeholder="Treść wiadomości..."
            className="pd-input sm:col-span-5 px-3 py-2 rounded-lg text-xs"
          />
          <input
            type="number"
            min={1}
            max={480}
            value={remInterval}
            onChange={(e) => setRemInterval(Math.max(1, Number(e.target.value) || 1))}
            className="pd-input sm:col-span-1 px-2 py-2 rounded-lg text-xs text-center tabular-nums"
          />
          <button
            onClick={handleAddReminder}
            className="pd-btn sm:col-span-2 px-3 py-2 rounded-lg text-xs font-medium flex items-center justify-center gap-1 cursor-pointer"
          >
            <Plus className="w-3.5 h-3.5" /> Dodaj
          </button>
        </div>
      </div>
    </section>
  );
};
