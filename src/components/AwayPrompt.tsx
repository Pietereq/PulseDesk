import React, { useState } from 'react';
import { Coffee, X } from 'lucide-react';
import { api } from '../lib/api';
import { formatDuration, formatTimeClock } from '../lib/format';
import type { AwayPeriod, Category } from '../types';

interface Props {
  periods: AwayPeriod[];
  categories: Category[];
  onDone: () => Promise<void>;
  onHide: () => void;
}

const QUICK: { label: string; slug: string }[] = [
  { label: 'Spotkanie', slug: 'productivity' },
  { label: 'Nauka', slug: 'productivity' },
  { label: 'Telefon', slug: 'apps' },
  { label: 'Film', slug: 'entertainment' },
];

export const AwayPrompt: React.FC<Props> = ({ periods, categories, onDone, onHide }) => {
  const [name, setName] = useState('');
  const [categoryId, setCategoryId] = useState<number | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const period = periods[0];
  if (!period) return null;

  const bySlug = (slug: string) =>
    categories.find((c) => c.slug === slug) ?? categories.find((c) => c.groupType === slug);
  const chosen = categoryId ?? bySlug('productivity')?.id ?? categories[0]?.id ?? null;

  const answer = async (label: string | null, cat: number | null) => {
    if (busy) return;
    setBusy(true);
    setError(null);
    try {
      await api.resolveAway(period.id, label, cat);
      setName('');
      await onDone();
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  return (
    <section className="pd-card p-4 flex flex-col gap-3" aria-label="Co robiłeś poza komputerem">
      <div className="flex items-start justify-between gap-3">
        <div className="flex items-center gap-3 min-w-0">
          <Coffee className="w-5 h-5 shrink-0" style={{ color: 'var(--c1)' }} />
          <div>
            <h3 className="text-[14px] font-semibold text-[var(--text)]">
              Nie było Cię {formatDuration(period.endTs - period.startTs)}. Co robiłeś?
            </h3>
            <p className="text-xs text-[var(--text-muted)] tabular-nums">
              {new Date(period.startTs * 1000).toLocaleDateString('pl-PL')},{' '}
              {formatTimeClock(period.startTs)}–{formatTimeClock(period.endTs)}
              {periods.length > 1 && ` (jeszcze ${periods.length - 1} w kolejce)`}
            </p>
          </div>
        </div>
        <button onClick={onHide} title="Ukryj na razie" className="pd-btn p-1.5 rounded-lg cursor-pointer">
          <X className="w-3.5 h-3.5" />
        </button>
      </div>

      <div className="flex flex-wrap items-center gap-2 text-xs">
        {QUICK.map((q) => (
          <button
            key={q.label}
            disabled={busy}
            onClick={() => answer(q.label, bySlug(q.slug)?.id ?? chosen)}
            className="pd-btn px-3 py-1.5 rounded-lg font-medium cursor-pointer disabled:opacity-50"
          >
            {q.label}
          </button>
        ))}
        <form
          className="flex flex-wrap items-center gap-2"
          onSubmit={(e) => {
            e.preventDefault();
            if (name.trim()) answer(name.trim(), chosen);
          }}
        >
          <input
            value={name}
            onChange={(e) => setName(e.target.value)}
            placeholder="Coś innego..."
            aria-label="Własna nazwa zajęcia"
            className="pd-input px-3 py-1.5 rounded-lg w-44"
          />
          <select
            value={chosen ?? ''}
            onChange={(e) => setCategoryId(Number(e.target.value))}
            aria-label="Kategoria"
            className="pd-input px-2.5 py-1.5 rounded-lg cursor-pointer"
          >
            {categories.map((c) => (
              <option key={c.id} value={c.id}>
                {c.name}
              </option>
            ))}
          </select>
          <button
            type="submit"
            disabled={busy || !name.trim()}
            className="px-3 py-1.5 rounded-lg accent-bg text-white font-semibold cursor-pointer disabled:opacity-50"
          >
            Dopisz
          </button>
        </form>
        <button
          disabled={busy}
          onClick={() => answer(null, null)}
          className="ml-auto pd-btn px-3 py-1.5 rounded-lg font-medium cursor-pointer disabled:opacity-50"
        >
          Odrzuć ten czas
        </button>
      </div>
      {error && <p className="text-xs text-rose-500">{error}</p>}
    </section>
  );
};
