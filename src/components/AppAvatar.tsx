import React, { useState } from 'react';
import { mediaUrl } from '../lib/api';

interface Props {
  name: string;
  iconFile?: string | null;
  coverFile?: string | null;
  color?: string;
  size?: 'sm' | 'md' | 'lg';
  preferCover?: boolean;
}

export const AppAvatar: React.FC<Props> = ({
  name,
  iconFile,
  coverFile,
  color = '#3b82f6',
  size = 'md',
  preferCover = false,
}) => {
  const [imgError, setImgError] = useState(false);
  const chosen = preferCover ? coverFile || iconFile : iconFile || coverFile;
  const src = !imgError ? mediaUrl(chosen) : null;

  const dims =
    size === 'sm'
      ? 'w-7 h-7 rounded-md text-[11px]'
      : size === 'lg'
        ? 'w-11 h-11 rounded-lg text-sm'
        : 'w-9 h-9 rounded-lg text-xs';

  if (src) {
    return (
      <div
        className={`${dims} overflow-hidden shrink-0 border border-[var(--border)] bg-[var(--surface-subtle)] flex items-center justify-center`}
      >
        <img
          src={src}
          alt={name}
          className="w-full h-full object-cover"
          onError={() => setImgError(true)}
        />
      </div>
    );
  }

  const initials = name
    .split(/\s+/)
    .slice(0, 2)
    .map((w) => w[0]?.toUpperCase() ?? '')
    .join('');

  return (
    <div
      className={`${dims} shrink-0 flex items-center justify-center font-semibold border`}
      style={{
        background: `color-mix(in srgb, ${color} 18%, var(--surface))`,
        borderColor: `color-mix(in srgb, ${color} 38%, var(--border))`,
        color: 'var(--text)',
      }}
    >
      {initials || '?'}
    </div>
  );
};
