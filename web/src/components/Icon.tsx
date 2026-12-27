/** Drawn for this product on a grid of 20: no icon library, no licence. */
const PATHS = {
  list: 'M3 5h14M3 10h14M3 15h9',
  upload: 'M10 13V3m0 0L6 7m4-4 4 4M3 13v3a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-3',
  file: 'M11 3H6a1 1 0 0 0-1 1v12a1 1 0 0 0 1 1h8a1 1 0 0 0 1-1V7l-4-4Zm0 0v4h4M8 10.5h4M8 13.5h4',
  stack: 'm10 3 7 3.5-7 3.5-7-3.5L10 3ZM3 10l7 3.5 7-3.5M3 13.5 10 17l7-3.5',
  bars: 'M3 17h14M5.5 17V9M10 17V4m4.5 13v-6',
  trend: 'm3 14 4.5-5 3.5 3 6-7m0 0h-4m4 0v4',
  tag: 'M3 4v5.2L10.8 17 17 10.8 9.2 3H4a1 1 0 0 0-1 1Zm3.7 2.7v.01',
  rule: 'M3 5h8M3 10h5M3 15h5m3-2.5 2.2 2.2L17.5 10',
  wallet: 'M16 7V4.5a1 1 0 0 0-1-1H4.5A1.5 1.5 0 0 0 3 5v10.5a1.5 1.5 0 0 0 1.5 1.5H16a1 1 0 0 0 1-1V8a1 1 0 0 0-1-1H4.5M13.5 12v.01',
  card: 'M4 4.5h12a1 1 0 0 1 1 1v9a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1v-9a1 1 0 0 1 1-1ZM3 8.5h14M6 12.5h3',
  history: 'M3.5 7.5A7 7 0 1 1 3 10M3 4v3.5h3.5M10 6.5V10l2.5 1.5',
  settings: 'M3 6h6m4 0h4M3 14h2m4 0h8M11 4v4M7 12v4',
  hand: 'm4 13-1 4 4-1 9.5-9.5-3-3L4 13Zm7.5-7.5 3 3',
  menu: 'M3 6h14M3 10h14M3 14h14',
  close: 'm5 5 10 10M15 5 5 15',
  chevron: 'm6 8 4 4 4-4',
  plus: 'M10 4v12M4 10h12',
  in: 'M15 5 5 15m0 0h7m-7 0V8',
  out: 'M5 15 15 5m0 0H8m7 0v7',
  info: 'M10 17a7 7 0 1 0 0-14 7 7 0 0 0 0 14Zm0-7.5V13m0-6v.01',
  success: 'M10 17a7 7 0 1 0 0-14 7 7 0 0 0 0 14Zm-3-7 2.2 2.2L13 8',
  warning: 'M10 3.5 17.5 16.5h-15L10 3.5Zm0 5V12m0 2v.01',
  danger: 'M7.1 3h5.8L17 7.1v5.8L12.9 17H7.1L3 12.9V7.1L7.1 3ZM10 6.5v4m0 2.5v.01',
} as const;

export type IconName = keyof typeof PATHS;

/** Always beside a text that says the same: hidden from a screen reader. */
export function Icon({ name }: { name: IconName }) {
  return (
    <svg className="icon" viewBox="0 0 20 20" aria-hidden="true" focusable="false">
      <path d={PATHS[name]} />
    </svg>
  );
}
