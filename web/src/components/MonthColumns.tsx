import { useEffect, useId, useLayoutEffect, useRef, useState } from 'react';
import { formatMoney } from '../format';
import { messages } from '../messages';
import { monthLabels, monthRoom, scaleLines } from './month-scale';

/** `in` is an outline, `out` is full, `difference` goes up or down from its own line. */
type Mark = 'in' | 'out' | 'difference';

/**
 * One value of a month: in cents for the drawing, and as it is read. When
 * something is missing in it, it is `partial`: drawn as not finished.
 */
export type MonthValue = { cents: number; text: string; partial?: boolean };

export type MonthOfColumns = {
  /** `2026-03`. */
  month: string;
  /** `março de 2026`. */
  name: string;
  /** What has to be known of this month, short: `até 14/03`. */
  note?: string;
  /** One for each of `columns`, in the same order. */
  values: readonly MonthValue[];
  /** For the strip under the columns, when there is one. */
  difference?: MonthValue;
};

/* Sizes in px at the usual size of letter; all of them grow with it. */
const PLOT = 200;
/** The most the columns and the strip take together, whatever the values. */
const DRAWING = 300;
/** With every value at zero there is still a place where they would be. */
const EMPTY_PLOT = 60;
const LINE_OF_TEXT = 18;
const ROOM_FOR_VALUE = 18;
const WIDEST_COLUMN = 24;
/** From this width on, the values of the scale have a place beside the columns. */
const WIDE = 480;

/** A column that starts square on its line and ends rounded. */
function columnPath(x: number, width: number, line: number, end: number): string {
  const radius = Math.min(4, width / 3, Math.abs(end - line));
  const inward = end < line ? radius : -radius;
  return (
    `M${x} ${line}V${end + inward}Q${x} ${end} ${x + radius} ${end}` +
    `H${x + width - radius}Q${x + width} ${end} ${x + width} ${end + inward}V${line}Z`
  );
}

/** A round value of the scale: without cents when it has none. */
const lineText = (cents: number) => (cents === 0 ? '0' : formatMoney(cents).replace(',00', ''));

/** The mark of the drawing, small, beside the word that says what it is. */
function MarkSample({ mark }: { mark: Mark }) {
  return (
    <svg className="months__sample" viewBox="0 0 14 14" aria-hidden="true" focusable="false">
      {mark === 'difference' ? (
        <>
          <path className="months__zero" d="M0 7.5H14" />
          <path className="months__mark months__mark--difference" d="M2 7V1.5H6V7ZM8 8V12.5H12V8Z" />
        </>
      ) : (
        <path className={`months__mark months__mark--${mark}`} d="M3 13V3Q3 1 5 1H9Q11 1 11 3V13Z" />
      )}
    </svg>
  );
}

/** Beside the words for what is missing: an outline that is cut, or stripes, as the columns have them. */
function PartialSample({ mark }: { mark: 'in' | 'out' }) {
  return (
    <svg className="months__sample" viewBox="0 0 14 14" aria-hidden="true" focusable="false">
      {mark === 'out' && <path className="months__stripes" d="M3 6 8 1M3 11 11 3M5 13 11 7M9 13 11 11" />}
      <path className={`months__mark months__mark--${mark} months__mark--partial`} d="M3 13V3Q3 1 5 1H9Q11 1 11 3V13Z" />
    </svg>
  );
}

/** The width of the element, and the size of a letter beside the usual one. */
function useRoom() {
  const frame = useRef<HTMLDivElement>(null);
  const [room, setRoom] = useState({ width: 640, letter: 1 });
  useLayoutEffect(() => {
    const element = frame.current!;
    const measure = () => {
      const width = element.clientWidth;
      const letter = parseFloat(getComputedStyle(document.documentElement).fontSize) / 16 || 1;
      if (width > 0) {
        setRoom((last) => (last.width === width && last.letter === letter ? last : { width, letter }));
      }
    };
    measure();
    if (typeof ResizeObserver === 'undefined') {
      return undefined;
    }
    const observer = new ResizeObserver(measure);
    observer.observe(element);
    return () => observer.disconnect();
  }, []);
  return { frame, ...room };
}

/**
 * Months side by side: one or two columns for each, from one zero line and on
 * one scale and, under them, on the same scale, a strip with the difference.
 * It is one image for a screen reader: its table, right after it, has every
 * value. It knows nothing of where the values come from.
 */
export function MonthColumns({
  label,
  columns,
  difference,
  since,
  partial,
  months,
}: {
  /** The name of the image: what it shows, of when, and where the values are. */
  label: string;
  /** What each column of a month is, from left to right. */
  columns: readonly { label: string; mark: 'in' | 'out' }[];
  /** What the strip is. Without it there is no strip. */
  difference?: string;
  /** What starts in some months, and makes those before them another thing: a line where each starts, and what they are. */
  since?: { months: readonly string[]; label: string };
  /** What a month drawn as not finished is. Said only when there is one. */
  partial?: string;
  /** The oldest first. */
  months: readonly MonthOfColumns[];
}) {
  const { frame, width, letter } = useRoom();
  const stripes = useId();
  const scroller = useRef<HTMLDivElement>(null);
  const shownId = useId();
  /** The month whose values are written above. Undefined for the most recent. */
  const [pointed, setPointed] = useState<string>();
  const pointedAt = months.findIndex(({ month }) => month === pointed);
  const at = pointedAt === -1 ? months.length - 1 : pointedAt;
  const shown = months[at];

  const wide = width >= WIDE * letter;
  const values = months.flatMap((one) => one.values.map(({ cents }) => cents));
  const lines = scaleLines(Math.min(0, ...values), Math.max(0, ...values));
  const longest = Math.max(...lines.map((line) => lineText(line).length));
  const gutter = wide ? (longest * 6.6 + 12) * letter : 0;
  const { month: step, drawing } = monthRoom(months.length, width - gutter);
  const scrolls = drawing > width - gutter + 0.5;

  // One length for one amount, in the columns and in the strip.
  const range = (all: readonly number[]) => ({ low: Math.min(0, ...all), high: Math.max(0, ...all) });
  const plot = range(values);
  const strip = range(difference === undefined ? [] : months.map((one) => one.difference?.cents ?? 0));
  const [plotSize, stripSize] = [plot.high - plot.low, strip.high - strip.low];
  const unit =
    plotSize + stripSize === 0
      ? 0
      : Math.min(plotSize > 0 ? PLOT / plotSize : Infinity, DRAWING / (plotSize + stripSize)) * letter;
  // In the first month there is nothing before it to tell apart.
  const starts = months.flatMap(({ month }, index) => (index > 0 && since?.months.includes(month) ? [index] : []));
  const [firstStart] = starts;
  const top = firstStart === undefined ? 0 : LINE_OF_TEXT;
  const zero = (top + ROOM_FOR_VALUE + (plotSize === 0 ? EMPTY_PLOT : 0)) * letter + plot.high * unit;
  const plotEnd = zero - plot.low * unit;
  const stripTop = plotEnd + (difference === undefined ? 0 : (LINE_OF_TEXT + 12) * letter);
  const stripZero = stripTop + strip.high * unit;
  const stripEnd = difference === undefined ? plotEnd : stripZero - strip.low * unit;
  const height = stripEnd + (2 * LINE_OF_TEXT + 6) * letter;

  /** Something that is not zero is still seen. */
  const endOf = (cents: number, line: number) =>
    cents === 0 ? line : line - Math.sign(cents) * Math.max(1.5, Math.abs(cents) * unit);
  const gap = step < 24 ? 1 : 2;
  const group = Math.min(step * 0.74, (WIDEST_COLUMN * columns.length + gap) * letter);
  const column = (group - gap * (columns.length - 1)) / columns.length;
  const pointedWidth = Math.min(step, Math.max(96 * letter, group * 1.5));
  const labels = monthLabels(
    months.map(({ month }) => month),
    step,
    { name: 27 * letter, year: 33 * letter },
  );
  /** Nothing written at an edge is cut. */
  const inside = (index: number, half: number) =>
    Math.min(drawing - half, Math.max(half, (index + 0.5) * step));

  const lastMonth = months.at(-1)?.month;
  useEffect(() => {
    if (scrolls && scroller.current) {
      scroller.current.scrollLeft = scroller.current.scrollWidth;
    }
  }, [scrolls, months.length, lastMonth]);

  const isPartial = ({ values: all, difference: last }: MonthOfColumns) =>
    all.some(({ partial: missing }) => missing) || last?.partial === true;
  /** Full marks lose their ground for stripes; the outline is cut by the style sheet. */
  const markOf = (mark: Mark, missing: boolean | undefined) =>
    missing
      ? {
          className: `months__mark months__mark--${mark} months__mark--partial`,
          style: mark === 'in' ? undefined : { fill: `url(#${stripes}-${mark})` },
        }
      : { className: `months__mark months__mark--${mark}` };
  const insetOf = (mark: Mark, missing: boolean | undefined) => (mark === 'in' || missing ? 0.75 : 0);

  /** The month under the pointer, or touched. */
  function point(clientX: number) {
    const element = scroller.current!;
    const x = clientX - element.getBoundingClientRect().left + element.scrollLeft;
    const index = Math.min(months.length - 1, Math.max(0, Math.floor(x / step)));
    setPointed(months[index]?.month);
  }

  return (
    <div className="months">
      {shown && (
        <div className="months__shown" role="group" aria-labelledby={shownId}>
          <p className="months__name" id={shownId}>
            {shown.name}
            {/* The place is there for every month, so that nothing moves. */}
            {months.some(({ note }) => note) && <span className="months__note"> {shown.note}</span>}
          </p>
          <dl className="months__values">
            {columns.map(({ label: name, mark }, index) => (
              <div key={name}>
                <dt>
                  <MarkSample mark={mark} />
                  {name}
                </dt>
                <dd>{shown.values[index]?.text}</dd>
              </div>
            ))}
            {difference !== undefined && (
              <div>
                <dt>
                  <MarkSample mark="difference" />
                  {difference}
                </dt>
                <dd>{shown.difference?.text}</dd>
              </div>
            )}
          </dl>
        </div>
      )}
      {partial !== undefined && months.some(isPartial) && (
        <p className="months__partial">
          {columns.map(({ mark, label: name }) => (
            <PartialSample key={name} mark={mark} />
          ))}
          {partial}
        </p>
      )}
      <div className="months__frame" ref={frame}>
        <div
          className="months__scroll"
          ref={scroller}
          style={{ marginLeft: gutter }}
          {...(scrolls ? { role: 'region', 'aria-label': messages.monthColumns.frame, tabIndex: 0 } : {})}
          onPointerMove={({ clientX }) => point(clientX)}
          onPointerDown={({ clientX }) => point(clientX)}
        >
          <svg className="months__drawing" role="img" aria-label={label} width={drawing} height={height}>
            <defs>
              {(['out', 'difference'] as const).map((mark) => (
                <pattern
                  key={mark}
                  id={`${stripes}-${mark}`}
                  patternUnits="userSpaceOnUse"
                  width={5}
                  height={5}
                  patternTransform="rotate(45)"
                >
                  <rect className="months__ground" width={5} height={5} />
                  <rect className={`months__stripe months__stripe--${mark}`} width={1.75} height={5} />
                </pattern>
              ))}
            </defs>
            {shown && (
              <rect
                className="months__pointed"
                x={(at + 0.5) * step - pointedWidth / 2}
                y={top * letter}
                width={pointedWidth}
                height={stripEnd + (4 - top) * letter}
                rx={Math.min(8, step / 4)}
              />
            )}
            {lines.map((line) => (
              <path
                key={line}
                className={line === 0 ? 'months__zero' : 'months__line'}
                d={`M0 ${zero - line * unit}H${drawing}`}
              />
            ))}
            {difference !== undefined && <path className="months__zero" d={`M0 ${stripZero}H${drawing}`} />}
            {months.map((one, index) => {
              const start = (index + 0.5) * step - group / 2;
              return (
                <g key={one.month}>
                  {columns.map(({ mark, label: name }, place) => {
                    const { cents, partial: missing } = one.values[place] ?? { cents: 0 };
                    // An outline is drawn inside its column, so that all are as wide.
                    const inset = insetOf(mark, missing);
                    return (
                      cents !== 0 && (
                        <path
                          key={name}
                          {...markOf(mark, missing)}
                          d={columnPath(
                            start + place * (column + gap) + inset,
                            column - 2 * inset,
                            zero,
                            endOf(cents, zero) + Math.sign(cents) * inset,
                          )}
                        />
                      )
                    );
                  })}
                  {one.difference !== undefined && difference !== undefined && one.difference.cents !== 0 && (
                    <path
                      {...markOf('difference', one.difference.partial)}
                      d={columnPath(
                        start + insetOf('difference', one.difference.partial),
                        group - 2 * insetOf('difference', one.difference.partial),
                        stripZero,
                        endOf(one.difference.cents, stripZero) +
                          Math.sign(one.difference.cents) * insetOf('difference', one.difference.partial),
                      )}
                    />
                  )}
                </g>
              );
            })}
            {starts.map((index) => (
              <path
                key={index}
                className="months__since"
                d={`M${index * step} ${top * letter}V${stripEnd + 4 * letter}`}
              />
            ))}
            {since && firstStart !== undefined && (
              // Beside its line when there is room, or else up to the edge.
              <text
                x={Math.max(0, Math.min(firstStart * step, drawing - (since.label.length * 6.2 + 2) * letter))}
                y={(top - 5) * letter}
              >
                {since.label}
              </text>
            )}
            {labels.map(({ index, year }) => (
              <g key={index} className="months__label">
                <text x={inside(index, 12 * letter)} y={stripEnd + LINE_OF_TEXT * letter}>
                  {messages.months[Number(months[index]!.month.slice(5)) - 1]?.slice(0, 3)}
                </text>
                {year && (
                  <text
                    className="months__year"
                    x={inside(index, 14 * letter)}
                    y={stripEnd + 2 * LINE_OF_TEXT * letter - 2 * letter}
                  >
                    {months[index]!.month.slice(0, 4)}
                  </text>
                )}
              </g>
            ))}
          </svg>
        </div>
        {/* They stay in place while the months go by under them. */}
        <svg className="months__scale" aria-hidden="true" focusable="false" width={width} height={height}>
          {lines.map((line) => {
            const [text, y] = [lineText(line), zero - line * unit];
            return wide ? (
              <text key={line} x={gutter - 10 * letter} y={y + 4 * letter} textAnchor="end">
                {text}
              </text>
            ) : (
              // Over the line and over what is there, on a ground of its own.
              <g key={line}>
                <rect
                  className="months__ground"
                  y={y - 15 * letter}
                  width={(text.length * 6.4 + 3) * letter}
                  height={14 * letter}
                  rx={3}
                />
                <text x={0} y={y - 4 * letter}>
                  {text}
                </text>
              </g>
            );
          })}
          {difference !== undefined && (
            <text x={0} y={plotEnd + (LINE_OF_TEXT + 2) * letter}>
              {difference}
            </text>
          )}
        </svg>
      </div>
    </div>
  );
}
