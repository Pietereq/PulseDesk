export function todayIso(): string {
  const d = new Date();
  return toIsoDate(d);
}

export function toIsoDate(d: Date): string {
  const y = d.getFullYear();
  const m = String(d.getMonth() + 1).padStart(2, '0');
  const day = String(d.getDate()).padStart(2, '0');
  return `${y}-${m}-${day}`;
}

export function addDaysIso(iso: string, days: number): string {
  const [y, m, d] = iso.split('-').map(Number);
  const dt = new Date(y, m - 1, d);
  dt.setDate(dt.getDate() + days);
  return toIsoDate(dt);
}

export function startOfMonthIso(): string {
  const d = new Date();
  return toIsoDate(new Date(d.getFullYear(), d.getMonth(), 1));
}

export function formatDuration(totalSeconds: number, compact = false): string {
  const sec = Math.max(0, Math.floor(totalSeconds));
  const h = Math.floor(sec / 3600);
  const m = Math.floor((sec % 3600) / 60);
  const s = sec % 60;

  if (h > 0) {
    return m > 0 ? `${h}g ${m}m` : `${h}g`;
  }
  if (m > 0) {
    return compact ? `${m}m` : s > 0 && m < 10 ? `${m}m ${s}s` : `${m}m`;
  }
  return `${s}s`;
}

export function formatHoursDecimal(seconds: number): string {
  return `${(seconds / 3600).toFixed(1)}g`;
}

export function formatTimeClock(tsSec: number): string {
  const d = new Date(tsSec * 1000);
  return d.toLocaleTimeString('pl-PL', { hour: '2-digit', minute: '2-digit' });
}

export function formatDateShort(iso: string): string {
  const [y, m, d] = iso.split('-').map(Number);
  const dt = new Date(y, m - 1, d);
  return dt.toLocaleDateString('pl-PL', { day: 'numeric', month: 'short' });
}

export function formatDateFull(iso: string): string {
  const [y, m, d] = iso.split('-').map(Number);
  const dt = new Date(y, m - 1, d);
  return dt.toLocaleDateString('pl-PL', {
    weekday: 'long',
    day: 'numeric',
    month: 'long',
    year: 'numeric',
  });
}

export function sourceBadgeMeta(source: string): { label: string; bg: string; text: string } {
  switch (source) {
    case 'steam':
      return { label: 'Steam', bg: 'rgba(59,130,246,0.16)', text: '#3b82f6' };
    case 'epic':
      return { label: 'Epic', bg: 'rgba(168,85,247,0.16)', text: '#a855f7' };
    case 'riot':
      return { label: 'Riot', bg: 'rgba(239,68,68,0.16)', text: '#ef4444' };
    case 'web':
      return { label: 'Web', bg: 'rgba(245,158,11,0.16)', text: '#d97706' };
    default:
      return { label: 'App', bg: 'var(--surface-hover)', text: 'var(--text-secondary)' };
  }
}
