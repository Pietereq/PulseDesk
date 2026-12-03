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
  color = '#4C8BF5',
  size = 'md',
  preferCover = false,
}) => {
  const [imgError, setImgError] = useState(false);
  const chosen = preferCover ? coverFile || iconFile : iconFile || coverFile;
  const src = !imgError ? mediaUrl(chosen) : null;

  const dims =
    size === 'sm'
      ? 'w-7 h-7 rounded-lg text-xs'
      : size === 'lg'
        ? 'w-12 h-12 rounded-xl text-base'
        : 'w-9 h-9 rounded-xl text-sm';

  if (src) {
    return (
      <div
        className={`${dims} overflow-hidden shrink-0 border border-white/10 bg-white/5 flex items-center justify-center`}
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
      className={`${dims} shrink-0 flex items-center justify-center font-bold border border-white/15`}
      style={{
        background: `linear-gradient(135deg, ${color}40, ${color}18)`,
        color: '#eef2ff',
      }}
    >
      {initials || '?'}
    </div>
  );
};
