import React, { useState } from 'react';
import { EyeOff, Globe, Trash2 } from 'lucide-react';
import { api } from '../../lib/api';
import type { TabProps } from './shared';

const RETENTION = [
  { days: 0, label: 'Bez limitu' },
  { days: 90, label: '3 miesiące' },
  { days: 180, label: '6 miesięcy' },
  { days: 365, label: 'Rok' },
  { days: 730, label: '2 lata' },
];

export const PrivacyTab: React.FC<TabProps> = ({ form, apps, autoSave, onCategoriesChanged, showToast }) => {
  const [pending, setPending] = useState<{ days: number; count: number } | null>(null);
  const hidden = apps.filter((a) => a.hideTitles);

  const pickRetention = async (days: number) => {
    const count = days > 0 ? await api.countOldSessions(days) : 0;
    if (count > 0) setPending({ days, count });
    else await autoSave({ retentionDays: days }, 'Zapisano.');
  };

  return (
    <div className="flex flex-col gap-4 text-xs">
      <section className="pd-card p-5 flex flex-col gap-4">
        <div className="flex items-center gap-2.5">
          <EyeOff className="w-5 h-5" style={{ color: 'var(--c1)' }} />
          <h3 className="text-[15px] font-semibold text-[var(--text)]">Tytuły okien</h3>
        </div>
        <label className="inline-flex items-center gap-2 text-[var(--text)] font-medium cursor-pointer">
          <input
            type="checkbox"
            checked={form.storeWindowTitles}
            onChange={(e) =>
              autoSave(
                { storeWindowTitles: e.target.checked },
                e.target.checked ? 'Tytuły będą zapisywane.' : 'Nowe tytuły nie będą zapisywane.'
              )
            }
            className="accent-[var(--c1)] w-4 h-4"
          />
          Zapisuj tytuły okien w historii
        </label>
        <p className="text-[var(--text-muted)]">
          Dla jednej aplikacji wyłączysz to w jej szczegółach (Gry i aplikacje → kliknij aplikację).
        </p>
        {hidden.length > 0 && (
          <ul className="divide-y divide-[var(--border-subtle)]">
            {hidden.map((a) => (
              <li key={a.appId} className="py-2 flex items-center justify-between gap-2">
                <span className="text-[var(--text)]">{a.displayName}</span>
                <button
                  onClick={async () => {
                    await api.setTitlesHidden(a.appId, false);
                    await onCategoriesChanged();
                    showToast(`Tytuły „${a.displayName}” będą zapisywane.`);
                  }}
                  className="pd-btn px-2.5 py-1 rounded-md cursor-pointer"
                >
                  Zapisuj ponownie
                </button>
              </li>
            ))}
          </ul>
        )}
      </section>

      <section className="pd-card p-5 flex flex-col gap-4">
        <div className="flex items-center gap-2.5">
          <Trash2 className="w-5 h-5" style={{ color: 'var(--c1)' }} />
          <h3 className="text-[15px] font-semibold text-[var(--text)]">Usuwanie starej historii</h3>
        </div>
        <label className="flex items-center gap-3 text-[var(--text)] font-medium">
          Przechowuj historię:
          <select
            value={form.retentionDays}
            onChange={(e) => pickRetention(Number(e.target.value))}
            className="pd-input px-2.5 py-1.5 rounded-lg cursor-pointer"
          >
            {RETENTION.map((r) => (
              <option key={r.days} value={r.days}>
                {r.label}
              </option>
            ))}
          </select>
        </label>
        {pending ? (
          <div className="flex flex-wrap items-center gap-2 p-3 rounded-lg bg-[var(--surface-subtle)] border border-[var(--border)]">
            <span className="text-[var(--text)] flex-1 basis-60">
              W ciągu godziny zniknie {pending.count} starszych sesji. Tego nie da się cofnąć.
            </span>
            <button
              onClick={async () => {
                await autoSave({ retentionDays: pending.days }, 'Włączono usuwanie starej historii.');
                setPending(null);
              }}
              className="px-3 py-1.5 rounded-lg bg-rose-600 hover:bg-rose-500 text-white font-semibold cursor-pointer"
            >
              Usuwaj starsze
            </button>
            <button onClick={() => setPending(null)} className="pd-btn px-3 py-1.5 rounded-lg cursor-pointer">
              Anuluj
            </button>
          </div>
        ) : (
          <p className="text-[var(--text-muted)]">
            Kopie zapasowe mogą nadal zawierać starsze dane, dopóki nie zastąpią ich nowsze.
          </p>
        )}
      </section>

      <section className="pd-card p-5 flex flex-col gap-4">
        <div className="flex items-center gap-2.5">
          <Globe className="w-5 h-5" style={{ color: 'var(--c1)' }} />
          <h3 className="text-[15px] font-semibold text-[var(--text)]">Dokładne rozpoznawanie stron</h3>
        </div>
        <label className="inline-flex items-center gap-2 text-[var(--text)] font-medium cursor-pointer">
          <input
            type="checkbox"
            checked={form.browserBridgeEnabled}
            onChange={(e) =>
              autoSave(
                { browserBridgeEnabled: e.target.checked },
                e.target.checked ? 'Czekam na rozszerzenie przeglądarki.' : 'Wyłączono odbiór z przeglądarki.'
              )
            }
            className="accent-[var(--c1)] w-4 h-4"
          />
          Odbieraj domenę aktywnej karty z rozszerzenia PulseDesk
        </label>
        <p className="text-[var(--text-muted)]">
          Rozszerzenie wysyła domenę i tytuł karty tylko do tego komputera, nigdy do internetu. Bez niego strony
          są rozpoznawane po tytule. Instrukcja instalacji jest w folderze{' '}
          <button
            onClick={() => api.openExternalUrl('https://github.com/Pietereq/PulseDesk/tree/main/extension')}
            className="hover:underline cursor-pointer"
            style={{ color: 'var(--c1)' }}
          >
            extension
          </button>
          .
        </p>
      </section>
    </div>
  );
};
