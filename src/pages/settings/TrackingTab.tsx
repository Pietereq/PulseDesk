import React from 'react';
import { Keyboard, RefreshCw } from 'lucide-react';
import { api } from '../../lib/api';
import { ShortcutRecorder } from '../../components/ShortcutRecorder';
import type { TabProps } from './shared';

export const TrackingTab: React.FC<TabProps> = ({
  form,
  setForm,
  autoSave,
  showToast,
  onCategoriesChanged,
}) => {

  return (
    <section className="pd-card p-5 flex flex-col gap-4">
      <div className="flex items-center gap-2.5">
        <Keyboard className="w-5 h-5" style={{ color: 'var(--c1)' }} />
        <div>
          <h3 className="text-[15px] font-semibold text-[var(--text)]">
            Integracja z Windows, wykrywanie AFK i wygładzanie Alt+Tab
          </h3>
          <p className="text-xs text-[var(--text-muted)]">
            Wszystkie przełączniki zapisują się od razu po kliknięciu
          </p>
        </div>
      </div>

      <div className="grid grid-cols-1 md:grid-cols-2 gap-5 text-xs">
        <div className="flex flex-col gap-3">
          <label className="inline-flex items-center gap-2 text-[var(--text)] cursor-pointer">
            <input
              type="checkbox"
              checked={form.autostartEnabled}
              onChange={(e) =>
                autoSave(
                  { autostartEnabled: e.target.checked },
                  e.target.checked ? 'Włączono autostart Windows.' : 'Wyłączono autostart.'
                )
              }
              className="accent-[var(--c1)] w-4 h-4"
            />
            Uruchamiaj automatycznie ze startem Windows
          </label>
          <label className="inline-flex items-center gap-2 text-[var(--text-secondary)] cursor-pointer">
            <input
              type="checkbox"
              checked={form.startMinimized}
              onChange={(e) => autoSave({ startMinimized: e.target.checked })}
              className="accent-[var(--c1)] w-4 h-4"
            />
            Startuj po cichu zminimalizowany w zasobniku (tray)
          </label>

          <div className="flex flex-col gap-1.5 pt-1">
            <span className="text-[var(--text)] font-medium">
              Globalny skrót pokaż/ukryj (kliknij i naciśnij klawisze):
            </span>
            <ShortcutRecorder
              value={form.globalShortcut}
              onChange={async (nextShortcut) => {
                await autoSave(
                  { globalShortcut: nextShortcut },
                  nextShortcut
                    ? `Zapisano skrót globalny: ${nextShortcut}`
                    : 'Wyłączono globalny skrót.'
                );
              }}
            />
          </div>

          <div className="flex items-center justify-between gap-2 pt-1">
            <div>
              <div className="text-[var(--text)] font-medium">
                Wygładzanie szybkiego Alt+Tab (sekundy)
              </div>
              <div className="text-[11px] text-[var(--text-muted)]">
                Powrót do aplikacji w tym czasie liczy się jako ta sama sesja (0 = wył.)
              </div>
            </div>
            <input
              type="number"
              min={0}
              max={300}
              value={form.mergeGapSec}
              onChange={(e) =>
                setForm({ ...form, mergeGapSec: Math.max(0, Number(e.target.value) || 0) })
              }
              onBlur={() => autoSave({ mergeGapSec: form.mergeGapSec }, 'Zapisano próg łączenia sesji.')}
              className="pd-input w-20 px-2.5 py-1.5 rounded-lg font-mono text-center tabular-nums"
            />
          </div>
        </div>

        <div className="flex flex-col gap-3">
          <div className="flex items-center justify-between gap-2">
            <span className="text-[var(--text)] font-medium">
              Próg bezczynności AFK (sekundy):
            </span>
            <input
              type="number"
              min={30}
              max={1800}
              value={form.afkThresholdSec}
              onChange={(e) =>
                setForm({
                  ...form,
                  afkThresholdSec: Math.max(30, Number(e.target.value) || 180),
                })
              }
              onBlur={() => autoSave({ afkThresholdSec: form.afkThresholdSec }, 'Zapisano próg AFK.')}
              className="pd-input w-20 px-2.5 py-1.5 rounded-lg font-mono text-center tabular-nums"
            />
          </div>
          <label className="inline-flex items-center gap-2 text-[var(--text-secondary)] cursor-pointer">
            <input
              type="checkbox"
              checked={form.ignoreAfkOnAudio}
              onChange={(e) => autoSave({ ignoreAfkOnAudio: e.target.checked })}
              className="accent-[var(--c1)] w-4 h-4"
            />
            Nie oznaczaj AFK, gdy gra dźwięk (YouTube / muzyka)
          </label>
          <label className="inline-flex items-center gap-2 text-[var(--text-secondary)] cursor-pointer">
            <input
              type="checkbox"
              checked={form.ignoreAfkOnFullscreen}
              onChange={(e) => autoSave({ ignoreAfkOnFullscreen: e.target.checked })}
              className="accent-[var(--c1)] w-4 h-4"
            />
            Nie oznaczaj AFK w trybie pełnoekranowym
          </label>
            <div className="flex flex-wrap items-center justify-between gap-2">
              <label className="inline-flex items-center gap-2 text-[var(--text)] font-medium cursor-pointer">
                <input
                  type="checkbox"
                  checked={form.askAfterAway}
                  onChange={(e) => autoSave({ askAfterAway: e.target.checked })}
                  className="accent-[var(--c1)] w-4 h-4"
                />
                Po powrocie pytaj, co robiłem (nieobecność do 4 h)
              </label>
              <span className="inline-flex items-center gap-1.5 text-[var(--text-muted)]">
                od
                <input
                  type="number"
                  min={1}
                  max={240}
                  value={form.awayMinMinutes}
                  disabled={!form.askAfterAway}
                  aria-label="Najkrótsza nieobecność w minutach"
                  onChange={(e) =>
                    setForm({
                      ...form,
                      awayMinMinutes: Math.min(240, Math.max(1, Number(e.target.value) || 1)),
                    })
                  }
                  onBlur={() => autoSave({ awayMinMinutes: form.awayMinMinutes })}
                  className="pd-input w-16 px-2 py-1 rounded text-center tabular-nums disabled:opacity-50"
                />
                min
              </span>
            </div>
          <label className="inline-flex items-center gap-2 text-[var(--text)] font-medium cursor-pointer">
            <input
              type="checkbox"
              checked={form.trackPreexistingOnStartup}
              onChange={(e) =>
                autoSave(
                  { trackPreexistingOnStartup: e.target.checked },
                  e.target.checked
                    ? 'Włączono doliczanie aplikacji uruchomionych przed startem.'
                    : 'Wyłączono doliczanie aplikacji sprzed startu.'
                )
              }
              className="accent-[var(--c1)] w-4 h-4"
            />
            Zliczaj aplikacje już uruchomione w momencie startu PulseDesk
          </label>
          <div>
            <button
              onClick={async () => {
                const res = await api.scanPreexistingApps();
                await onCategoriesChanged();
                if (res.appsFound > 0) {
                  const mins = Math.round(res.totalBackfilledSeconds / 60);
                  showToast(
                    `Doliczono ${res.appsFound} aplikacji (~${mins}m): ${res.appNames.slice(0, 4).join(', ')}`
                  );
                } else {
                  showToast('Wszystkie uruchomione aplikacje są już zliczone.');
                }
              }}
              className="pd-btn px-3 py-1.5 rounded-lg text-[11.5px] font-medium inline-flex items-center gap-1.5 cursor-pointer"
            >
              <RefreshCw className="w-3.5 h-3.5" />
              Skanuj uruchomione aplikacje teraz
            </button>
          </div>
        </div>
      </div>
    </section>
  );
};
