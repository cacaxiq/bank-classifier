import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { useState, type ReactNode } from 'react';
import { MemoryRouter } from 'react-router';
import { afterEach, expect, test, vi } from 'vitest';
import { Shell } from './Shell';

afterEach(cleanup);

/** The mouse, for the first or second time in the same place. It moves no focus here, as in Safari. */
function click(element: Element, times = 1) {
  fireEvent.mouseDown(element, { detail: times });
  fireEvent.click(element, { detail: times });
}
function Question({ under }: { under: () => void }) {
  const [open, setOpen] = useState(true);
  return open ? <button onClick={() => setOpen(false)}>Eliminar</button> : <button onClick={under}>Importar</button>;
}
const show = (children: ReactNode) =>
  render(
    <MemoryRouter>
      <Shell>{children}</Shell>
    </MemoryRouter>,
  );

test('Safari: what is clicked has the focus, by its label too; a text field that has it keeps it with Enter', () => {
  show(
    <form onSubmit={(event) => event.preventDefault()}>
      <button type="button">Nova regra</button>
      <label>
        Confirmo
        <input type="checkbox" />
      </label>
      <input aria-label="Nome" />
      <button>Criar</button>
    </form>,
  );
  click(screen.getByRole('button', { name: 'Nova regra' }));
  expect(document.activeElement).toBe(screen.getByRole('button', { name: 'Nova regra' }));
  click(screen.getByText('Confirmo'));
  expect(document.activeElement).toBe(screen.getByRole('checkbox'));
  // Enter in a field clicks the button of the form, without a mouse.
  screen.getByRole('textbox').focus();
  fireEvent.click(screen.getByRole('button', { name: 'Criar' }), { detail: 0 });
  expect(document.activeElement).toBe(screen.getByRole('textbox'));
});

test('the second click of a double click does not press what took the place of the first', () => {
  const under = vi.fn();
  show(<Question under={under} />);
  click(screen.getByRole('button', { name: 'Eliminar' }));
  const next = screen.getByRole('button', { name: 'Importar' });
  click(next, 2);
  click(next, 3);
  expect(under).not.toHaveBeenCalled();
  // A click of its own is another thing.
  click(next);
  expect(under).toHaveBeenCalledTimes(1);
});

test('two quick clicks on what stays there are two', () => {
  const press = vi.fn();
  show(<button onClick={press}>Seguinte</button>);
  click(screen.getByRole('button', { name: 'Seguinte' }));
  click(screen.getByRole('button', { name: 'Seguinte' }), 2);
  expect(press).toHaveBeenCalledTimes(2);
});
