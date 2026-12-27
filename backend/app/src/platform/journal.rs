//! Whether a journal found beside the store is of that store (SP-014,
//! Behavior 6).
//!
//! A process killed in the middle of a commit leaves a journal with the pages
//! as they were, and SQLite writes them in **whatever** store it finds under
//! that name. After a backup is put in its place that is another store, and
//! the result a mixture of two, which `quick_check` often finds whole.
//!
//! What tells one from the other is in the first page, which every commit
//! changes and so every journal keeps as it was:
//!
//! - the **run**, a random number that each start writes before anybody can
//!   change the store (`application_id`, bytes 68 to 71). Nobody else has it:
//!   a copy that is used elsewhere, or later, gets another at its own start;
//! - the **change counter** (bytes 24 to 27), one more for each commit.
//!
//! In one run there is one state for each count. So a store of the run of the
//! journal, with its count or the next one, is the one the journal undoes: as
//! it was, half written, or written whole and not yet kept.
//!
//! SQLite marks a journal as good for use only when it is whole on the disk,
//! and writes in the store only after that.

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

const MAGIC: [u8; 8] = [0xd9, 0xd5, 0x05, 0xf9, 0x20, 0xa1, 0x63, 0xd7];
const STORE_MAGIC: &[u8; 16] = b"SQLite format 3\0";
/// The part of the first page that belongs to the file and not to a table.
const STORE_HEADER: usize = 100;
/// The number of records when SQLite trusts the disk to append in order.
const UP_TO_THE_END: u32 = u32::MAX;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// The store is the one it undoes.
    Belongs,
    /// It is certain that the store does not need it: it is of another one, or
    /// was never used.
    NotNeeded,
    /// Neither can be told.
    Unknown,
}

/// What tells a state of the store from any other.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct State {
    /// Zero in a store that no start of this version has marked.
    run: u32,
    counter: u32,
}

impl State {
    fn of(first_page: &[u8]) -> Self {
        State {
            run: number(first_page, 68).unwrap_or(0),
            counter: number(first_page, 24).unwrap_or(0),
        }
    }
}

/// The pages a journal keeps, as they were.
struct Pages<'a> {
    size: usize,
    /// Number and content.
    kept: Vec<(u32, &'a [u8])>,
}

impl Pages<'_> {
    fn state(&self) -> Option<State> {
        let mut pages = self.kept.iter();
        let (_, first) = pages.find(|(number, _)| *number == 1)?;
        Some(State::of(first))
    }
}

/// Reads both files and changes nothing.
pub fn verdict(journal: &Path, store: &Path) -> io::Result<Verdict> {
    if !std::fs::symlink_metadata(journal)?.is_file() {
        // SQLite makes a file: a link was left by somebody else.
        return Ok(Verdict::NotNeeded);
    }
    let journal = std::fs::read(journal)?;
    let mut store = File::open(store)?;
    let mut header = [0; STORE_HEADER];
    let read = read_up_to(&mut store, &mut header)?;
    if read < STORE_HEADER || !header.starts_with(STORE_MAGIC) {
        // Not a store, or not any more: it is refused for that.
        return Ok(Verdict::NotNeeded);
    }
    let in_store = State::of(&header);
    let is_unused = journal.iter().take(MAGIC.len()).all(|byte| *byte == 0);
    let pages = if is_unused {
        written_so_far(&journal)
    } else {
        match in_use(&journal) {
            Some(pages) => pages,
            None => return Ok(Verdict::Unknown),
        }
    };
    let Some(kept) = pages.state() else {
        // Not used, and killed long before the store was to be written.
        return Ok(match is_unused {
            true => Verdict::NotNeeded,
            false => Verdict::Unknown,
        });
    };
    let is_next = in_store.counter == kept.counter.wrapping_add(1);
    if kept.run != in_store.run || !(is_next || in_store.counter == kept.counter) {
        return Ok(Verdict::NotNeeded);
    }
    // A store of a version without runs, or a header that says that the
    // journal was not used: only certain when there is nothing to undo.
    if is_unused || kept.run == 0 {
        let is_as_it_was = !is_next && holds(&mut store, &pages)?;
        return Ok(match is_as_it_was {
            true => Verdict::NotNeeded,
            false => Verdict::Unknown,
        });
    }
    Ok(Verdict::Belongs)
}

/// Whether every page of the journal is in the store as it is there.
fn holds(store: &mut File, pages: &Pages<'_>) -> io::Result<bool> {
    let mut content = vec![0; pages.size];
    for (number, kept) in &pages.kept {
        let place = u64::from(number - 1) * pages.size as u64;
        store.seek(SeekFrom::Start(place))?;
        if read_up_to(store, &mut content)? < pages.size || content != *kept {
            return Ok(false);
        }
    }
    Ok(true)
}

fn read_up_to(file: &mut File, buffer: &mut [u8]) -> io::Result<usize> {
    let mut read = 0;
    while read < buffer.len() {
        match file.read(&mut buffer[read..])? {
            0 => break,
            more => read += more,
        }
    }
    Ok(read)
}

/// What a header says about the records that follow it.
struct Header {
    checksum: u32,
    /// Of the store before the commit, in pages.
    store_pages: u32,
    sector: usize,
    page: usize,
}

impl Header {
    fn at(journal: &[u8], start: usize) -> Option<Self> {
        let field = |place| number(journal, start + place);
        let header = Header {
            checksum: field(12)?,
            store_pages: field(16)?,
            sector: field(20)? as usize,
            page: field(24)? as usize,
        };
        let is_size =
            |size: usize, least| (least..=65_536).contains(&size) && size.is_power_of_two();
        (is_size(header.sector, 32) && is_size(header.page, 512)).then_some(header)
    }

    /// The record at `start`; nothing when it is cut or is not what SQLite
    /// writes.
    fn record<'a>(&self, journal: &'a [u8], start: usize) -> Option<(u32, &'a [u8])> {
        let page = number(journal, start)?;
        let content = journal.get(start + 4..start + 4 + self.page)?;
        let kept = number(journal, start + 4 + self.page)?;
        // As `pager_cksum`: one byte in 200, from the end.
        let sum = (1..=(self.page - 1) / 200).fold(self.checksum, |sum, step| {
            sum.wrapping_add(u32::from(content[self.page - 200 * step]))
        });
        (page > 0 && page <= self.store_pages && sum == kept).then_some((page, content))
    }

    fn record_size(&self) -> usize {
        self.page + 8
    }
}

/// The records of a journal that SQLite never came to use.
fn written_so_far(journal: &[u8]) -> Pages<'_> {
    let Some(header) = Header::at(journal, 0) else {
        return Pages {
            size: 0,
            kept: Vec::new(),
        };
    };
    let starts = (header.sector..journal.len()).step_by(header.record_size());
    Pages {
        size: header.page,
        kept: starts
            .map_while(|start| header.record(journal, start))
            .collect(),
    }
}

/// The records of a journal in use. Nothing when one of them is not whole:
/// SQLite would undo the ones before it and leave the others.
fn in_use(journal: &[u8]) -> Option<Pages<'_>> {
    // A commit of several stores ends each journal with the name of one more
    // file. This product makes none, so what it says is not looked for.
    if journal.ends_with(&MAGIC) {
        return None;
    }
    let first = Header::at(journal, 0)?;
    let mut kept = Vec::new();
    let mut start = 0;
    // One part for each time it was written to the disk before the commit.
    while start == 0 || journal.get(start..start + MAGIC.len()) == Some(&MAGIC[..]) {
        if !journal[start..].starts_with(&MAGIC) {
            return None;
        }
        let header = Header {
            sector: first.sector,
            page: first.page,
            ..Header::at(journal, start)?
        };
        let records = start + first.sector;
        let count = match number(journal, start + 8)? {
            0 => return None,
            UP_TO_THE_END => journal.len().checked_sub(records)? / header.record_size(),
            count => count as usize,
        };
        for index in 0..count {
            let place = index.checked_mul(header.record_size())?;
            kept.push(header.record(journal, records.checked_add(place)?)?);
        }
        start = (records + count * header.record_size()).next_multiple_of(first.sector);
    }
    Some(Pages {
        size: first.page,
        kept,
    })
}

fn number(bytes: &[u8], place: usize) -> Option<u32> {
    let four = bytes.get(place..place.checked_add(4)?)?;
    Some(u32::from_be_bytes(four.try_into().ok()?))
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use rusqlite::Connection;
    use tempfile::TempDir;

    use super::*;

    /// A store of `run` with a commit half written, its journal, and the store
    /// before it. With a small memory the journal has several parts.
    struct Cut {
        folder: TempDir,
        before: Vec<u8>,
    }

    impl Cut {
        fn of(run: i32, memory_pages: i32) -> Self {
            let folder = tempfile::tempdir().unwrap();
            let store = folder.path().join("working");
            let mut connection = Connection::open(&store).unwrap();
            connection
                .execute_batch(&format!(
                    "PRAGMA application_id = {run};
                     PRAGMA cache_size = {memory_pages};
                     CREATE TABLE things (name TEXT);
                     WITH RECURSIVE numbers (n) AS
                         (SELECT 1 UNION ALL SELECT n + 1 FROM numbers WHERE n < 3000)
                     INSERT INTO things SELECT printf('%0300d', n) FROM numbers;"
                ))
                .unwrap();
            let before = fs::read(&store).unwrap();
            let work = connection.transaction().unwrap();
            work.execute_batch(
                "PRAGMA user_version = 7; UPDATE things SET name = replace(name, '0', 'x');",
            )
            .unwrap();
            work.cache_flush().unwrap();
            let cut = Cut { folder, before };
            fs::copy(&store, cut.store()).unwrap();
            fs::copy(cut.folder.path().join("working-journal"), cut.journal()).unwrap();
            // The first page is in use, so it is written by the commit alone.
            let mut half = fs::read(cut.store()).unwrap();
            let counter = number(&half, 24).unwrap() + 1;
            half[24..28].copy_from_slice(&counter.to_be_bytes());
            fs::write(cut.store(), half).unwrap();
            cut
        }

        fn store(&self) -> PathBuf {
            self.folder.path().join("store")
        }

        fn journal(&self) -> PathBuf {
            self.folder.path().join("store-journal")
        }

        fn verdict(&self) -> Verdict {
            verdict(&self.journal(), &self.store()).unwrap()
        }

        /// With another run or counter in the store.
        fn verdict_with(&self, place: usize, change: impl Fn(u32) -> u32) -> Verdict {
            let whole = fs::read(self.store()).unwrap();
            let mut other = whole.clone();
            let value = change(number(&whole, place).unwrap());
            other[place..place + 4].copy_from_slice(&value.to_be_bytes());
            fs::write(self.store(), other).unwrap();
            let verdict = self.verdict();
            fs::write(self.store(), whole).unwrap();
            verdict
        }
    }

    // C23
    #[test]
    fn sp014_c23_a_journal_is_of_the_run_and_the_count_of_its_first_page() {
        for memory_pages in [2_000, 10] {
            let cut = Cut::of(77, memory_pages);
            let journal = fs::read(cut.journal()).unwrap();
            let parts = journal
                .chunks(512)
                .filter(|sector| sector.starts_with(&MAGIC));
            assert_eq!(parts.count() > 1, memory_pages == 10);
            assert_eq!(cut.verdict(), Verdict::Belongs);
            for (place, change, expected) in [
                (68, 1, Verdict::NotNeeded),
                (24, 1, Verdict::NotNeeded),
                // As it was before the commit.
                (24, -1, Verdict::Belongs),
                (24, -2, Verdict::NotNeeded),
            ] {
                let other = cut.verdict_with(place, |it| it.wrapping_add_signed(change));
                assert_eq!(other, expected, "{place} {change}");
            }
            fs::write(cut.store(), &cut.before).unwrap();
            assert_eq!(cut.verdict(), Verdict::Belongs);
        }
    }

    // A store that no start has marked: the counter alone proves nothing.
    #[test]
    fn sp014_c23_without_a_run_only_a_journal_with_nothing_to_undo_is_judged() {
        let cut = Cut::of(0, 2_000);
        assert_eq!(cut.verdict(), Verdict::Unknown);
        assert_eq!(cut.verdict_with(24, |it| it + 1), Verdict::NotNeeded);
        assert_eq!(cut.verdict_with(68, |_| 5), Verdict::NotNeeded);
        fs::write(cut.store(), &cut.before).unwrap();
        assert_eq!(cut.verdict(), Verdict::NotNeeded);
        let mut other = cut.before.clone();
        other[3 * 4_096 + 2_000] ^= 1;
        fs::write(cut.store(), other).unwrap();
        assert_eq!(cut.verdict(), Verdict::Unknown);
    }

    #[test]
    fn what_is_no_store_does_not_need_a_journal() {
        let cut = Cut::of(77, 2_000);
        for content in [&b""[..], b"SQLite format 3\0", &[b'x'; 200]] {
            fs::write(cut.store(), content).unwrap();
            assert_eq!(cut.verdict(), Verdict::NotNeeded);
        }
    }

    // Whatever the bytes are, an answer and no panic.
    #[test]
    fn a_journal_of_any_bytes_is_judged() {
        let cut = Cut::of(77, 10);
        let whole = fs::read(cut.journal()).unwrap();
        for place in 0..28 {
            for value in [0, 1, 0x7f, 0xff] {
                let mut other = whole.clone();
                other[place] = value;
                fs::write(cut.journal(), &other).unwrap();
                cut.verdict();
            }
        }
        // The last part is only a header, for records that never came.
        for length in (0..1_100).chain([whole.len() / 2, whole.len() - 1_000]) {
            fs::write(cut.journal(), &whole[..length]).unwrap();
            let expected = match length {
                0 => Verdict::NotNeeded,
                _ => Verdict::Unknown,
            };
            assert_eq!(cut.verdict(), expected, "{length}");
        }
    }
}
