// Statement files with the structure of real exports (see
// .develop/research/bank-export-formats.md) and invented values. They are
// joined here and written to a temporary folder: none is in the repository.
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

export const ACCOUNT_NUMBER = '00000000000';
export const OPENING_BALANCE = '98765.43';
const ACCOUNT_LINES = [
  'Banco Inventado, Rua de Lado Nenhum',
  'Saldos e movimentos',
  '',
  `EXTRATO DA CONTA À ORDEM Nº ;${ACCOUNT_NUMBER}`,
  'Rede: ;Todas',
  'Moeda: ;EUR',
  `Saldo inicial: ;${OPENING_BALANCE}`,
  `Saldo final: ;${OPENING_BALANCE}`,
  'Data de: ;01-03-2026',
  'Data até: ;31-03-2026',
  '',
  '',
];
export const FOOTER = 'Banco Inventado, sociedade de lado nenhum';
export const HEADER = ['Data lançamento', 'Data valor', 'Descrição', 'Montante', 'Tipo', 'Saldo'];

/** Day of March 2026 or a whole date, description and amount, as the bank writes them. */
export const MOVEMENTS = [
  ['28', 'COMPRA 4821 GINASIO   INVENTADO  ', '-29.90'],
  ['05', 'FARMÁCIA SÃO JOÃO', '-1234.56'],
  ['02', 'TRF ORDENADO EMPRESA X ', '1500.00'],
];
export const ROW_BALANCE = '4321.01';
/** `05` is of March 2026; `05-04-2026` says it all. */
const dateOf = (day) => (day.length > 2 ? day : `${day}-03-2026`);
const bankRow = ([day, description, amount]) => [
  dateOf(day),
  '01-04-2026',
  description,
  amount,
  amount.startsWith('-') ? 'Débito' : 'Crédito',
  ROW_BALANCE,
];

/** The export of the checking account: the table begins at line 13. */
export function bankExport(movements = MOVEMENTS, extraRows = [], header = HEADER) {
  const table = [header, ...movements.map(bankRow), ...extraRows].map((cells) => cells.join(';'));
  const text = [...ACCOUNT_LINES, ...table, '', FOOTER, ''].join('\r\n');
  // UTF-16 little endian without a byte-order mark.
  return Buffer.from(text, 'utf16le');
}

/**
 * The export of a credit card, with enough purchases for its sign to be told: the account data above, no balance column,
 * purchases positive and the payment negative.
 */
export const CARD_MOVEMENTS = [
  ['21', 'COMPRA 0000 LOJA INVENTADA', '59.90'],
  ['14', 'RESTAURANTE DE LADO NENHUM', '34.80'],
  ['10', 'PAGAMENTO RECEBIDO', '-94.70'],
  ['03', 'CAFE CENTRAL', '1.20'],
  ['02', 'PADARIA INVENTADA', '2.40'],
];
export function cardExport(movements = CARD_MOVEMENTS) {
  const above = [
    'Banco Inventado, Rua de Lado Nenhum',
    'EXTRATO DA CONTA CARTÃO ;-',
    'Moeda: ;-',
    'Saldo utilizado: ;-',
    'Saldo disponível: ;-',
    'Limite de crédito: ;-',
    'Data de: ;01-03-2026',
    'Data até: ;31-03-2026',
    '',
    '',
  ];
  const header = 'Data de lançamento ;Data valor;Descrição;Rede;Montante';
  const rows = movements.map(([day, description, amount]) =>
    [dateOf(day), dateOf(day), description, amount.startsWith('-') ? '-' : 'Visa', amount].join(';'),
  );
  return Buffer.from([...above, header, ...rows, '', FOOTER, ''].join('\r\n'), 'utf16le');
}

/** A plain table, in the encoding given. */
export function table(rows, encoding = 'utf8') {
  return Buffer.from(rows.map((cells) => cells.join(';')).join('\n'), encoding);
}

/** The first bytes of an image. */
export const IMAGE = Buffer.from('89504e470d0a1a0a0000000d49484452', 'hex');

/**
 * A file given to the browser without a folder: under a system without UTF-8
 * the browser does not find one on the disk whose name has an accent.
 */
export function inMemory(name, content) {
  return { name, mimeType: 'text/csv', buffer: Buffer.from(content) };
}

/** Where an invented spreadsheet of `fixtures` is: a file with its real name, given to the browser as it is. */
export const spreadsheet = (name) => fileURLToPath(new URL(`./fixtures/${name}`, import.meta.url));

/** A temporary folder for files the browser chooses. */
export function filesFolder() {
  const folder = mkdtempSync(path.join(tmpdir(), 'bank-classifier-files-'));
  return {
    /** Returns the path of the new file. */
    save(name, content) {
      const file = path.join(folder, name);
      writeFileSync(file, content);
      return file;
    },
    // The browser can still hold a file it was given, on Windows.
    remove: () => rmSync(folder, { recursive: true, force: true, maxRetries: 6, retryDelay: 100 }),
  };
}
