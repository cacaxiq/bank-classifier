type Tone = 'ground' | 'wash' | 'cobalt' | 'night' | 'sun';
type Shape = 'quarter' | 'ring' | 'leaf' | 'half' | 'dot' | 'corner';
type Tile = readonly [shape: Shape, turn: 0 | 1 | 2 | 3, back: Tone, front: Tone];

/* One tile is 40 × 40; every shape is drawn once and turned by quarters. */
const SHAPES: Record<Shape, string> = {
  quarter: 'M0 0H40A40 40 0 0 1 0 40Z',
  ring: 'M20 0H40A40 40 0 0 1 0 40V20A20 20 0 0 0 20 0Z',
  leaf: 'M0 0A40 40 0 0 1 40 40A40 40 0 0 1 0 0Z',
  half: 'M0 0H40A20 20 0 0 1 0 0Z M0 40A20 20 0 0 1 40 40Z',
  dot: 'M20 8A12 12 0 1 1 20 32A12 12 0 1 1 20 8Z',
  corner: 'M0 0H40L0 40Z',
};

/* The composition is fixed, so the wall looks the same on every visit. */
const WALL: readonly (readonly Tile[])[] = [
  [
    ['quarter', 2, 'wash', 'cobalt'],
    ['quarter', 3, 'wash', 'cobalt'],
    ['ring', 0, 'ground', 'night'],
    ['leaf', 1, 'cobalt', 'ground'],
    ['dot', 0, 'night', 'sun'],
    ['corner', 1, 'ground', 'cobalt'],
  ],
  [
    ['quarter', 1, 'sun', 'night'],
    ['leaf', 0, 'ground', 'cobalt'],
    ['ring', 2, 'ground', 'night'],
    ['ring', 3, 'cobalt', 'wash'],
    ['quarter', 1, 'ground', 'cobalt'],
    ['quarter', 0, 'ground', 'cobalt'],
  ],
  [
    ['leaf', 1, 'night', 'wash'],
    ['half', 0, 'cobalt', 'ground'],
    ['quarter', 3, 'night', 'wash'],
    ['ring', 1, 'cobalt', 'wash'],
    ['leaf', 0, 'wash', 'night'],
    ['half', 1, 'ground', 'sun'],
  ],
  [
    ['ring', 3, 'ground', 'cobalt'],
    ['ring', 2, 'ground', 'cobalt'],
    ['corner', 0, 'wash', 'night'],
    ['dot', 0, 'ground', 'cobalt'],
    ['quarter', 2, 'cobalt', 'ground'],
    ['quarter', 3, 'cobalt', 'ground'],
  ],
  [
    ['ring', 0, 'ground', 'cobalt'],
    ['ring', 1, 'ground', 'cobalt'],
    ['leaf', 1, 'sun', 'night'],
    ['quarter', 2, 'ground', 'night'],
    ['leaf', 1, 'cobalt', 'wash'],
    ['corner', 2, 'night', 'cobalt'],
  ],
  [
    ['corner', 3, 'night', 'cobalt'],
    ['leaf', 0, 'cobalt', 'ground'],
    ['quarter', 0, 'wash', 'cobalt'],
    ['half', 1, 'night', 'wash'],
    ['dot', 0, 'wash', 'night'],
    ['ring', 2, 'ground', 'night'],
  ],
];

/* On the highlighted panel only the two blues are used, so the text rules. */
const QUIET: Record<Tone, Tone> = {
  ground: 'night',
  wash: 'cobalt',
  cobalt: 'cobalt',
  night: 'night',
  sun: 'night',
};

/** The product's own ornament: a wall of modern tiles. Says nothing. */
export function Azulejo({
  columns,
  rows,
  quiet = false,
  strip = false,
}: {
  columns: number;
  rows: number;
  quiet?: boolean;
  /** As tall as its tiles need at the width it has, so that none is cut. */
  strip?: boolean;
}) {
  const tiles = Array.from({ length: rows * columns }, (_, index) => {
    const row = Math.floor(index / columns);
    const column = index % columns;
    const line = WALL[row % WALL.length]!;
    // Each repetition of the wall starts further along, to hide the seam.
    const tile = line[(column + 2 * Math.floor(row / WALL.length)) % line.length]!;
    return { tile, row, column };
  });
  const tone = (name: Tone) => `azulejo__${quiet ? QUIET[name] : name}`;
  return (
    <svg
      className={strip ? 'azulejo azulejo--strip' : 'azulejo'}
      viewBox={`0 0 ${columns * 40} ${rows * 40}`}
      preserveAspectRatio="xMidYMid slice"
      aria-hidden="true"
      focusable="false"
    >
      {tiles.map(({ tile: [, , back], row, column }) => (
        <rect
          key={`${row}-${column}`}
          className={tone(back)}
          x={column * 40}
          y={row * 40}
          width="40.5"
          height="40.5"
        />
      ))}
      {tiles.map(({ tile: [shape, turn, , front], row, column }) => (
        <path
          key={`${row}-${column}`}
          className={tone(front)}
          d={SHAPES[shape]}
          transform={`translate(${column * 40} ${row * 40}) rotate(${turn * 90} 20 20)`}
        />
      ))}
    </svg>
  );
}
