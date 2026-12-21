export function Logo({ size = 30 }: { size?: number }) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 64 64"
      aria-hidden="true"
      className="logo-mark"
    >
      <defs>
        <linearGradient id="cp-logo-gradient" x1="0" y1="0" x2="1" y2="1">
          <stop offset="0" stopColor="#f97316" />
          <stop offset="1" stopColor="#db2777" />
        </linearGradient>
      </defs>
      <rect width="64" height="64" rx="16" fill="url(#cp-logo-gradient)" />
      <path
        d="M22 13h20a9 9 0 0 1 9 9v11a9 9 0 0 1-9 9H33l-9 8v-8h-2a9 9 0 0 1-9-9V22a9 9 0 0 1 9-9Z"
        fill="#fff"
      />
      <path
        d="M27 21l7 5-7 5"
        fill="none"
        stroke="url(#cp-logo-gradient)"
        strokeWidth="3.8"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}
