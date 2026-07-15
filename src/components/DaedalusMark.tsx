type Props = {
  size?: number;
  className?: string;
};

/**
 * Daedalus brand mark — a labyrinthine D inspired by Daedalus's maze.
 */
export function DaedalusMark({ size = 22, className }: Props) {
  return (
    <svg
      className={className}
      viewBox="0 0 24 24"
      width={size}
      height={size}
      aria-hidden="true"
    >
      <path
        d="M6 4h6.3C16.8 4 20 7.2 20 12s-3.2 8-7.7 8H6V4Z"
        fill="none"
        stroke="currentColor"
        strokeWidth="2.1"
        strokeLinejoin="round"
      />
      <path
        d="M9.3 7.3v9.4h3.2c2.4 0 4.1-1.9 4.1-4.7s-1.7-4.7-4.1-4.7H9.3Z"
        fill="none"
        stroke="currentColor"
        strokeWidth="1.55"
        strokeLinejoin="round"
        opacity="0.78"
      />
      <path
        d="M9.3 10.45h3.65c.85 0 1.45.65 1.45 1.55s-.6 1.55-1.45 1.55H11.1"
        fill="none"
        stroke="currentColor"
        strokeWidth="1.55"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}
