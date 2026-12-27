import type { ReactNode } from 'react';
import { Azulejo } from './Azulejo';
import type { Direction } from './Amount';
import { Icon } from './Icon';

export type Figure = {
  label: string;
  /** Formatted by `src/format`, or a link around that text. */
  value: ReactNode;
  note?: string;
  direction?: Direction;
  /** The one figure the screen is about. At most one. */
  featured?: boolean;
};

/** The headline figures of a screen, each named by its label. */
export function Figures({ figures }: { figures: readonly Figure[] }) {
  return (
    <div className="figures">
      <dl
        className={
          figures.some(({ featured }) => featured)
            ? 'figures__grid figures__grid--featured'
            : 'figures__grid'
        }
      >
        {figures.map(({ label, value, note, direction, featured }) => (
          <div
            key={label}
            className={`figure${direction ? ` figure--${direction}` : ''}${featured ? ' figure--featured' : ''}`}
          >
            <dt className="figure__label">
              {direction && <Icon name={direction} />}
              {label}
            </dt>
            <dd className="figure__value">{value}</dd>
            {note && <dd className="figure__note">{note}</dd>}
            {featured && (
              <dd className="figure__tiles" aria-hidden="true">
                <Azulejo columns={4} rows={3} quiet />
              </dd>
            )}
          </div>
        ))}
      </dl>
    </div>
  );
}
