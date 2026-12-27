// Keys that are not the same in every browser and system.
import type { Page } from '@playwright/test';
import { SYSTEM } from './harness.mjs';

const engineOf = (page: Page) => page.context().browser()!.browserType().name();

/**
 * To the next control, or to the one before. Safari leaves out the links, and
 * on a Mac the buttons too, unless the person changes a setting; what reaches
 * all of them without it is Option+Tab, which is `Alt+Tab` here. WebKit does
 * the same on Windows. On Linux its Tab already goes to everything.
 */
export function pressTab(page: Page, back?: 'back') {
  const option = engineOf(page) === 'webkit' && SYSTEM !== 'linux' ? 'Alt+' : '';
  return page.keyboard.press(`${option}${back ? 'Shift+' : ''}Tab`);
}

/**
 * Whether an open list of a select belongs to the system, where these keys do
 * not reach, and an arrow opens it instead of changing the choice.
 */
export const listsAreOfTheSystem = (page: Page) => SYSTEM === 'darwin' || engineOf(page) === 'webkit';
