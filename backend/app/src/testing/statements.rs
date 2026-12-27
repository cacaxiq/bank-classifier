//! Invented statement files with the exact structure of the real exports
//! (`.develop/research/bank-export-formats.md`). No statement file is kept in
//! the repository, in any encoding: the rows are joined here from separate
//! values, none of which can be real.

use encoding_rs::WINDOWS_1252;

/// The account number written above the table of the checking account.
pub const ACCOUNT_NUMBER: &str = "00000000000";
/// Balances written above the table; no movement leads to them.
pub const BALANCES_ABOVE: [&str; 4] = ["987001.01", "987002.02", "987003.03", "987004.04"];
/// The balance after the newest movement, in cents.
const NEWEST_BALANCE: i64 = 76_543_210;
pub const FOOTER: &str = "Banco Inventado, Rua Sem Nome 0, 0000-000 Lugar Nenhum";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextEncoding {
    Utf8,
    Utf8Marked,
    /// The one of the real exports.
    Utf16Le,
    Utf16LeMarked,
    Utf16Be,
    Utf16BeMarked,
    Windows1252,
}

pub const TEXT_ENCODINGS: [TextEncoding; 7] = [
    TextEncoding::Utf8,
    TextEncoding::Utf8Marked,
    TextEncoding::Utf16Le,
    TextEncoding::Utf16LeMarked,
    TextEncoding::Utf16Be,
    TextEncoding::Utf16BeMarked,
    TextEncoding::Windows1252,
];

#[derive(Clone, Copy)]
enum Layout {
    Checking,
    Card,
}

/// A statement being written, newest movement first.
#[derive(Clone)]
pub struct Statement {
    layout: Layout,
    above: Vec<String>,
    header: String,
    rows: Vec<String>,
    below: Vec<String>,
    balance: i64,
}

impl Statement {
    /// Like the export of a checking account: the header is on line 13.
    pub fn checking() -> Self {
        let field = |name: &str, value: &str| format!("{name} ;{value}");
        let [first, second, third, fourth] = BALANCES_ABOVE;
        Statement {
            layout: Layout::Checking,
            above: vec![
                FOOTER.into(),
                "Saldos e movimentos".into(),
                field("EXTRATO DA CONTA À ORDEM Nº", ACCOUNT_NUMBER),
                field("Rede:", "000"),
                field("Moeda:", "EUR"),
                field("Saldo inicial:", first),
                field("Saldo final:", second),
                field("Saldo disponível:", third),
                field("Saldo autorizado:", fourth),
                field("Data de:", "01-01-2026"),
                field("Data até:", "31-03-2026"),
                String::new(),
            ],
            header: "Data lançamento;Data valor;Descrição;Montante;Tipo;Saldo".into(),
            rows: Vec::new(),
            below: vec![String::new(), String::new(), FOOTER.into()],
            balance: NEWEST_BALANCE,
        }
    }

    /// Like the export of a credit card: the header is on line 11.
    pub fn card() -> Self {
        let empty = |name: &str| format!("{name} ;-");
        Statement {
            layout: Layout::Card,
            above: vec![
                FOOTER.into(),
                "Saldos e movimentos".into(),
                empty("EXTRATO DA CONTA CARTÃO"),
                empty("Moeda:"),
                empty("Saldo utilizado:"),
                empty("Saldo disponível:"),
                empty("Limite de crédito:"),
                "Data de: ;01-01-2026".into(),
                "Data até: ;31-03-2026".into(),
                String::new(),
            ],
            header: "Data de lançamento ;Data valor;Descrição;Rede;Montante".into(),
            rows: Vec::new(),
            below: vec![FOOTER.into()],
            balance: 0,
        }
    }

    /// The same, with another account number above the table.
    pub fn with_account_number(mut self, number: &str) -> Self {
        self.above[2] = self.above[2].replace(ACCOUNT_NUMBER, number);
        self
    }

    /// The same, with another header line.
    pub fn with_header(mut self, header: &str) -> Self {
        self.header = header.into();
        self
    }

    /// Adds an older movement, in the columns of this layout.
    pub fn movement(mut self, date: &str, description: &str, cents: i64) -> Self {
        let amount = amount_text(cents);
        let row = match self.layout {
            Layout::Checking => {
                let kind = if cents < 0 { "Débito" } else { "Crédito" };
                let balance = amount_text(self.balance);
                self.balance -= cents;
                [date, date, description, &amount, kind, &balance].join(";")
            }
            Layout::Card => {
                let network = if cents > 0 { "Visa" } else { "-" };
                [date, date, description, network, &amount].join(";")
            }
        };
        self.rows.push(row);
        self
    }

    /// Adds a line as it is given.
    pub fn line(mut self, line: &str) -> Self {
        self.rows.push(line.into());
        self
    }

    /// The line number of the first row.
    pub fn first_row(&self) -> u64 {
        self.above.len() as u64 + 2
    }

    pub fn text(&self) -> String {
        let header = std::slice::from_ref(&self.header);
        [&self.above[..], header, &self.rows, &self.below]
            .concat()
            .iter()
            .flat_map(|line| [line, "\r\n"])
            .collect()
    }

    pub fn bytes(&self, encoding: TextEncoding) -> Vec<u8> {
        encode(&self.text(), encoding)
    }

    /// In the encoding of the real exports.
    pub fn exported(&self) -> Vec<u8> {
        self.bytes(TextEncoding::Utf16Le)
    }
}

/// `-1234.56`, as the bank writes it.
pub fn amount_text(cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let cents = cents.unsigned_abs();
    format!("{sign}{}.{:02}", cents / 100, cents % 100)
}

pub fn encode(text: &str, encoding: TextEncoding) -> Vec<u8> {
    let marked = format!("\u{feff}{text}");
    let little = |text: &str| text.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let big = |text: &str| text.encode_utf16().flat_map(u16::to_be_bytes).collect();
    match encoding {
        TextEncoding::Utf8 => text.into(),
        TextEncoding::Utf8Marked => marked.into(),
        TextEncoding::Utf16Le => little(text),
        TextEncoding::Utf16LeMarked => little(&marked),
        TextEncoding::Utf16Be => big(text),
        TextEncoding::Utf16BeMarked => big(&marked),
        TextEncoding::Windows1252 => {
            let (bytes, _, unmappable) = WINDOWS_1252.encode(text);
            assert!(!unmappable, "the text does not fit Windows-1252");
            bytes.into_owned()
        }
    }
}

/// A repeatable source of numbers for property tests.
pub struct Pseudorandom(u64);

impl Pseudorandom {
    pub fn new(seed: u64) -> Self {
        Pseudorandom(seed)
    }

    /// SplitMix64.
    pub fn below(&mut self, limit: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((mixed ^ (mixed >> 31)) % limit as u64) as usize
    }

    pub fn pick(&mut self, characters: &str) -> char {
        let index = self.below(characters.chars().count());
        characters.chars().nth(index).expect("inside the text")
    }
}
