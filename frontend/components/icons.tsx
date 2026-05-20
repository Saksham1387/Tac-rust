export function XIcon({ className }: { className?: string }) {
  return (
    <svg viewBox="0 0 100 100" className={className} strokeLinecap="round" strokeWidth="10">
      <line x1="20" y1="20" x2="80" y2="80" stroke="currentColor" />
      <line x1="80" y1="20" x2="20" y2="80" stroke="currentColor" />
    </svg>
  );
}

export function OIcon({ className }: { className?: string }) {
  return (
    <svg viewBox="0 0 100 100" className={className} fill="none" strokeWidth="10">
      <circle cx="50" cy="50" r="30" stroke="currentColor" />
    </svg>
  );
}
